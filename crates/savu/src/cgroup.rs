//! The kernel's view: what Linux charges to this process's cgroup (v2).
//!
//! The parsers build and run on every platform. Reading the files happens only
//! with the `linux` feature on Linux; elsewhere [`read`] says the view was not
//! built. A value the kernel does not report stays `None`, never 0.

use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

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

/// The directory of this process's cgroup, from its path in
/// `/proc/self/cgroup` (`membership`) and the text of `/proc/self/mountinfo`.
///
/// A cgroup2 mount shows the hierarchy from its root down, and mountinfo gives
/// that root in the same terms as `membership`: both are relative to the
/// process's cgroup namespace. The cgroup is under a mount whose root is the
/// cgroup or one of its ancestors. Mount parent ids determine whether that
/// path is visible: a mount over it (of any filesystem type) hides it. Line
/// order is not a visibility guarantee. The accounting files themselves must
/// also be uncovered: an individual file can be overmounted independently.
///
/// `None` when no mount qualifies. A path with `..` lies outside the cgroup
/// namespace, and the names it passes through cannot be seen from inside, so
/// it is never guessed at.
pub fn cgroup_dir(membership: &str, mountinfo: &str) -> Option<PathBuf> {
    let membership = Path::new(membership);
    if membership.components().any(|c| c == Component::ParentDir) {
        return None;
    }
    let mounts: Vec<_> = mountinfo.lines().filter_map(parse_mount).collect();
    mounts
        .iter()
        .filter(|mount| mount.cgroup2)
        .find_map(|mount| {
            // Component by component, so `/docker/ab` is not a prefix of
            // `/docker/abc`.
            let below = membership.strip_prefix(&mount.root).ok()?;
            let path = if below.as_os_str().is_empty() {
                mount.point.clone()
            } else {
                mount.point.join(below)
            };
            (visible(mount, &path, &mounts)
                && ["memory.current", "memory.stat", "memory.pressure"]
                    .iter()
                    .all(|file| visible(mount, &path.join(file), &mounts)))
            .then_some(path)
        })
}

struct Mount {
    id: u64,
    parent: u64,
    root: PathBuf,
    point: PathBuf,
    cgroup2: bool,
}

/// All filesystem types matter: a tmpfs can hide a cgroup2 mount.
/// The fields of mountinfo:
/// `ID PARENT MAJOR:MINOR ROOT MOUNT_POINT OPTIONS [OPTIONAL...] - TYPE SOURCE OPTIONS`.
fn parse_mount(line: &str) -> Option<Mount> {
    let fields: Vec<&str> = line.split(' ').collect();
    let separator = 6 + fields.get(6..)?.iter().position(|f| *f == "-")?;
    Some(Mount {
        id: fields.first()?.parse().ok()?,
        parent: fields.get(1)?.parse().ok()?,
        root: unescape(fields.get(3)?),
        point: unescape(fields.get(4)?),
        cgroup2: *fields.get(separator + 1)? == "cgroup2",
    })
}

fn visible(mount: &Mount, path: &Path, mounts: &[Mount]) -> bool {
    // A child mount over this path changes which filesystem/root it resolves
    // into, even if that child does not contain the process's cgroup.
    if mounts
        .iter()
        .any(|child| child.parent == mount.id && path.starts_with(&child.point))
    {
        return false;
    }
    // The mount itself can be hidden by an overmount of an ancestor. At each
    // ancestor, a sibling mounted over our branch's entry hides that branch.
    let mut branch = mount;
    for _ in 0..mounts.len() {
        let Some(parent) = mounts.iter().find(|m| m.id == branch.parent) else {
            // The parent of a namespace's root is outside its mount table.
            return true;
        };
        if mounts.iter().any(|sibling| {
            sibling.parent == parent.id
                && sibling.id != branch.id
                && branch.point.starts_with(&sibling.point)
        }) {
            return false;
        }
        branch = parent;
    }
    // Malformed cyclic parentage cannot establish a visible path.
    false
}

