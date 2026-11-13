//! The kernel's view: what Linux charges to this process's cgroup (v2).
//!
//! The parsers build and run on every platform. Reading the files happens only
//! with the `linux` feature on Linux; elsewhere [`read`] says the view was not
//! built. A value the kernel does not report stays `None`, never 0.

use std::fmt;
use std::path::PathBuf;

/// The lines of `memory.stat` this crate reads. A key the kernel does not
/// report, or reports in a form that does not parse, is `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryStat {
    /// Anonymous memory: heaps and stacks.
    pub anon: Option<u64>,
    /// Page cache, which includes `shmem`.
    pub file: Option<u64>,
    /// All kernel memory charged to the cgroup.
    pub kernel: Option<u64>,
    /// Slab memory, part of `kernel`.
    pub slab: Option<u64>,
    /// Socket buffers.
    pub sock: Option<u64>,
    /// Shared memory and tmpfs pages, counted inside `file`. Unlike the rest of
    /// `file`, the kernel cannot drop them without swap.
    pub shmem: Option<u64>,
}

pub fn parse_memory_stat(text: &str) -> MemoryStat {
    let mut stat = MemoryStat::default();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(key), Some(value), None) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let slot = match key {
            "anon" => &mut stat.anon,
            "file" => &mut stat.file,
            "kernel" => &mut stat.kernel,
            "slab" => &mut stat.slab,
            "sock" => &mut stat.sock,
            "shmem" => &mut stat.shmem,
            _ => continue,
        };
        *slot = value.parse().ok();
    }
    stat
}

/// One line of a pressure file: the share of time tasks were stalled on
/// memory, as percentages over 10, 60 and 300 seconds, and the total stall time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressureLine {
    pub avg10: f64,
    pub avg60: f64,
    pub avg300: f64,
    pub total_us: u64,
}

/// `memory.pressure`: `some` is when at least one task stalled, `full` when all
/// non-idle tasks stalled at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pressure {
    pub some: PressureLine,
    pub full: PressureLine,
}

fn parse_pressure_line(line: &str) -> Result<PressureLine, String> {
    let mut avg10 = None;
    let mut avg60 = None;
    let mut avg300 = None;
    let mut total = None;
    for field in line.split_whitespace().skip(1) {
        let (key, value) = field
            .split_once('=')
            .ok_or(format!("no '=' in \"{field}\""))?;
        let bad = || format!("{key} is not a number: \"{value}\"");
        match key {
            "avg10" => avg10 = Some(value.parse::<f64>().map_err(|_| bad())?),
            "avg60" => avg60 = Some(value.parse::<f64>().map_err(|_| bad())?),
            "avg300" => avg300 = Some(value.parse::<f64>().map_err(|_| bad())?),
            "total" => total = Some(value.parse::<u64>().map_err(|_| bad())?),
            _ => {}
        }
    }
    match (avg10, avg60, avg300, total) {
        (Some(avg10), Some(avg60), Some(avg300), Some(total_us)) => Ok(PressureLine {
            avg10,
            avg60,
            avg300,
            total_us,
        }),
        _ => Err(format!("missing a field in \"{line}\"")),
    }
}

pub fn parse_pressure(text: &str) -> Result<Pressure, String> {
    let mut some = None;
    let mut full = None;
    for line in text.lines() {
        match line.split_whitespace().next() {
            Some("some") => some = Some(parse_pressure_line(line)?),
            Some("full") => full = Some(parse_pressure_line(line)?),
            _ => {}
        }
    }
    match (some, full) {
        (Some(some), Some(full)) => Ok(Pressure { some, full }),
        (None, _) => Err("no \"some\" line".into()),
        (_, None) => Err("no \"full\" line".into()),
    }
}

/// The cgroup v2 path in `/proc/self/cgroup`: the line that starts with `0::`.
pub fn parse_proc_cgroup(text: &str) -> Option<&str> {
    text.lines().find_map(|line| line.strip_prefix("0::"))
}

