//! Same SQL and histogram, different group arrival histories.
//! The worker receives fixture parameters only, never predicted capacities.
#![deny(unsafe_code)]
use serde::Deserialize;
use serde_json::json;
use std::env;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[allow(dead_code)]
#[path = "../../query-predictor/src/observer.rs"]
mod observer;
#[allow(dead_code)]
#[path = "../../query-predictor/src/predictor.rs"]
mod predictor;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    input: predictor::Input,
    groups: u64,
    first: u64,
    burst: bool,
}

impl Job {
    fn validate(&self) -> Result<()> {
        let n = self.input.batch_rows;
        let r = self.input.rows;
        let moved = self.first.saturating_add(if self.burst { n } else { 0 });
        if r < 2 * n
            || self.first > n
            || self.groups == 0
            || self.groups > r.min(self.input.domain.unwrap_or(r))
            || moved > self.groups
            || (self.burst && self.first <= (n - 1) * self.groups / r)
        {
            return Err("invalid arrival schedule".into());
        }
        Ok(())
    }

    // Promote exactly one occurrence of each selected key. All other
    // occurrences stay in their original sorted order.
    fn keys(&self) -> impl Iterator<Item = i64> + '_ {
        let n = self.input.batch_rows;
        let r = self.input.rows;
        let end = self.first + if self.burst { n } else { 0 };
        let mut tail = (0..r).filter_map(move |row| {
            let k = row * self.groups / r;
            let first = row == 0 || (row - 1) * self.groups / r != k;
            (!(first && k < end)).then_some(k)
        });
        (0..r).map(move |pos| {
            let k = if pos < self.first {
                pos
            } else if self.burst && (n..2 * n).contains(&pos) {
                self.first + pos - n
            } else {
                tail.next().expect("permutation preserves row count")
            };
            k as i64
        })
    }
}

#[allow(dead_code)]
mod runner {
    include!("../../query-predictor/src/runner.rs");
    use crate::Job;
    use std::sync::Mutex;

    #[derive(Debug)]
    struct Observed {
        engine: Pool,
        changes: Mutex<Vec<usize>>,
    }
    impl fmt::Display for Observed {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Display::fmt(&self.engine, f)
        }
    }
    impl MemoryPool for Observed {
        fn name(&self) -> &str {
            self.engine.name()
        }
        fn memory_limit(&self) -> MemoryLimit {
            self.engine.memory_limit()
        }
        fn reserved(&self) -> usize {
            self.engine.reserved()
        }
        fn grow(&self, r: &MemoryReservation, n: usize) {
            self.engine.grow(r, n)
        }
        fn shrink(&self, r: &MemoryReservation, n: usize) {
            self.engine.shrink(r, n)
        }
        fn try_grow(&self, r: &MemoryReservation, n: usize) -> EngineResult<()> {
            self.engine.try_grow(r, n)?;
            if n > 0 {
                self.changes.lock().unwrap().push(self.reserved());
            }
            Ok(())
        }
    }

    #[derive(Serialize)]
    pub(super) struct Reading {
        arrivals: Vec<u64>,
        reservations: Vec<usize>,
        key_bytes: usize,
        count_bytes: usize,
        work_peak: u64,
        total_peak: u64,
        response_bytes: usize,
        final_reserved: usize,
    }

    fn capacity(batch: &RecordBatch, index: usize) -> Result<usize> {
        let a = batch
            .column(index)
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or("not Int64")?;
        if a.null_count() != 0 || a.values().inner().ptr_offset() != 0 {
            return Err("unexpected null or sliced output".into());
        }
        Ok(a.values().inner().capacity())
    }

    pub(super) fn observe(j: &Job, e: &Estimate) -> Result<Reading> {
        let i = &j.input;
        let batches = i.rows.div_ceil(i.batch_rows) as usize;
        let mut arrivals = Vec::with_capacity(batches);
        let changes = Mutex::new(Vec::with_capacity(batches));
        let host: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new(e.budget as usize));
        let w = Window::start();
        let (work, finish) = admit_with_completion(
            &host,
            "arrivals",
            e.work as usize,
            e.response_bound as usize,
            || Ok::<_, Infallible>(()),
        )?;
        let pool = Arc::new(Observed {
            engine: Pool {
                inner: GreedyMemoryPool::new(work.reserved()),
                peak: AtomicUsize::new(0),
            },
            changes,
        });
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let results = rt.block_on(async {
            let runtime = RuntimeEnvBuilder::new()
                .with_memory_pool(pool.clone())
                .with_disk_manager_builder(
                    DiskManagerBuilder::default().with_mode(DiskManagerMode::Disabled),
                )
                .build_arc()?;
            let ctx = SessionContext::new_with_config_rt(
                SessionConfig::new()
                    .with_target_partitions(1)
                    .with_batch_size(i.rows as usize),
                runtime,
            );
            let schema = Arc::new(Schema::new(vec![Field::new("key", DataType::Int64, false)]));
            let mut input = Vec::new();
            let mut stream = j.keys();
            let mut seen = 0;
            for start in (0..i.rows).step_by(i.batch_rows as usize) {
                let len = (i.rows - start).min(i.batch_rows) as usize;
                let mut keys = Vec::with_capacity(len);
                for k in stream.by_ref().take(len) {
                    // Every fixture introduces previously unseen keys in order.
                    if k < 0 || k as u64 > seen {
                        return Err("noncontiguous introductions".into());
                    }
                    seen += u64::from(k as u64 == seen);
                    keys.push(k);
                }
                if keys.len() != len {
                    return Err("short input".into());
                }
                arrivals.push(seen);
                input.push(RecordBatch::try_new(
                    schema.clone(),
                    vec![Arc::new(Int64Array::from(keys))],
                )?);
            }
            if seen != j.groups || stream.next().is_some() {
                return Err("incorrect cardinality".into());
            }
            ctx.register_table("t", Arc::new(MemTable::try_new(schema, vec![input])?))?;
            let plan = ctx.sql(SQL).await?.create_physical_plan().await?;
            check_plan(plan.as_ref())?;
            Ok::<_, Box<dyn std::error::Error>>(physical_plan::collect(plan, ctx.task_ctx()).await?)
        })?;
        let [batch] = results.as_slice() else {
            return Err("expected one output batch".into());
        };
        if batch.num_columns() != 2 || batch.num_rows() != j.groups as usize || pool.reserved() != 0
        {
            return Err("bad result shape or leaked engine grant".into());
        }
        let key_bytes = capacity(batch, 0)?;
        let count_bytes = capacity(batch, 1)?;
        let work_peak = w.peak();
        // Validate against the original sorted histogram, independent of permutation.
        let f = Fixture {
            id: i.id.clone(),
            groups: j.groups,
            order: Order::Sorted,
        };
        let reply = finish
            .build(|| encode(&results, &f, i.rows))
            .map_err(|e| format!("encoding: {e:?}"))?;
        let response_bytes = reply.get().len();
        let reservations = std::mem::take(&mut *pool.changes.lock().unwrap());
        if reservations.last().copied() != Some(pool.engine.peak.load(SeqCst)) {
            return Err("bad pool peak".into());
        }
        drop((results, rt, pool, work));
        if host.reserved() != e.response_bound as usize {
            return Err("lost reply grant".into());
        }
        drop(reply);
        Ok(Reading {
            arrivals,
            reservations,
            key_bytes,
            count_bytes,
            work_peak,
            total_peak: w.peak(),
            response_bytes,
            final_reserved: host.reserved(),
        })
    }
}

