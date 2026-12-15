//! Admission for the experimental, single-partition Int64 COUNT only.
//! The grant is computed from declared constraints. Callers cannot supply it.
use crate::predictor::{self, Forecast, Input};
use datafusion::execution::memory_pool::MemoryPool;
use savu::{AdmissionError, Admitted, CompletionPermit, admit_with_completion};
use serde::Serialize;
use std::sync::Arc;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Unsupported,
    Strict,
}

#[derive(Debug, Serialize)]
pub struct Plan {
    group_cap: u64,
    engine_pool: u64,
    result_capacity: u64,
    stable: u64,
    overlap: u64,
    metadata: u64,
    work: u64,
    response_bound: u64,
    total: u64,
}

impl Plan {
    pub fn estimate(i: &Input) -> Result<Self, Refusal> {
        // Validate dimensions before arithmetic. The pinned predictor limits
        // rows to 16 million and checks IDs, shape, domain and batch sizes.
        let predictions = predictor::predict(vec![i.clone()]).map_err(|_| Refusal::Unsupported)?;
        let Forecast::Estimated(base) = &predictions.cases[0].1 else {
            return Err(Refusal::Unsupported);
        };
        let m = base.group_cap;
        if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
            || i.budget_pct != 100
            || !(2048..=8192).contains(&i.batch_rows)
            || i.rows < 524288
            || m < 65536
        {
            return Err(Refusal::Unsupported);
        }
        if i.strict {
            return Err(Refusal::Strict);
        }

        // HashTable::entry reserves one slot even for an occupied lookup.
        // The extra hash entry never becomes an extra output group.
        let q = (8 * (m + 1)).div_ceil(7).next_power_of_two();
        let b = q / 2;
        let key = m.next_power_of_two();
        let count = 2 * (m - 1);
        let prior_count = 2 * (7 * b / 8 - 1);
        let result_capacity = 8 * (key + count);
        let indices = 8 * i.batch_rows;
        let engine_pool = 14 * q + result_capacity + indices;
        let table = |buckets: u64| 17 * buckets + 16;
        let stable = table(q) + result_capacity + indices;
        let overlap = table(b) + table(q) + 8 * (b + prior_count) + indices;
        let batches = i.rows.div_ceil(i.batch_rows);
        let metadata = 240 * batches + 40 * batches.max(4).next_power_of_two();
        let work = base.input + metadata + stable.max(overlap) + base.scratch + base.allowance;
        let response_bound = 16 * m;
        Ok(Self {
            group_cap: m,
            engine_pool,
            result_capacity,
            stable,
            overlap,
            metadata,
            work,
            response_bound,
            total: work + response_bound,
        })
    }

    pub fn total(&self) -> usize {
        self.total as usize
    }

    // One finite request before invoking the factory. The engine is a
    // sublimit of the work grant, not an additional charge on the host.
    pub fn admit<T, E>(
        &self,
        host: &Arc<dyn MemoryPool>,
        build: impl FnOnce(usize) -> Result<T, E>,
    ) -> Result<(Admitted<T>, CompletionPermit), AdmissionError<E>> {
        admit_with_completion(
            host,
            "Int64 COUNT",
            self.work as usize,
            self.response_bound as usize,
            || build(self.engine_pool as usize),
        )
    }
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
mod tests {
    use super::*;
    use datafusion::execution::memory_pool::GreedyMemoryPool;
    use std::{cell::Cell, convert::Infallible};

    fn input() -> Input {
        Input {
            id: "edge".into(),
            shape: "int64_count".into(),
            rows: 1835008,
            batch_rows: 4096,
            domain: Some(229376),
            budget_pct: 100,
            strict: false,
        }
    }

    #[test]
    fn correct_table_only_and_fail_closed() {
        let mut i = input();
        let p = Plan::estimate(&i).unwrap();
        assert_eq!(
            (p.engine_pool, p.work, p.response_bound, p.total),
            (13139952, 36107280, 3670016, 39777296)
        );
        i.domain = Some(229375);
        let prev = Plan::estimate(&i).unwrap();
        assert_eq!(p.engine_pool - prev.engine_pool, 14 * 262144 + 16);
        assert_eq!(p.response_bound - prev.response_bound, 16);
        i.strict = true;
        assert_eq!(Plan::estimate(&i).unwrap_err(), Refusal::Strict);
        i.strict = false;
        i.shape = "utf8_count".into();
        assert_eq!(Plan::estimate(&i).unwrap_err(), Refusal::Unsupported);
        i = input();
        i.rows = u64::MAX;
        assert_eq!(Plan::estimate(&i).unwrap_err(), Refusal::Unsupported);
    }

    #[test]
    fn one_byte_of_contention_blocks_construction_then_retry_and_cancel() {
        let p = Plan::estimate(&input()).unwrap();
        let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(p.total()));
        let calls = Cell::new(0);
        let build = |limit| {
            assert_eq!(host.reserved(), p.total());
            assert_eq!(limit as u64, p.engine_pool);
            calls.set(calls.get() + 1);
            Ok::<_, Infallible>(())
        };
        let bg = savu::admit(&host, "other", 1, || Ok::<_, Infallible>(())).unwrap();
        assert!(matches!(
            p.admit(&host, build),
            Err(AdmissionError::Reservation(_))
        ));
        assert_eq!((calls.get(), host.reserved()), (0, 1));
        drop(bg);
        let pair = p.admit(&host, build).unwrap();
        assert_eq!((calls.get(), host.reserved()), (1, p.total()));
        drop(pair);
        assert_eq!(host.reserved(), 0);
    }
}