/// What the kernel charges to this process's cgroup.
#[derive(Clone, Debug, PartialEq)]
pub struct KernelView {
    /// The cgroup directory the values were read from.
    pub cgroup: PathBuf,
    /// `memory.current`: everything charged to the cgroup.
    pub current: u64,
    pub stat: MemoryStat,
    /// `None` when the kernel has pressure stall information turned off.
    pub pressure: Option<Pressure>,
}

/// Why there is no kernel view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelUnavailable {
    /// Built without the `linux` feature, or not on Linux.
    NotBuilt,
    /// This process is not in a cgroup v2 hierarchy.
    NoCgroupV2,
    Read {
        path: PathBuf,
        error: String,
    },
    Parse {
        path: PathBuf,
        reason: String,
    },
}

impl fmt::Display for KernelUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelUnavailable::NotBuilt => {
                f.write_str("not built for Linux with the \"linux\" feature")
            }
            KernelUnavailable::NoCgroupV2 => f.write_str("not in a cgroup v2 hierarchy"),
            KernelUnavailable::Read { path, error } => {
                write!(f, "cannot read {}: {error}", path.display())
            }
            KernelUnavailable::Parse { path, reason } => {
                write!(f, "cannot parse {}: {reason}", path.display())
            }
        }
    }
}

impl std::error::Error for KernelUnavailable {}

/// Read the kernel's view of this process's cgroup.
pub fn read() -> Result<KernelView, KernelUnavailable> {
    #[cfg(all(feature = "linux", target_os = "linux"))]
    {
        linux::read()
    }
    #[cfg(not(all(feature = "linux", target_os = "linux")))]
    {
        Err(KernelUnavailable::NotBuilt)
    }
}

#[cfg(all(feature = "linux", target_os = "linux"))]
mod linux {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    use super::{
        KernelUnavailable, KernelView, parse_memory_stat, parse_pressure, parse_proc_cgroup,
    };

    fn read_file(path: &Path) -> Result<String, KernelUnavailable> {
        fs::read_to_string(path).map_err(|e| KernelUnavailable::Read {
            path: path.to_path_buf(),
            error: e.to_string(),
        })
    }