/// Undo the kernel's escaping of mountinfo paths: a space, tab, newline or
/// backslash is written as a backslash and three octal digits.
fn unescape(field: &str) -> PathBuf {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let code = (bytes[i] == b'\\')
            .then(|| bytes.get(i + 1..i + 4))
            .flatten()
            .filter(|digits| digits.iter().all(|d| (b'0'..=b'7').contains(d)))
            .and_then(|digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 8).ok());
        match code {
            Some(byte) => {
                out.push(byte);
                i += 4;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    PathBuf::from(String::from_utf8_lossy(&out).into_owned())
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
    /// A finite limit and the complete memory-controller hierarchy are required.
    IncompleteHierarchy {
        reason: String,
    },
    /// This process's cgroup, as `/proc/self/cgroup` names it, is not under
    /// any cgroup2 mount it can see. See [`cgroup_dir`].
    NotVisible {
        membership: String,
    },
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
            KernelUnavailable::IncompleteHierarchy { reason } => {
                write!(f, "incomplete cgroup hierarchy: {reason}")
            }
            KernelUnavailable::NotVisible { membership } => write!(
                f,
                "cgroup {membership} is not under any cgroup2 mount this process can see"
            ),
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

/// The tightest observed headroom in the process's complete cgroup hierarchy.
/// Reads are sequential, not an atomic kernel snapshot. The timestamp precedes
/// all I/O so callers can reject an observation that took too long to obtain.
#[derive(Clone, Debug)]
pub struct Headroom {
    pub cgroup: PathBuf,
    pub current: u64,
    pub limit: u64,
    pub observed_at: Instant,
}

impl Headroom {
    pub fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.current)
    }
}

/// Read every ancestor's `memory.current` and `memory.max`, retaining the least
/// remaining room. Subtree mounts, hidden files, missing data and a namespace
/// root with hidden parents fail closed. At least one finite limit is required.
pub fn read_headroom() -> Result<Headroom, KernelUnavailable> {
    #[cfg(all(feature = "linux", target_os = "linux"))]
    {
        linux::read_headroom()
    }
    #[cfg(not(all(feature = "linux", target_os = "linux")))]
    {
        Err(KernelUnavailable::NotBuilt)
    }
}

#[cfg(any(test, all(feature = "linux", target_os = "linux")))]
fn pressure_paths(membership: &str, mountinfo: &str) -> Option<Vec<PathBuf>> {
    let membership = Path::new(membership);
    if !membership.is_absolute() || membership.components().any(|c| c == Component::ParentDir) {
        return None;
    }
    let mounts: Vec<_> = mountinfo.lines().filter_map(parse_mount).collect();
    mounts
        .iter()
        .filter(|mount| mount.cgroup2 && mount.root == Path::new("/"))
        .find_map(|mount| {
            let leaf = mount.point.join(membership.strip_prefix("/").ok()?);
            let mut paths = Vec::new();
            for path in leaf.ancestors() {
                if !visible(mount, path, &mounts)
                    || !["memory.current", "memory.max", "cgroup.controllers"]
                        .iter()
                        .all(|file| visible(mount, &path.join(file), &mounts))
                {
                    return None;
                }
                paths.push(path.to_path_buf());
                if path == mount.point {
                    return Some(paths);
                }
            }
            None
        })
}

