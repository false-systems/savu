//! Replay only the two ranges from the saved ClickBench q0 footer trace.
mod meter;
use bytes::Bytes;
use parquet::{DecodeResult, file::metadata::ParquetMetaDataPushDecoder};
use std::{
    env, fs,
    io::Read,
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
};

const FILE: u64 = 14_779_976_446;
const BODY: usize = 2_439_316;
const HINT: usize = 524_288;
const TRAILER: usize = 8;
const START: u64 = FILE - (BODY + TRAILER) as u64;
const SUFFIX: Range<u64> = FILE - HINT as u64..FILE;
const FOOTER: Range<u64> = START..FILE - TRAILER as u64;

#[derive(Default)]
struct Budget {
    live: AtomicUsize,
    peak: AtomicUsize,
    copies: AtomicUsize,
}
struct Owner {
    // Drop the buffer before returning its promise.
    data: Box<[u8]>,
    _charge: Charge,
}
struct Charge(Arc<Budget>, usize);
impl Drop for Charge {
    fn drop(&mut self) {
        self.0.live.fetch_sub(self.1, SeqCst);
    }
}
impl AsRef<[u8]> for Owner {
    fn as_ref(&self) -> &[u8] {
        &self.data
    }
}
impl Budget {
    fn copy(self: &Arc<Self>, source: &[u8], limit: usize) -> Option<Bytes> {
        let n = source.len();
        let before = self
            .live
            .fetch_update(SeqCst, SeqCst, |used| {
                used.checked_add(n).filter(|&v| v <= limit)
            })
            .ok()?;
        let charge = Charge(self.clone(), n);
        self.peak.fetch_max(before + n, SeqCst);
        self.copies.fetch_add(1, SeqCst);
        Some(Bytes::from_owner(Owner {
            data: source.into(),
            _charge: charge,
        }))
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let path = args.next().expect("expected tail file");
    let policy = args.next().expect("keep or clear");
    let clear = match policy.as_str() {
        "keep" => false,
        "clear" => true,
        _ => panic!("keep or clear"),
    };
    let limit: usize = args.next().expect("raw byte limit").parse().unwrap();
    assert!(args.next().is_none());
    let mut file = fs::File::open(path).unwrap();
    assert_eq!(file.metadata().unwrap().len(), (BODY + TRAILER) as u64);
    let mut tail = vec![0; BODY + TRAILER];
    file.read_exact(&mut tail).unwrap();
    drop(file);
    assert_eq!(tail[BODY..BODY + 4], (BODY as u32).to_le_bytes());
    assert_eq!(&tail[BODY + 4..], b"PAR1");
    let raw = Arc::new(Budget::default());
    let expected = if clear { BODY } else { HINT + BODY };
    let base = meter::reset_peak();
    let mut decoder = ParquetMetaDataPushDecoder::try_new(FILE).unwrap();
    let suffix = raw
        .copy(&tail[tail.len() - HINT..], limit)
        .expect("limit below initial hint");
    decoder.push_range(SUFFIX, suffix).unwrap();
    let DecodeResult::NeedsData(ranges) = decoder.try_decode().unwrap() else {
        panic!("expected metadata request")
    };
    assert_eq!(ranges.as_slice(), std::slice::from_ref(&FOOTER));
    drop(ranges);
    if clear {
        decoder.clear_all_ranges();
    }
    let before = raw.live.load(SeqCst);
    assert_eq!(before, expected - BODY);
    let Some(body) = raw.copy(&tail[..BODY], limit) else {
        assert!(limit < expected);
        assert_eq!(raw.copies.load(SeqCst), 1);
        drop(decoder);
        assert_eq!(raw.live.load(SeqCst), 0);
        println!("{policy} limit={limit} refused before body copy copies=1 final_raw=0");
        return;
    };
    assert!(limit >= expected);
    decoder.push_range(FOOTER, body).unwrap();
    let DecodeResult::Data(metadata) = decoder.try_decode().unwrap() else {
        panic!("unexpected extra range")
    };
    let peak = meter::peak() - base;
    let both = meter::live() - base;
    let raw_peak = raw.peak.load(SeqCst);
    assert_eq!(raw_peak, expected);
    assert_eq!(raw.copies.load(SeqCst), 2);
    drop(decoder);
    let retained = meter::live() - base;
    let raw_after = raw.live.load(SeqCst);
    assert_eq!(metadata.file_metadata().num_rows(), 99_997_497);
    assert_eq!(metadata.row_groups().len(), 226);
    assert_eq!(metadata.file_metadata().schema_descr().num_columns(), 105);
    let estimate = metadata.memory_size();
    drop(metadata);
    assert_eq!(raw.live.load(SeqCst), 0);
    let residual = meter::live() as i128 - base as i128;
    println!(
        "{policy} limit={limit} raw_peak={raw_peak} raw_after_decoder={raw_after} layout_peak={peak} decoded={both} after_decoder={retained} estimate={estimate} residual={residual} final_raw=0"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_alias_returns_the_charge() {
        let budget = Arc::new(Budget::default());
        let parent = budget.copy(b"abcdef", 6).unwrap();
        let slice = parent.slice(1..2);
        drop(parent);
        assert!(budget.copy(b"x", 6).is_none());
        assert_eq!(budget.copies.load(SeqCst), 1);
        assert_eq!(&slice[..], b"b");
        drop(slice);
        assert!(budget.copy(b"abcdef", 6).is_some());
        assert_eq!(budget.live.load(SeqCst), 0);
    }
}

#[test]
fn suffix_lifetime_changes_the_budget_before_decode() {
    // The length and magic are enough to elicit the request. Never parse
    // this synthetic body as metadata.
    let mut suffix = vec![0u8; HINT];
    suffix[HINT - 8..HINT - 4].copy_from_slice(&(BODY as u32).to_le_bytes());
    suffix[HINT - 4..].copy_from_slice(b"PAR1");
    let raw = Arc::new(Budget::default());
    let mut decoder = ParquetMetaDataPushDecoder::try_new(FILE).unwrap();
    decoder
        .push_range(SUFFIX, raw.copy(&suffix, BODY).unwrap())
        .unwrap();
    let DecodeResult::NeedsData(ranges) = decoder.try_decode().unwrap() else {
        panic!("expected footer")
    };
    assert_eq!(ranges.as_slice(), std::slice::from_ref(&FOOTER));
    let body = vec![0; BODY];
    assert!(raw.copy(&body, HINT + BODY - 1).is_none());
    decoder.clear_all_ranges();
    assert_eq!(raw.live.load(SeqCst), 0);
    assert!(raw.copy(&body, BODY - 1).is_none());
    assert_eq!(raw.copies.load(SeqCst), 1);
    let bytes = raw.copy(&body, BODY).unwrap();
    decoder.push_range(FOOTER, bytes).unwrap();
    assert_eq!(raw.live.load(SeqCst), BODY);
    drop(decoder);
    assert_eq!(raw.live.load(SeqCst), 0);
}
