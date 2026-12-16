//! Sampling only. No permit or allocation depends on this decision.

pub fn next_delay(mode: &str, active: bool, reserved: u64, pool_limit: u64, current: u64) -> u64 {
    match mode {
        "5" => 5,
        "10" => 10,
        "25" => 25,
        "50" => 50,
        // The experiment uses a 1 GiB cgroup. The two watermarks are
        // experimental triggers, independent of Ahti's actual admission.
        "adaptive" if reserved >= pool_limit / 2 || current >= 768 << 20 => 5,
        "adaptive" if active => 10,
        "adaptive" => 50,
        _ => unreachable!("validated at sampler startup"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thresholds_and_priority() {
        let delay = |busy, pool, mib: u64| next_delay("adaptive", busy, pool, 128, mib << 20);
        assert_eq!(delay(false, 63, 767), 50);
        assert_eq!(delay(true, 63, 767), 10);
        assert_eq!(delay(true, 64, 767), 5);
        assert_eq!(delay(false, 64, 767), 5);
        assert_eq!(delay(false, 0, 768), 5);
        for fixed in ["5", "10", "25", "50"] {
            assert_eq!(
                next_delay(fixed, true, 128, 128, 1 << 30).to_string(),
                fixed
            );
        }
    }
}