#[cfg(any(test, all(feature = "linux", target_os = "linux")))]
fn headroom_from_paths(
    paths: &[PathBuf],
    observed_at: Instant,
) -> Result<Headroom, KernelUnavailable> {
    fn read(path: &Path) -> Result<String, KernelUnavailable> {
        std::fs::read_to_string(path).map_err(|error| KernelUnavailable::Read {
            path: path.into(),
            error: error.to_string(),
        })
    }
    fn number(path: &Path, text: &str) -> Result<u64, KernelUnavailable> {
        text.trim()
            .parse()
            .map_err(|error: std::num::ParseIntError| KernelUnavailable::Parse {
                path: path.into(),
                reason: error.to_string(),
            })
    }
    let incomplete = |reason: &str| KernelUnavailable::IncompleteHierarchy {
        reason: reason.into(),
    };
    let root = paths
        .last()
        .ok_or_else(|| incomplete("no visible hierarchy root"))?;
    // Linux exposes memory.current/max on non-root cgroups, including one made
    // to look like '/' by a cgroup namespace. Such a root hides its ancestors.
    for file in ["memory.current", "memory.max"] {
        let path = root.join(file);
        match std::fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(KernelUnavailable::Read {
                    path,
                    error: error.to_string(),
                });
            }
            Ok(_) => {
                return Err(incomplete(
                    "mount root is a non-root cgroup; ancestor limits are hidden",
                ));
            }
        }
    }
    if !read(&root.join("cgroup.controllers"))?
        .split_whitespace()
        .any(|controller| controller == "memory")
    {
        return Err(incomplete(
            "memory controller is unavailable at the hierarchy root",
        ));
    }
    let mut tightest: Option<Headroom> = None;
    for path in &paths[..paths.len() - 1] {
        let current_path = path.join("memory.current");
        let current = number(&current_path, &read(&current_path)?)?;
        let limit_path = path.join("memory.max");
        let limit = read(&limit_path)?;
        if limit.trim() == "max" {
            continue;
        }
        let sample = Headroom {
            cgroup: path.clone(),
            current,
            limit: number(&limit_path, &limit)?,
            observed_at,
        };
        if tightest
            .as_ref()
            .is_none_or(|previous| sample.remaining() < previous.remaining())
        {
            tightest = Some(sample);
        }
    }
    tightest.ok_or_else(|| incomplete("no finite memory.max in the visible hierarchy"))
}

#[cfg(test)]
pub(crate) fn fixture_headroom(
    paths: &[PathBuf],
    observed_at: Instant,
) -> Result<Headroom, KernelUnavailable> {
    headroom_from_paths(paths, observed_at)
}

#[cfg(test)]
mod headroom_tests {
    use super::*;
    use std::fs;

    struct Hierarchy {
        paths: Vec<PathBuf>,
    }
    impl Hierarchy {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("savu-headroom-{}-{nonce}-{id}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let parent = root.join("parent");
            let leaf = parent.join("leaf");
            fs::create_dir_all(&leaf).unwrap();
            fs::write(root.join("cgroup.controllers"), "cpu memory io").unwrap();
            for (path, current, limit) in [(&parent, "60", "100"), (&leaf, "10", "1000")] {
                fs::write(path.join("memory.current"), current).unwrap();
                fs::write(path.join("memory.max"), limit).unwrap();
            }
            Self {
                paths: vec![leaf, parent, root],
            }
        }
        fn read(&self) -> Result<Headroom, KernelUnavailable> {
            headroom_from_paths(&self.paths, Instant::now())
        }
    }
    impl Drop for Hierarchy {
        fn drop(&mut self) {
            fs::remove_dir_all(self.paths.last().unwrap()).unwrap();
        }
    }

    #[test]
    fn parent_usage_including_siblings_limits_child_growth() {
        let hierarchy = Hierarchy::new();
        let headroom = hierarchy.read().unwrap();
        assert_eq!(headroom.cgroup, hierarchy.paths[1]);
        assert_eq!(headroom.remaining(), 40);
        fs::write(hierarchy.paths[1].join("memory.current"), "110").unwrap();
        assert_eq!(hierarchy.read().unwrap().remaining(), 0);
    }

    #[test]
    fn missing_or_malformed_ancestors_are_not_treated_as_unlimited() {
        let hierarchy = Hierarchy::new();
        fs::write(hierarchy.paths[1].join("memory.max"), "unknown").unwrap();
        assert!(matches!(
            hierarchy.read(),
            Err(KernelUnavailable::Parse { .. })
        ));
        fs::remove_file(hierarchy.paths[1].join("memory.current")).unwrap();
        assert!(matches!(
            hierarchy.read(),
            Err(KernelUnavailable::Read { .. })
        ));
    }

    #[test]
    fn unlimited_levels_are_known_but_not_an_operational_limit() {
        let hierarchy = Hierarchy::new();
        fs::write(hierarchy.paths[0].join("memory.max"), "max").unwrap();
        assert_eq!(hierarchy.read().unwrap().remaining(), 40);
        fs::write(hierarchy.paths[1].join("memory.max"), "max").unwrap();
        assert!(matches!(
            hierarchy.read(),
            Err(KernelUnavailable::IncompleteHierarchy { .. })
        ));
    }

