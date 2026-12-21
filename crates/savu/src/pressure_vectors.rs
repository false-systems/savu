//! Shared Lean scenarios run against the real guard, pool and hierarchy reader.
//! Only the observation filesystem and parent-call scheduling are controlled.

use super::*;
use datafusion_execution::memory_pool::GreedyMemoryPool;
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::{cell::RefCell, collections::BTreeMap, fs, path::PathBuf};

const VECTORS: &str = include_str!("../../../vectors/pressure/admission.json");

struct Source {
    root: PathBuf,
    paths: Vec<PathBuf>,
    age: Duration,
    future: bool,
}

impl Source {
    fn new(observation: &Value) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "savu-pressure-vectors-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("cgroup.controllers"), "memory").unwrap();
        if !observation["complete"].as_bool().unwrap() {
            // A virtual root hides ancestors: exercise the actual reader's refusal.
            fs::write(root.join("memory.max"), "100").unwrap();
        }
        let mut paths = Vec::new();
        for (index, limit) in observation["limits"].as_array().unwrap().iter().enumerate() {
            let path = root.join(format!("level{index}"));
            fs::create_dir(&path).unwrap();
            fs::write(
                path.join("memory.current"),
                limit[0].as_u64().unwrap().to_string(),
            )
            .unwrap();
            fs::write(
                path.join("memory.max"),
                limit[1].as_u64().unwrap().to_string(),
            )
            .unwrap();
            paths.push(path);
        }
        paths.push(root.clone());
        Self {
            root,
            paths,
            age: Duration::from_millis(observation["age"].as_u64().unwrap()),
            future: observation["future"].as_bool().unwrap(),
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

thread_local! {
    static SOURCE: RefCell<Option<Source>> = const { RefCell::new(None) };
}

fn observe() -> Result<Headroom, KernelUnavailable> {
    SOURCE.with(|source| {
        let source = source.borrow();
        let source = source.as_ref().unwrap();
        let timestamp = if source.future {
            Instant::now() + Duration::from_secs(1)
        } else {
            Instant::now() - source.age
        };
        cgroup::fixture_headroom(&source.paths, timestamp)
    })
}

fn pending(guard: &PressureGuard) -> u128 {
    *guard
        .shared
        .pending
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

fn pressure_result(error: &PressureError) -> &'static str {
    match error {
        PressureError::InvalidPolicy => "invalidPolicy",
        PressureError::Unavailable(_) => "unavailable",
        PressureError::StaleObservation { .. } => "stale",
        PressureError::FutureObservation => "future",
        PressureError::InsufficientHeadroom { .. } => "pressure",
        PressureError::Poisoned => "poisoned",
    }
}

fn query_result(result: DataFusionResult<()>) -> &'static str {
    match result {
        Ok(()) => "ok",
        Err(DataFusionError::ResourcesExhausted(_)) => "logical",
        Err(DataFusionError::External(error)) => pressure_result(error.downcast_ref().unwrap()),
        Err(error) => panic!("unexpected query error: {error}"),
    }
}

/// A real GreedyMemoryPool with an optional competing grant injected precisely
/// after the adapter acquired its physical promise, before the parent's decision.
#[derive(Debug)]
struct Parent {
    inner: GreedyMemoryPool,
    guard: PressureGuard,
    hook: Mutex<Option<Value>>,
    grants: Mutex<BTreeMap<String, GrowthPermit>>,
}

impl fmt::Display for Parent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl MemoryPool for Parent {
    fn name(&self) -> &str {
        "vector-parent"
    }
    fn grow(&self, r: &MemoryReservation, n: usize) {
        self.inner.grow(r, n);
    }
    fn shrink(&self, r: &MemoryReservation, n: usize) {
        self.inner.shrink(r, n);
    }
    fn reserved(&self) -> usize {
        self.inner.reserved()
    }
    fn memory_limit(&self) -> MemoryLimit {
        self.inner.memory_limit()
    }
    fn try_grow(&self, r: &MemoryReservation, n: usize) -> DataFusionResult<()> {
        let hook = self.hook.lock().unwrap().take();
        if let Some(hook) = hook {
            assert_eq!(pending(&self.guard), decimal(&hook, "before"));
            let result = match self
                .guard
                .reserve_with(hook["bytes"].as_u64().unwrap(), observe)
            {
                Ok(permit) => {
                    assert!(
                        self.grants
                            .lock()
                            .unwrap()
                            .insert(text(&hook, "id").into(), permit)
                            .is_none()
                    );
                    "ok"
                }
                Err(error) => pressure_result(&error),
            };
            assert_eq!(result, text(&hook, "result"));
            assert_eq!(pending(&self.guard), decimal(&hook, "after"));
        }
        self.inner.try_grow(r, n)
    }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap()
}
fn decimal(value: &Value, key: &str) -> u128 {
    text(value, key).parse().unwrap()
}

fn replay(scenario: &Value) {
    SOURCE.with(|source| *source.borrow_mut() = Some(Source::new(&scenario["observation"])));
    let guard = PressureGuard::new(10, Duration::from_millis(1000)).unwrap();
    let parent = Arc::new(Parent {
        inner: GreedyMemoryPool::new(
            usize::try_from(scenario["budget"].as_u64().unwrap()).unwrap(),
        ),
        guard: guard.clone(),
        hook: Mutex::new(None),
        grants: Mutex::new(BTreeMap::new()),
    });
    let mut adapter = PressurePool::new(parent.clone(), guard.clone());
    adapter.observe = observe;
    let pool: Arc<dyn MemoryPool> = Arc::new(adapter);
    let mut apps = BTreeMap::<String, GrowthPermit>::new();
    let mut queries = BTreeMap::<String, MemoryReservation>::new();
    for (index, step) in scenario["steps"].as_array().unwrap().iter().enumerate() {
        // Decode only fields required by this operation, but never invent them.
        let id = || text(step, "id");
        let bytes = || step["bytes"].as_u64().expect("required request size");
        let size = || usize::try_from(bytes()).unwrap();
        let result = match text(step, "op") {
            "app" => match guard.reserve_with(bytes(), observe) {
                Ok(permit) => {
                    assert!(apps.insert(id().into(), permit).is_none());
                    "ok"
                }
                Err(error) => pressure_result(&error),
            },
            "query" | "force" => {
                let reservation = queries
                    .entry(id().into())
                    .or_insert_with(|| MemoryConsumer::new(id()).register(&pool));
                *parent.hook.lock().unwrap() = step.get("hook").cloned();
                let result = if text(step, "op") == "force" {
                    reservation.grow(size());
                    "ok"
                } else {
                    query_result(reservation.try_grow(size()))
                };
                assert!(
                    parent.hook.lock().unwrap().is_none(),
                    "expected parent hook did not run"
                );
                for (id, grant) in std::mem::take(&mut *parent.grants.lock().unwrap()) {
                    assert!(apps.insert(id, grant).is_none());
                }
                result
            }
            "split" => {
                assert!(size() <= queries[id()].size());
                let other = queries[id()].split(size());
                assert!(queries.insert(text(step, "other").into(), other).is_none());
                "ok"
            }
            "shrink" => {
                assert!(size() <= queries[id()].size());
                queries[id()].shrink(size());
                "ok"
            }
            "drop_app" => {
                drop(apps.remove(id()).expect("live application owner"));
                "ok"
            }
            "drop_query" => {
                drop(queries.remove(id()).expect("live query owner"));
                "ok"
            }
            "observe" => {
                SOURCE
                    .with(|source| *source.borrow_mut() = Some(Source::new(&step["observation"])));
                "ok"
            }
            "poison" => {
                assert!(
                    std::panic::catch_unwind(|| {
                        let _lock = guard.shared.pending.lock().unwrap();
                        panic!("controlled poison");
                    })
                    .is_err()
                );
                "ok"
            }
            op => panic!("unknown operation {op}"),
        };
        assert_eq!(
            (result, pending(&guard), pool.reserved() as u128),
            (
                text(step, "result"),
                decimal(step, "pending"),
                step["logical"].as_u64().unwrap() as u128
            ),
            "{} step {index}",
            text(scenario, "name")
        );
        let owned = apps
            .values()
            .map(|permit| u128::from(permit.bytes()))
            .sum::<u128>()
            + queries
                .values()
                .map(|reservation| reservation.size() as u128)
                .sum::<u128>();
        assert_eq!(pending(&guard), owned, "promise lost or duplicated");
    }
    assert!(
        apps.is_empty() && queries.is_empty(),
        "scenario must exercise final release"
    );
    assert_eq!(pending(&guard), 0);
    SOURCE.with(|source| *source.borrow_mut() = None);
}

#[test]
fn shared_pressure_vectors_match_production() {
    let document: Value = serde_json::from_str(VECTORS).unwrap();
    let scenarios = document["scenarios"].as_array().unwrap();
    assert!(!scenarios.is_empty());
    for scenario in scenarios {
        replay(scenario);
    }
    println!("{} pressure scenarios matched production", scenarios.len());
}

#[test]
fn shared_checker_rejects_missing_request_size() {
    let scenario = serde_json::json!({
        "name": "missing is not zero", "budget": 100,
        "observation": {"limits": [[10,100]], "complete": true, "future": false, "age": 0},
        "steps": [
            {"op":"app", "id":"a", "result":"ok", "pending":"0", "logical":0},
            {"op":"drop_app", "id":"a", "result":"ok", "pending":"0", "logical":0}
        ]
    });
    assert!(std::panic::catch_unwind(|| replay(&scenario)).is_err());
    SOURCE.with(|source| *source.borrow_mut() = None);
}

#[test]
fn shared_checker_rejects_incorrect_expected_accounting() {
    let document: Value = serde_json::from_str(VECTORS).unwrap();
    for scenario in document["scenarios"].as_array().unwrap() {
        let mut broken = scenario.clone();
        let value = decimal(&broken["steps"][0], "pending") + 1;
        broken["steps"][0]["pending"] = Value::String(value.to_string());
        assert!(std::panic::catch_unwind(|| replay(&broken)).is_err());
    }
    SOURCE.with(|source| *source.borrow_mut() = None);
}
