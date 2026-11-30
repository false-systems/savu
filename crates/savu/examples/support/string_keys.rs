//! Deterministic, owned Utf8 fixtures for the source-derived string-key audit.
use datafusion::arrow::{
    array::{Array, StringArray},
    buffer::{Buffer, OffsetBuffer},
    datatypes::Schema,
    record_batch::RecordBatch,
};
use std::{error::Error, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Fixed,
    Varying,
}

impl Case {
    pub fn parse(value: Option<&str>) -> Result<Option<Self>, &'static str> {
        match value {
            None => Ok(None),
            Some("string-fixed") => Ok(Some(Self::Fixed)),
            Some("string-varying") => Ok(Some(Self::Varying)),
            Some(_) => Err("SAVU_PROBE_KEY must be unset, string-fixed or string-varying"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fixed => "string-fixed",
            Self::Varying => "string-varying",
        }
    }

    // Group numbers are zero based. Filler is ASCII x, never another digit.
    pub fn key(self, group: usize) -> ([u8; 32], usize) {
        assert!(group < 10_000_000_000_000_000);
        let mut bytes = [b'x'; 32];
        let mut remaining = group;
        for digit in bytes[..16].iter_mut().rev() {
            *digit = b'0' + (remaining % 10) as u8;
            remaining /= 10;
        }
        let len = 16 + if self == Self::Varying { group % 17 } else { 0 };
        (bytes, len)
    }

    pub fn distinct_value_bytes(self, groups: usize) -> usize {
        let remainder = groups % 17;
        16 * groups
            + if self == Self::Varying {
                136 * (groups / 17) + remainder * remainder.saturating_sub(1) / 2
            } else {
                0
            }
    }

    pub fn value_bytes(self, rows: usize, groups: usize) -> usize {
        (rows / groups) * self.distinct_value_bytes(groups)
            + self.distinct_value_bytes(rows % groups)
    }

    pub fn original(self, rows: usize, groups: usize) -> StringArray {
        let mut values = Vec::with_capacity(self.value_bytes(rows, groups));
        let mut offsets = Vec::with_capacity(rows + 1);
        offsets.push(0);
        for row in 0..rows {
            let (key, len) = self.key(row % groups);
            values.extend_from_slice(&key[..len]);
            offsets.push(i32::try_from(values.len()).expect("Utf8 input offset overflow"));
        }
        StringArray::new(
            OffsetBuffer::new(offsets.into()),
            Buffer::from_vec(values),
            None,
        )
    }

    pub fn decode(self, key: &str) -> Result<usize, Box<dyn Error>> {
        let prefix = key.get(..16).ok_or("short string key")?;
        if !prefix.bytes().all(|b| b.is_ascii_digit()) {
            return Err("non-decimal string key".into());
        }
        let group = prefix.parse::<usize>()?;
        let (expected, len) = self.key(group);
        if key.as_bytes() != &expected[..len] {
            return Err("incorrect string key padding or filler".into());
        }
        Ok(group)
    }
}

pub fn owned_batches(
    schema: &Arc<Schema>,
    original: &StringArray,
    batch_rows: usize,
) -> Result<Vec<RecordBatch>, Box<dyn Error>> {
    let batches = (0..original.len())
        .step_by(batch_rows)
        .map(|start| {
            let end = (start + batch_rows).min(original.len());
            let first = original.value_offsets()[start];
            let last = original.value_offsets()[end];
            let offsets: Vec<i32> = original.value_offsets()[start..=end]
                .iter()
                .map(|offset| offset - first)
                .collect();
            let values = original.value_data()[first as usize..last as usize].to_vec();
            RecordBatch::try_new(
                schema.clone(),
                vec![Arc::new(StringArray::new(
                    OffsetBuffer::new(offsets.into()),
                    Buffer::from_vec(values),
                    None,
                ))],
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    verify_owned(original, &batches)?;
    Ok(batches)
}

pub fn verify_owned(original: &StringArray, batches: &[RecordBatch]) -> Result<(), Box<dyn Error>> {
    let buffers = |array: &StringArray| {
        [
            array.values().clone(),
            array.offsets().inner().inner().clone(),
        ]
    };
    // The local Buffer clones add one owner, so exactly two proves no other owner.
    let original_buffers = buffers(original);
    if original_buffers.iter().any(|b| b.strong_count() != 2) {
        return Err("original Utf8 buffers are shared".into());
    }
    let originals = original_buffers.map(|b| (b.as_ptr() as usize, b.capacity()));
    let mut ranges = Vec::with_capacity(2 * batches.len());
    let mut row = 0;
    for batch in batches {
        let array = batch
            .column(0)
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or("expected plain Utf8 input")?;
        if array.null_count() != 0 || array.offsets()[0] != 0 {
            return Err("invalid owned Utf8 batch".into());
        }
        for (buffer, expected) in buffers(array)
            .into_iter()
            .zip([array.value_data().len(), 4 * (array.len() + 1)])
        {
            let start = buffer.as_ptr() as usize;
            let end = start + buffer.capacity();
            if buffer.strong_count() != 2 || buffer.capacity() != expected {
                return Err("Utf8 batch buffer shared or oversized".into());
            }
            if originals
                .iter()
                .any(|&(other, len)| start < other + len && other < end)
            {
                return Err("Utf8 batch overlaps original".into());
            }
            ranges.push((start, end));
        }
        for value in array.iter() {
            if row >= original.len() || value != Some(original.value(row)) {
                return Err("Utf8 copy differs from original".into());
            }
            row += 1;
        }
    }
    ranges.sort_unstable();
    if row != original.len() || ranges.windows(2).any(|p| p[0].1 > p[1].0) {
        return Err("Utf8 copies overlap or omit rows".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn key_cases_and_validation() {
        use super::*;
        for case in [Case::Fixed, Case::Varying] {
            let array = case.original(100, 19);
            assert_eq!(array.value_data().len(), case.value_bytes(100, 19));
            for row in 0..100 {
                assert_eq!(case.decode(array.value(row)).unwrap(), row % 19);
            }
            assert!(case.decode("bad").is_err());
            assert!(case.decode("0000000000000001wrong").is_err());
        }
        assert!(Case::parse(Some("typo")).is_err());
    }

    #[test]
    fn owned_copies_reject_sharing_and_wrong_values() {
        use super::*;
        use datafusion::arrow::datatypes::{DataType, Field};
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Utf8, false)]));
        let original = Case::Varying.original(35, 19);
        let copies = owned_batches(&schema, &original, 8).unwrap();
        assert_eq!(copies.len(), 5);
        let shared =
            RecordBatch::try_new(schema.clone(), vec![Arc::new(original.slice(0, 8))]).unwrap();
        assert!(verify_owned(&original, &[shared]).is_err());
        let wrong = Case::Fixed.original(35, 19);
        assert!(verify_owned(&wrong, &copies).is_err());
    }

    #[test]
    fn source_derived_utf8_layout() {
        use super::*;
        use datafusion::arrow::datatypes::{DataType, Field};
        use datafusion::physical_plan::aggregates::{
            group_values::new_group_values, order::GroupOrdering,
        };
        let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Utf8, false)]));
        let values = new_group_values(schema, &GroupOrdering::None).unwrap();
        // Compile/layout premise only; no SQL, sampling or trial at a predicted size.
        assert_eq!(std::mem::size_of_val(values.as_ref()), 160);
    }
}