    pub(super) fn read() -> Result<KernelView, KernelUnavailable> {
        let proc_cgroup = read_file(Path::new("/proc/self/cgroup"))?;
        let relative = parse_proc_cgroup(&proc_cgroup).ok_or(KernelUnavailable::NoCgroupV2)?;
        let cgroup = PathBuf::from("/sys/fs/cgroup").join(relative.trim_start_matches('/'));

        let current_path = cgroup.join("memory.current");
        let current = read_file(&current_path)?
            .trim()
            .parse::<u64>()
            .map_err(|e| KernelUnavailable::Parse {
                path: current_path.clone(),
                reason: e.to_string(),
            })?;

        let stat = parse_memory_stat(&read_file(&cgroup.join("memory.stat"))?);

        let pressure_path = cgroup.join("memory.pressure");
        let pressure = match fs::read_to_string(&pressure_path) {
            Ok(text) => Some(
                parse_pressure(&text).map_err(|reason| KernelUnavailable::Parse {
                    path: pressure_path.clone(),
                    reason,
                })?,
            ),
            // Pressure stall information is turned off in this kernel.
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => {
                return Err(KernelUnavailable::Read {
                    path: pressure_path,
                    error: e.to_string(),
                });
            }
        };

        Ok(KernelView {
            cgroup,
            current,
            stat,
            pressure,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // In the layout of a cgroup v2 memory.stat (Linux 6.x). The values are made up.
    const STAT: &str = "anon 182030336
file 61865984
kernel 9437184
kernel_stack 671744
pagetables 1724416
sec_pagetables 0
percpu 0
sock 4096
vmalloc 0
shmem 2162688
zswap 0
file_mapped 25481216
slab_reclaimable 3014656
slab_unreclaimable 2932736
slab 5947392
";

    #[test]
    fn reads_the_six_stat_keys() {
        assert_eq!(
            parse_memory_stat(STAT),
            MemoryStat {
                anon: Some(182030336),
                file: Some(61865984),
                kernel: Some(9437184),
                slab: Some(5947392),
                sock: Some(4096),
                shmem: Some(2162688),
            }
        );
    }

    #[test]
    fn a_missing_stat_key_stays_unknown() {
        // Kernels before 5.18 do not report "kernel".
        let older = STAT.replace("kernel 9437184\n", "");
        let stat = parse_memory_stat(&older);
        assert_eq!(stat.kernel, None);
        assert_eq!(stat.anon, Some(182030336));
    }

    #[test]
    fn a_garbled_stat_value_stays_unknown() {
        let stat = parse_memory_stat("anon 12x\nfile 7\n");
        assert_eq!(stat.anon, None);
        assert_eq!(stat.file, Some(7));
    }

    #[test]
    fn similar_keys_are_not_mistaken() {
        // "slab_reclaimable" and "kernel_stack" must not fill "slab" and "kernel".
        let stat = parse_memory_stat("slab_reclaimable 5\nkernel_stack 6\n");
        assert_eq!(stat.slab, None);
        assert_eq!(stat.kernel, None);
    }

    const PRESSURE: &str = "some avg10=1.25 avg60=0.40 avg300=0.08 total=123456
full avg10=0.50 avg60=0.10 avg300=0.02 total=65432
";

    #[test]
    fn reads_pressure() {
        let p = parse_pressure(PRESSURE).unwrap();
        assert_eq!(
            p.some,
            PressureLine {
                avg10: 1.25,
                avg60: 0.40,
                avg300: 0.08,
                total_us: 123456
            }
        );
        assert_eq!(
            p.full,
            PressureLine {
                avg10: 0.50,
                avg60: 0.10,
                avg300: 0.02,
                total_us: 65432
            }
        );
    }

    #[test]
    fn pressure_without_a_full_line_is_an_error() {
        let only_some = PRESSURE.lines().next().unwrap();
        assert_eq!(parse_pressure(only_some), Err("no \"full\" line".into()));
    }

    #[test]
    fn pressure_with_a_bad_number_is_an_error() {
        let bad = PRESSURE.replace("avg60=0.40", "avg60=x");
        assert!(parse_pressure(&bad).unwrap_err().contains("avg60"));
    }

    #[test]
    fn finds_the_v2_line_in_proc_self_cgroup() {
        let hybrid = "12:memory:/user.slice\n0::/user.slice/user-501.slice/session-3.scope\n";
        assert_eq!(
            parse_proc_cgroup(hybrid),
            Some("/user.slice/user-501.slice/session-3.scope")
        );
        assert_eq!(parse_proc_cgroup("0::/\n"), Some("/"));
        assert_eq!(parse_proc_cgroup("12:memory:/user.slice\n"), None);
    }

    #[cfg(all(feature = "linux", target_os = "linux"))]
    #[test]
    fn on_linux_reads_this_process_cgroup() {
        let view = read().expect("this test runs in a cgroup v2 hierarchy");
        assert!(view.cgroup.starts_with("/sys/fs/cgroup"));
        assert!(view.current > 0, "memory.current is 0");
        assert!(view.stat.anon.is_some(), "memory.stat has no anon line");
        assert!(view.stat.file.is_some(), "memory.stat has no file line");
        assert!(view.stat.shmem.is_some(), "memory.stat has no shmem line");
    }

    #[cfg(not(all(feature = "linux", target_os = "linux")))]
    #[test]
    fn off_linux_the_kernel_view_is_not_built() {
        assert_eq!(read(), Err(KernelUnavailable::NotBuilt));
    }
}
