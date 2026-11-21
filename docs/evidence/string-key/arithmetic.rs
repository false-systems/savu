//! Integer source arithmetic only. Does not load DataFusion or execute SQL.
const N: u64 = 8192;
const HEADER: u64 = 160;
const INITIAL_TABLE_REPORT_OMISSION: u64 = 224 * 32;

fn bytes(g: u64, varying: bool) -> u64 {
    let r = g % 17;
    16 * g
        + if varying {
            136 * (g / 17) + r * r.saturating_sub(1) / 2
        } else {
            0
        }
}
fn buckets(g: u64) -> u64 {
    ((g * 8 / 7).next_power_of_two()).max(256)
}
fn data_cap(g: u64, varying: bool) -> u64 {
    bytes(g, varying).next_power_of_two().max(8192)
}
fn offsets(g: u64) -> u64 {
    (g + 1).next_power_of_two().max(4)
}
fn counts(g: u64) -> u64 {
    if g == 0 {
        0
    } else {
        g.next_power_of_two().max(N)
    }
}
fn report(g: u64, varying: bool) -> u64 {
    if g == 0 {
        return 0;
    }
    28 * buckets(g) - INITIAL_TABLE_REPORT_OMISSION
        + data_cap(g, varying)
        + 4 * offsets(g)
        + 8 * counts(g)
        + 16 * N
        + HEADER
}

#[derive(Clone, Copy, Default)]
struct Event {
    g: u64,
    r: u64,
    low: u64,
    high: u64,
}
impl Event {
    fn gap(self) -> i64 {
        self.high as i64 - self.r as i64
    }
    fn consider(&mut self, g: u64, r: u64, low: u64, high: u64) {
        let new = Self { g, r, low, high };
        if new.gap() > self.gap() {
            *self = new;
        }
    }
}

fn main() {
    println!(
        "case\tgroups\tb\tR\tcontainers\tquery_peak_R\tbaseline_pool\tfull_pool_peak\toutput_capacity\toutput_logical\tinput_value_bytes\tbox_inventory_alternative\tpost_resize_R\tpost_resize_containers"
    );
    for varying in [false, true] {
        for g in [1_000_000u64, 2_000_000, 8_000_000, 16_000_000] {
            let b = buckets(g) / 2;
            let at = 7 * b / 8 + 1;
            let r = report(at - 1, varying);
            let containers =
                99 * b + 16 + data_cap(at, varying) + 4 * offsets(at) + 8 * counts(at - 1) + 16 * N;
            let input = (16_000_000 / g) * bytes(g, varying) + bytes(16_000_000 % g, varying);
            let baseline = input + 4 * (16_000_000 + 16_000_000u64.div_ceil(N)) + (1 << 20);
            let original = input + 4 * 16_000_001 + (1 << 20);
            let peak_r = report(g, varying);
            let output = data_cap(g, varying) + 4 * offsets(g) + 8 * counts(g);
            let logical = bytes(g, varying) + 4 * (g + 1) + 8 * g;
            let post_group = (at - 1 + N).min(g);
            let post_r = report(post_group, varying);
            let post_containers =
                66 * b + 8 + data_cap(at, varying) + 4 * offsets(at) + 8 * counts(at - 1) + 16 * N;
            let previous_b = b / 2;
            let previous_at = 7 * previous_b / 8 + 1;
            let previous_r = report(previous_at - 1, varying);
            let previous_containers = 99 * previous_b
                + 16
                + data_cap(previous_at, varying)
                + 4 * offsets(previous_at)
                + 8 * counts(previous_at - 1)
                + 16 * N;
            eprintln!(
                "{}\t{g}\tsampling-alternative-previous-map\t{previous_at}\t{previous_r}\t{previous_containers}\t{previous_containers}\t{}",
                if varying { "B" } else { "A" },
                previous_containers as i64 - previous_r as i64
            );
            println!(
                "{}\t{g}\t{b}\t{r}\t{containers}\t{peak_r}\t{baseline}\t{}\t{output}\t{logical}\t{input}\t{}\t{post_r}\t{post_containers}",
                if varying { "B" } else { "A" },
                (baseline + original).max(baseline + peak_r),
                containers + 184
            );
            let mut events = [Event::default(); 4];
            // Startup is handled separately by a conservative source bound.
            for new_g in N + 1..=g {
                let before_batch = ((new_g - 1) / N) * N;
                let old_r = report(before_batch, varying);
                let q = buckets(new_g - 1);
                let old_d = data_cap(new_g - 1, varying);
                let new_d = data_cap(new_g, varying);
                let old_o = offsets(new_g - 1);
                let new_o = offsets(new_g);
                let c = counts(before_batch);
                if new_d != old_d {
                    let low = 33 * q + 8 + new_d + 4 * old_o + 8 * c + 16 * N;
                    events[0].consider(new_g, old_r, low, low + old_d);
                }
                if new_o != old_o {
                    let low = 33 * q + 8 + new_d + 4 * new_o + 8 * c + 16 * N;
                    events[1].consider(new_g, old_r, low, low + 4 * old_o);
                }
                if buckets(new_g) != q {
                    let exact = 99 * q + 16 + new_d + 4 * new_o + 8 * c + 16 * N;
                    events[2].consider(new_g, old_r, exact, exact);
                }
                if new_g % N == 0 || new_g == g {
                    let new_c = counts(new_g);
                    if new_c != c {
                        let low = 33 * buckets(new_g) + 8 + new_d + 4 * new_o + 8 * new_c + 16 * N;
                        events[3].consider(new_g, old_r, low, low + 8 * c);
                    }
                }
            }
            for (kind, event) in ["bytes", "offsets", "map", "count"].into_iter().zip(events) {
                eprintln!(
                    "{}\t{g}\t{kind}\t{}\t{}\t{}\t{}\t{}",
                    if varying { "B" } else { "A" },
                    event.g,
                    event.r,
                    event.low,
                    event.high,
                    event.gap()
                );
            }
            assert_eq!(events[2].r, r);
            assert_eq!(events[2].low, containers);
            assert!(
                events
                    .iter()
                    .enumerate()
                    .all(|(i, e)| i == 2 || e.gap() < events[2].gap())
            );
            assert!((output as i64) < events[2].gap());
        }
    }
}