    #[test]
    fn a_namespaced_root_with_hidden_parents_is_refused() {
        let hierarchy = Hierarchy::new();
        fs::write(hierarchy.paths[2].join("memory.max"), "max").unwrap();
        assert!(matches!(
            hierarchy.read(),
            Err(KernelUnavailable::IncompleteHierarchy { .. })
        ));
        fs::remove_file(hierarchy.paths[2].join("memory.max")).unwrap();
        fs::write(hierarchy.paths[2].join("cgroup.controllers"), "cpu io").unwrap();
        assert!(matches!(
            hierarchy.read(),
            Err(KernelUnavailable::IncompleteHierarchy { .. })
        ));
    }

    #[test]
    fn every_ancestor_and_limit_file_must_be_on_the_real_hierarchy() {
        let mount = "35 24 0:30 / /cgroup rw - cgroup2 cgroup2 rw\n";
        let paths = pressure_paths("/parent/leaf", mount).unwrap();
        assert_eq!(
            paths,
            vec![
                PathBuf::from("/cgroup/parent/leaf"),
                PathBuf::from("/cgroup/parent"),
                PathBuf::from("/cgroup")
            ]
        );
        for file in [
            "/cgroup/parent/memory.current",
            "/cgroup/parent/leaf/memory.max",
            "/cgroup/cgroup.controllers",
        ] {
            let mounts = format!("{mount}612 35 0:99 /fake {file} rw - tmpfs tmpfs rw\n");
            assert!(pressure_paths("/parent/leaf", &mounts).is_none());
            let alternate = format!("{mounts}700 24 0:30 / /alternate rw - cgroup2 cgroup2 rw\n");
            assert_eq!(
                pressure_paths("/parent/leaf", &alternate).unwrap()[0],
                PathBuf::from("/alternate/parent/leaf")
            );
        }
        assert!(
            pressure_paths(
                "/parent/leaf",
                "35 24 0:30 /parent /cgroup rw - cgroup2 cgroup2 rw\n"
            )
            .is_none()
        );
        assert!(pressure_paths("/../hidden", mount).is_none());
    }
}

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
    use std::path::Path;

    use super::{
        KernelUnavailable, KernelView, cgroup_dir, parse_memory_stat, parse_pressure,
        parse_proc_cgroup,
    };

    fn read_file(path: &Path) -> Result<String, KernelUnavailable> {
        fs::read_to_string(path).map_err(|e| KernelUnavailable::Read {
            path: path.to_path_buf(),
            error: e.to_string(),
        })
    }

    pub(super) fn read_headroom() -> Result<super::Headroom, KernelUnavailable> {
        let observed_at = std::time::Instant::now();
        let membership_file = Path::new("/proc/self/cgroup");
        let proc_cgroup = read_file(membership_file)?;
        let membership = parse_proc_cgroup(&proc_cgroup).ok_or(KernelUnavailable::NoCgroupV2)?;
        let mountinfo = read_file(Path::new("/proc/self/mountinfo"))?;
        let paths = super::pressure_paths(membership, &mountinfo).ok_or_else(|| {
            KernelUnavailable::IncompleteHierarchy {
                reason: "no uncovered mount of the complete hierarchy".into(),
            }
        })?;
        let headroom = super::headroom_from_paths(&paths, observed_at)?;
        if read_file(membership_file)? != proc_cgroup {
            return Err(KernelUnavailable::IncompleteHierarchy {
                reason: "cgroup membership changed during observation".into(),
            });
        }
        Ok(headroom)
    }

    pub(super) fn read() -> Result<KernelView, KernelUnavailable> {
        let proc_cgroup = read_file(Path::new("/proc/self/cgroup"))?;
        let membership = parse_proc_cgroup(&proc_cgroup).ok_or(KernelUnavailable::NoCgroupV2)?;
        let mountinfo_path = Path::new("/proc/self/mountinfo");
        let mountinfo = fs::read(mountinfo_path).map_err(|e| KernelUnavailable::Read {
            path: mountinfo_path.to_path_buf(),
            error: e.to_string(),
        })?;
        // A mount point that is not UTF-8 garbles only its own line.
        let mountinfo = String::from_utf8_lossy(&mountinfo);
        let cgroup =
            cgroup_dir(membership, &mountinfo).ok_or_else(|| KernelUnavailable::NotVisible {
                membership: membership.to_string(),
            })?;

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

    // In the layout of /proc/self/mountinfo on Ubuntu 24.04 (Linux 6.8). Only
    // the cgroup2 lines matter; the others are there to be skipped.
    const PROC: &str = "24 1 252:1 / / rw,relatime shared:1 - ext4 /dev/vda1 rw\n";
    const HOST: &str = "35 29 0:30 / /sys/fs/cgroup rw,nosuid,nodev,noexec,relatime \
                        shared:8 - cgroup2 cgroup2 rw,nsdelegate,memory_recursiveprot\n";
    const SESSION: &str = "/user.slice/user-501.slice/session-5.scope";

    fn dir(membership: &str, mountinfo: &str) -> Option<String> {
        cgroup_dir(membership, mountinfo).map(|d| d.display().to_string())
    }

    #[test]
    fn the_whole_hierarchy_mounted_at_sys_fs_cgroup() {
        let mountinfo = format!("{PROC}{HOST}");
        assert_eq!(
            dir(SESSION, &mountinfo).as_deref(),
            Some("/sys/fs/cgroup/user.slice/user-501.slice/session-5.scope")
        );
    }

    #[test]
    fn a_subtree_mounted_over_sys_fs_cgroup() {
        // The process's own cgroup bind-mounted over the whole hierarchy, as in
        // a container without a cgroup namespace. The later mount hides the
        // earlier one.
        let subtree = format!(
            "612 35 0:30 {SESSION} /sys/fs/cgroup rw,nosuid,nodev,noexec,relatime \
             - cgroup2 cgroup2 rw,nsdelegate,memory_recursiveprot\n"
        );
        let mountinfo = format!("{PROC}{HOST}{subtree}");
        assert_eq!(dir(SESSION, &mountinfo).as_deref(), Some("/sys/fs/cgroup"));
        let below = format!("{SESSION}/worker");
        assert_eq!(
            dir(&below, &mountinfo).as_deref(),
            Some("/sys/fs/cgroup/worker")
        );
    }

    #[test]
    fn cgroup2_mounted_elsewhere() {
        // Hybrid systems mount cgroup v2 at /sys/fs/cgroup/unified.
        let mountinfo = format!(
            "{PROC}30 24 0:26 / /sys/fs/cgroup/unified rw,nosuid shared:5 master:2 \
             - cgroup2 cgroup2 rw,nsdelegate\n\
             31 24 0:27 / /sys/fs/cgroup/memory rw,nosuid shared:6 - cgroup cgroup rw,memory\n"
        );
        assert_eq!(
            dir(SESSION, &mountinfo).as_deref(),
            Some("/sys/fs/cgroup/unified/user.slice/user-501.slice/session-5.scope")
        );
    }

    #[test]
    fn a_hidden_mount_is_not_a_fallback_for_an_unrelated_subtree() {
        let top = "612 35 0:30 /other /sys/fs/cgroup rw - cgroup2 cgroup2 rw\n";
        assert_eq!(dir(SESSION, &format!("{HOST}{top}")), None);
    }

    #[test]
    fn a_non_cgroup_mount_can_hide_the_cgroup_mount() {
        let top = "612 35 0:99 / /sys/fs/cgroup rw - tmpfs tmpfs rw\n";
        assert_eq!(dir(SESSION, &format!("{HOST}{top}")), None);
    }

    #[test]
    fn mount_parent_ids_not_line_order_determine_visibility() {
        let top = format!("612 35 0:30 {SESSION} /sys/fs/cgroup rw - cgroup2 cgroup2 rw\n");
        assert_eq!(
            dir(SESSION, &format!("{top}{HOST}")).as_deref(),
            Some("/sys/fs/cgroup")
        );
    }

    #[test]
    fn an_overmount_of_an_ancestor_hides_its_cgroup_mount() {
        let sys = "29 24 0:10 / /sys rw - sysfs sysfs rw\n";
        let top = "613 29 0:99 / /sys rw - tmpfs tmpfs rw\n";
        assert_eq!(dir(SESSION, &format!("{PROC}{sys}{HOST}{top}")), None);
    }

    #[test]
    fn an_uncovered_alternate_mount_is_still_usable() {
        let alternate = "700 24 0:30 / /cgroup rw - cgroup2 cgroup2 rw\n";
        let top = "612 35 0:30 /other /sys/fs/cgroup rw - cgroup2 cgroup2 rw\n";
        assert_eq!(
            dir(SESSION, &format!("{PROC}{alternate}{HOST}{top}")).as_deref(),
            Some("/cgroup/user.slice/user-501.slice/session-5.scope")
        );
    }

    fn file_overmount(file: &str) -> String {
        format!("612 35 0:99 /fake /sys/fs/cgroup{SESSION}/{file} rw - tmpfs tmpfs rw\n")
    }

    #[test]
    fn an_overmounted_memory_current_is_not_accounting() {
        assert_eq!(
            dir(
                SESSION,
                &format!("{HOST}{}", file_overmount("memory.current"))
            ),
            None
        );
    }

    #[test]
    fn an_overmounted_memory_stat_is_not_accounting() {
        assert_eq!(
            dir(SESSION, &format!("{HOST}{}", file_overmount("memory.stat"))),
            None
        );
    }

    #[test]
    fn an_overmounted_memory_pressure_is_not_accounting() {
        assert_eq!(
            dir(
                SESSION,
                &format!("{HOST}{}", file_overmount("memory.pressure"))
            ),
            None
        );
    }

    #[test]
    fn a_file_overmount_does_not_hide_an_uncovered_alternative() {
        let alternate = "700 24 0:30 / /cgroup rw - cgroup2 cgroup2 rw\n";
        let mountinfo = format!(
            "{PROC}{HOST}{}{alternate}",
            file_overmount("memory.current")
        );
        assert_eq!(
            dir(SESSION, &mountinfo).as_deref(),
            Some("/cgroup/user.slice/user-501.slice/session-5.scope")
        );
    }

    #[test]
    fn an_unread_file_overmount_does_not_hide_accounting() {
        let mountinfo = format!("{HOST}{}", file_overmount("memory.current.backup"));
        assert_eq!(
            dir(SESSION, &mountinfo).as_deref(),
            Some("/sys/fs/cgroup/user.slice/user-501.slice/session-5.scope")
        );
    }

    #[test]
    fn a_cgroup_namespace_with_its_own_mount() {
        // Inside a cgroup namespace both paths are relative to its root.
        let mountinfo = format!("{PROC}{HOST}");
        assert_eq!(dir("/", &mountinfo).as_deref(), Some("/sys/fs/cgroup"));
    }

    #[test]
    fn a_cgroup_outside_every_visible_mount_is_not_guessed() {
        // A cgroup namespace that kept the host's mount: the mount's root lies
        // three levels above the namespace's, and the names of those levels
        // are not visible from inside.
        let inherited = "35 29 0:30 /../../.. /sys/fs/cgroup rw shared:8 - cgroup2 cgroup2 rw\n";
        assert_eq!(dir("/", inherited), None);
        // The process's cgroup lies outside its own namespace.
        assert_eq!(dir("/../sibling.scope", HOST), None);
        // A mount whose root matches only part of a name.
        let partial = "40 29 0:30 /docker/ab /sys/fs/cgroup rw - cgroup2 cgroup2 rw\n";
        assert_eq!(dir("/docker/abc", partial), None);
        // No cgroup2 mount at all, and a cgroup2 source on another file system.
        let v1_only = "31 24 0:27 / /sys/fs/cgroup/memory rw - cgroup cgroup rw,memory\n\
                       32 24 0:28 / /mnt rw - tmpfs cgroup2 rw\n";
        assert_eq!(dir(SESSION, v1_only), None);
    }

    #[test]
    fn mount_points_are_unescaped() {
        // The kernel writes a space in a mount point as \040.
        let mountinfo = "35 29 0:30 / /mnt/cgroup\\040two rw - cgroup2 cgroup2 rw\n";
        assert_eq!(
            dir("/a.scope", mountinfo).as_deref(),
            Some("/mnt/cgroup two/a.scope")
        );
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