fn base(i: &predictor::Input) -> Result<predictor::Estimate> {
    predictor::predict(vec![i.clone()])?;
    if i.strict || i.budget_pct != 100 {
        return Err("only estimated policy at 100%".into());
    }
    match predictor::forecast(i) {
        predictor::Forecast::Estimated(e) => Ok(e),
        _ => Err("unsupported".into()),
    }
}

fn grant(i: &predictor::Input) -> Result<predictor::Estimate> {
    let mut e = base(i)?;
    let b = i.rows.div_ceil(i.batch_rows);
    let meta = 240 * b + 40 * b.max(4).next_power_of_two();
    e.work += meta;
    e.total += meta;
    e.budget += meta;
    Ok(e)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let value = match args.as_slice() {
        [cmd, input] if cmd == "forecast" => json!(base(&serde_json::from_str(input)?)?),
        [cmd, raw] if cmd == "trace" => {
            let j: Job = serde_json::from_str(raw)?;
            let e = grant(&j.input)?;
            j.validate()?;
            let limit = predictor::Forecast::Estimated(e.clone()).physical_limit();
            if !observer::Isolation::read()?.valid(limit) {
                return Err("unexpected cgroup".into());
            }
            let reading = runner::observe(&j, &e)?;
            json!({"grant":e,"trace":reading,"isolation":observer::Isolation::read()?})
        }
        _ => return Err("expected forecast INPUT or trace JOB".into()),
    };
    println!("{value}");
    Ok(())
}

#[test]
fn tiny_permutations_preserve_counts_and_plan() {
    for (first, burst) in [(0, false), (192, false), (192, true)] {
        let j = Job {
            input: predictor::Input {
                id: "tiny".into(),
                shape: "int64_count".into(),
                rows: 10241,
                batch_rows: 1024,
                domain: Some(1300),
                budget_pct: 100,
                strict: false,
            },
            groups: 1277,
            first,
            burst,
        };
        j.validate().unwrap();
        let mut keys = j.keys().collect::<Vec<_>>();
        keys.sort_unstable();
        assert!(
            keys.into_iter()
                .eq((0..j.input.rows).map(|row| (row * j.groups / j.input.rows) as i64))
        );
        let result = runner::observe(&j, &grant(&j.input).unwrap()).unwrap();
        let reading = json!(result);
        assert_eq!(reading["response_bytes"], 16 * j.groups);
        assert_eq!(reading["final_reserved"], 0);
        assert_eq!(reading["arrivals"][0], first.max(128));
        if burst {
            assert_eq!(reading["arrivals"][1], 1216)
        }
    }
}

#[test]
fn pinned_resize_rule_and_ceiling() {
    for seed in 1..=64 {
        for step in [1, 7, 32, 115] {
            let mut v = Vec::<i64>::new();
            let mut expected = 0;
            for n in (seed..2048).step_by(step) {
                if n > expected {
                    expected = (2 * expected).max(n).max(4)
                }
                v.resize(n, 0);
                assert_eq!(v.capacity(), expected);
                assert!(expected <= (2 * (n - 1)).max(4));
            }
        }
    }
}
