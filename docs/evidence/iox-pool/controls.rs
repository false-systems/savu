// Reservation-only counterexample. There is no SQL or allocation in this control.
#[test]
fn protecting_small_requests() {
    for mib in [0, 4] {
        let central: Arc<dyn MemoryPool> = Arc::new(GreedyMemoryPool::new((14 - 2*mib)*MIB));
        let pool = |id| -> Arc<dyn MemoryPool> {
            if let Some(size) = NonZeroUsize::new(mib*MIB) {
                Arc::new(PerQueryMemoryPool::new(
                    MemoryConsumer::new(format!("q{id}")).register(&central), size
                ))
            } else {
                central.clone()
            }
        };
        let large = MemoryConsumer::new("large").register(&pool(0));
        let small = MemoryConsumer::new("small").register(&pool(1));
        let success = |r: Result<()>| match r {
            Ok(()) => true,
            Err(DataFusionError::ResourcesExhausted(_)) => false,
            Err(e) => panic!("{e}"),
        };
        let a = success(large.try_grow(11_567_104));
        let b = success(small.try_grow(4*MIB));
        println!("slot={mib}MiB large_granted={a} small_granted={b}");
        assert_eq!((a,b), (mib==0,mib==4));
        drop((large,small));
        assert_eq!(central.reserved(),0);
    }
}
