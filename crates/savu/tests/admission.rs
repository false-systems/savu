use std::convert::Infallible;
use std::sync::{Arc, Barrier};
use std::thread;

use datafusion_execution::memory_pool::{
    GreedyMemoryPool, MemoryConsumer, MemoryPool, UnboundedMemoryPool,
};
use savu::{AdmissionError, AdmissionPanic, admit, admit_with_completion};

fn pool(bytes: usize) -> Arc<dyn MemoryPool> {
    Arc::new(GreedyMemoryPool::new(bytes))
}

#[test]
fn completion_uses_existing_capacity_and_only_output_remains_charged() {
    let pool = pool(10);
    let (work, finish) = admit_with_completion(&pool, "query", 8, 2, || {
        assert_eq!(pool.reserved(), 10);
        Ok::<_, Infallible>([7u8; 8])
    })
    .unwrap();
    assert_eq!((work.reserved(), finish.reserved()), (8, 2));
    assert_eq!(pool.reserved(), 10);
    let reply = Arc::new(
        finish
            .build(|| {
                assert_eq!(pool.reserved(), 10);
                Ok::<_, Infallible>([work.get()[0]; 2])
            })
            .unwrap(),
    );
    drop(work);
    let client = reply.clone();
    drop(reply);
    assert_eq!(pool.reserved(), 2);
    assert_eq!(client.get(), &[7; 2]);
    drop(client);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn combined_refusal_and_overflow_never_start_work() {
    let pool = pool(8);
    let never = || -> Result<(), Infallible> { panic!("work must not start") };
    assert!(matches!(
        admit_with_completion(&pool, "short", 8, 1, never),
        Err(AdmissionError::Reservation(_))
    ));
    assert!(matches!(
        admit_with_completion(&pool, "overflow", usize::MAX, 1, never),
        Err(AdmissionError::InvalidSize { .. })
    ));
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn failure_retains_only_the_reservation_owned_by_that_stage() {
    let pool = pool(10);
    let error =
        admit_with_completion(&pool, "work error", 8, 2, || Err::<(), _>([0u8; 8])).unwrap_err();
    assert_eq!(pool.reserved(), 10);
    drop(error);
    let (work, finish) =
        admit_with_completion(&pool, "output error", 8, 2, || Ok::<_, Infallible>(())).unwrap();
    let error = finish.build(|| Err::<(), _>([0u8; 2])).unwrap_err();
    drop(work);
    assert!(matches!(&error, AdmissionError::Build(owner) if owner.reserved() == 2));
    assert_eq!(pool.reserved(), 2);
    drop(error);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn cancelling_unused_completion_keeps_work_covered() {
    let pool = pool(10);
    let (work, finish) =
        admit_with_completion(&pool, "cancel", 8, 2, || Ok::<_, Infallible>(())).unwrap();
    drop(finish);
    assert_eq!(pool.reserved(), 8);
    drop(work);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn application_and_datafusion_spend_one_budget() {
    let pool = pool(100);
    let query = MemoryConsumer::new("query").register(&pool);
    query.try_grow(60).unwrap();
    let buffer = admit(&pool, "buffer", 40, || Ok::<_, Infallible>(vec![7u8; 40])).unwrap();
    assert_eq!(buffer.reserved(), 40);
    assert_eq!(
        std::mem::size_of_val(buffer.get().as_slice()),
        buffer.reserved()
    );
    assert_eq!(buffer.get().as_slice(), &[7; 40]);
    assert_eq!(pool.reserved(), 100);
    assert!(query.try_grow(1).is_err());
    assert!(matches!(
        admit(&pool, "refused", 1, || -> Result<(), Infallible> {
            panic!("refused allocation must not run")
        }),
        Err(AdmissionError::Reservation(_))
    ));
    assert_eq!(
        pool.reserved(),
        100,
        "refusal must leave existing grants intact"
    );
    drop(buffer);
    query.try_grow(40).unwrap();
    drop(query);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn reservation_exists_before_the_factory_runs() {
    let pool = pool(8);
    let value = admit(&pool, "ordered", 8, || {
        assert_eq!(pool.reserved(), 8);
        Ok::<_, Infallible>(42)
    })
    .unwrap();
    assert_eq!(*value.get(), 42);
}

#[test]
fn factory_error_preserves_the_error_and_returns_the_grant_on_drop() {
    let pool = pool(8);
    let error = admit(&pool, "fallible", 8, || Err::<(), _>("allocation failed")).unwrap_err();
    assert!(matches!(&error, AdmissionError::Build(owner) if *owner.get() == "allocation failed"));
    assert_eq!(
        error.to_string(),
        "admitted construction failed: allocation failed"
    );
    assert_eq!(pool.reserved(), 8);
    drop(error);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn factory_panic_preserves_the_payload_and_returns_the_grant_on_drop() {
    let pool = pool(8);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = admit(&pool, "panic", 8, || -> Result<(), Infallible> {
            panic!("factory panicked")
        });
    }));
    let payload = outcome.unwrap_err().downcast::<AdmissionPanic>().unwrap();
    assert_eq!(
        payload.get().downcast_ref::<&str>(),
        Some(&"factory panicked")
    );
    assert_eq!(payload.reserved(), 8);
    assert_eq!(pool.reserved(), 8);
    drop(payload);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn a_memory_owning_build_error_keeps_the_budget_until_drop() {
    let pool = pool(8);
    let error = admit(&pool, "partial", 8, || Err::<(), _>(vec![1u8; 8])).unwrap_err();
    assert_eq!(pool.reserved(), 8, "error still owns its allocation");
    assert!(matches!(
        admit(&pool, "second", 8, || Ok::<_, Infallible>(vec![2u8; 8])),
        Err(AdmissionError::Reservation(_))
    ));
    drop(error);
    assert_eq!(pool.reserved(), 0);
    let recovered = admit(&pool, "recovered", 8, || Ok::<_, Infallible>(vec![3u8; 8])).unwrap();
    assert_eq!(recovered.get().as_slice(), &[3u8; 8]);
}

#[test]
fn a_memory_owning_panic_keeps_the_budget_until_drop() {
    let pool = pool(8);
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = admit(&pool, "panic-payload", 8, || -> Result<(), Infallible> {
            std::panic::panic_any(vec![1u8; 8]);
        });
    }))
    .unwrap_err();
    assert_eq!(pool.reserved(), 8, "caught panic still owns its allocation");
    assert!(admit(&pool, "second", 8, || Ok::<_, Infallible>(())).is_err());
    drop(panic);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn value_is_destroyed_before_its_reservation() {
    #[derive(Debug)]
    struct Value(Arc<dyn MemoryPool>);
    impl Drop for Value {
        fn drop(&mut self) {
            assert_eq!(self.0.reserved(), 8, "live value lost its grant");
        }
    }
    let pool = pool(8);
    let value = admit(&pool, "drop-order", 8, || {
        Ok::<_, Infallible>(Value(Arc::clone(&pool)))
    })
    .unwrap();
    drop(value);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn error_source_is_preserved_and_destroyed_before_its_reservation() {
    #[derive(Debug)]
    struct FailedBuild(Arc<dyn MemoryPool>);
    impl std::fmt::Display for FailedBuild {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("partial allocation")
        }
    }
    impl std::error::Error for FailedBuild {}
    impl Drop for FailedBuild {
        fn drop(&mut self) {
            assert_eq!(self.0.reserved(), 8, "live error lost its grant");
        }
    }
    let pool = pool(8);
    let error = admit(&pool, "error-order", 8, || {
        Err::<(), _>(FailedBuild(Arc::clone(&pool)))
    })
    .unwrap_err();
    let source = std::error::Error::source(&error).unwrap();
    assert!(source.downcast_ref::<FailedBuild>().is_some());
    assert_eq!(source.to_string(), "partial allocation");
    drop(error);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn sharing_the_owner_keeps_one_grant_until_the_last_drop() {
    let pool = pool(8);
    let first = Arc::new(admit(&pool, "shared", 8, || Ok::<_, Infallible>(42)).unwrap());
    let last = Arc::clone(&first);
    assert_eq!(pool.reserved(), 8);
    drop(first);
    assert_eq!(pool.reserved(), 8);
    drop(last);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn concurrent_factories_cannot_spend_the_same_room() {
    let pool = pool(8);
    let start = Arc::new(Barrier::new(17));
    let finish = Arc::new(Barrier::new(17));
    let threads: Vec<_> = (0..16)
        .map(|_| {
            let pool = Arc::clone(&pool);
            let start = Arc::clone(&start);
            let finish = Arc::clone(&finish);
            thread::spawn(move || {
                start.wait();
                let grant = admit(&pool, "concurrent", 1, || Ok::<_, Infallible>(()));
                finish.wait(); // All decisions happen while successful grants remain live.
                grant
            })
        })
        .collect();
    start.wait();
    finish.wait();
    let outcomes: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(outcomes.iter().filter(|v| v.is_ok()).count(), 8);
    assert_eq!(pool.reserved(), 8);
    drop(outcomes);
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn impossible_request_is_refused_without_overflow_or_factory_call() {
    let pool = pool(8);
    let held = admit(&pool, "held", 1, || Ok::<_, Infallible>(())).unwrap();
    assert!(matches!(
        admit(
            &pool,
            "impossible",
            usize::MAX,
            || -> Result<(), Infallible> { panic!("impossible allocation must not run") }
        ),
        Err(AdmissionError::InvalidSize { .. })
    ));
    assert_eq!(pool.reserved(), 1);
    drop(held);
}

#[test]
fn zero_byte_grant_works_at_zero_capacity() {
    let pool = pool(0);
    let value = admit(&pool, "empty", 0, || Ok::<_, Infallible>(())).unwrap();
    assert_eq!(value.reserved(), 0);
    assert!(admit(&pool, "nonempty", 1, || Ok::<_, Infallible>(())).is_err());
    assert_eq!(pool.reserved(), 0);
}

#[test]
fn an_unbounded_pool_is_not_presented_as_admission_control() {
    let pool: Arc<dyn MemoryPool> = Arc::new(UnboundedMemoryPool::default());
    assert!(matches!(
        admit(&pool, "unbounded", 1, || -> Result<(), Infallible> {
            panic!("unbounded pool must not admit")
        }),
        Err(AdmissionError::UnboundedPool)
    ));
}

#[test]
fn an_impossible_pool_limit_is_rejected() {
    let pool = pool(usize::MAX);
    assert!(matches!(
        admit(&pool, "invalid-limit", 1, || -> Result<(), Infallible> {
            panic!("invalid limit must not admit")
        }),
        Err(AdmissionError::InvalidLimit { bytes: usize::MAX })
    ));
}

#[test]
fn datafusion_infallible_growth_is_not_claimed_as_enforced() {
    let pool = pool(8);
    let query = MemoryConsumer::new("unchecked-datafusion-path").register(&pool);
    query.grow(16); // The native MemoryPool contract explicitly requires success.
    assert_eq!(pool.reserved(), 16);
    assert!(admit(&pool, "application", 1, || Ok::<_, Infallible>(())).is_err());
    drop(query);
    assert_eq!(pool.reserved(), 0);
}
