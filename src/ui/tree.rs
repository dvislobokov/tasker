//! The snapshot owns process data. Nodes refer to it by index for one refresh only.
use super::Sort;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use tasker::data::{Gpu, Kind, Process, ProcessKey, Usage};
use tasker::prefs::ProcessView;

#[derive(Default)]
pub(super) struct Branch {
    pub parent: Option<usize>,
    children: Vec<usize>,
    pub depth: usize,
    pub count: usize,
    pub total: Usage,
    pub sockets: u32,
    pub open: bool,
}
impl Branch {
    pub fn folded(&self) -> bool {
        self.count > 1 && !self.open
    }

    fn include(&mut self, usage: Usage, count: usize, sockets: u32) {
        self.count += count;
        self.total.cpu = (self.total.cpu + usage.cpu).min(100.);
        self.total.memory = self.total.memory.saturating_add(usage.memory);
        self.total.disk += usage.disk;
        if let Some(rate) = usage.network {
            *self.total.network.get_or_insert(0.) += rate;
        }
        self.sockets = self.sockets.saturating_add(sockets);
    }
}

#[derive(Default)]
pub(super) struct Forest {
    pub nodes: Vec<Branch>,
    pub counts: [usize; 4],
    roots: Vec<usize>,
}

fn category(kind: Kind) -> usize {
    match kind {
        Kind::App => 1,
        Kind::Background => 2,
        Kind::System => 3,
    }
}

// FILETIME and the fallback Unix timestamp can coexist in a Windows snapshot.
fn born_after(a: ProcessKey, b: ProcessKey) -> bool {
    const EPOCH: u64 = 116_444_736_000_000_000;
    let seconds = |value: u64| {
        if value >= EPOCH {
            (value - EPOCH) / 10_000_000
        } else {
            value
        }
    };
    if (a.started >= EPOCH) == (b.started >= EPOCH) {
        a.started > b.started
    } else {
        seconds(a.started) > seconds(b.started)
    }
}

fn executable(p: &Process) -> String {
    let path = p.pin_id();
    if tasker::monitor::docker_component(&p.binary) {
        let normalized = path.replace('\\', "/").to_ascii_lowercase();
        for dir in ["/docker/docker/", "/docker.app/", "/docker-desktop/"] {
            if let Some((prefix, _)) = normalized.split_once(dir) {
                return format!("family:{prefix}{dir}");
            }
        }
    }
    if cfg!(target_os = "macos")
        && let Some((bundle, _)) = path.split_once(".app/Contents/")
    {
        return format!("{bundle}.app");
    }
    if cfg!(windows) {
        path.to_ascii_lowercase()
    } else {
        path
    }
}

// Application grouping keeps a browser visible even when Explorer launched it.
// The precise OS parent relationships remain available in the PID tree.
fn applications(processes: &[Process], matched: &[usize], nodes: &mut [Branch]) {
    let mut groups = HashMap::<(String, &str), Vec<usize>>::new();
    for &i in matched {
        let p = &processes[i];
        if p.owner == "—" && p.exe.is_none() {
            continue;
        }
        groups.entry((executable(p), &p.owner)).or_default().push(i);
    }
    for ids in groups.into_values().filter(|v| v.len() > 1) {
        let pids: HashSet<_> = ids.iter().map(|&i| processes[i].key.pid).collect();
        let child = |i: usize| processes[i].parent.is_some_and(|p| pids.contains(&p));
        let application = ids.iter().any(|&i| {
            let p = &processes[i];
            p.kind == Kind::App
                || tasker::monitor::app_identity(&p.binary)
                    .or_else(|| tasker::monitor::app_identity(p.exe.as_deref()?.to_str()?))
                    .is_some_and(|(_, icon)| {
                        tasker::monitor::is_browser_icon(icon)
                            || matches!(
                                icon,
                                "code"
                                    | "codium"
                                    | "cursor"
                                    | "windsurf"
                                    | "discord"
                                    | "slack"
                                    | "spotify"
                                    | "docker"
                            )
                    })
        });
        // Independent instances of a system host, shell or interpreter are not a family.
        if !application {
            continue;
        }
        let &leader = ids
            .iter()
            .min_by_key(|&&i| {
                let p = &processes[i];
                (
                    p.kind != Kind::App,
                    p.name != "Docker Desktop" && tasker::monitor::docker_component(&p.binary),
                    child(i),
                    p.key.started,
                    p.key.pid,
                )
            })
            .unwrap();
        for i in ids {
            if i != leader {
                nodes[i].parent = Some(leader);
            }
        }
    }
}

impl Forest {
    pub fn build(
        processes: &[Process],
        mut matched: Vec<usize>,
        view: ProcessView,
        tab: usize,
        expanded: &HashMap<ProcessKey, bool>,
        gpus: &[Gpu],
    ) -> Self {
        let mut nodes: Vec<Branch> = processes
            .iter()
            .map(|p| Branch {
                count: 1,
                total: p.usage,
                sockets: p.sockets,
                ..Default::default()
            })
            .collect();
        if view == ProcessView::Applications {
            applications(processes, &matched, &mut nodes);
        }
        let mut counts = [matched.len(), 0, 0, 0];
        matched.retain(|&i| {
            let group = category(processes[nodes[i].parent.unwrap_or(i)].kind);
            counts[group] += 1;
            tab == 0 || tab == group
        });

        if view == ProcessView::Tree {
            let by_pid = matched
                .iter()
                .map(|&i| (processes[i].key.pid, i))
                .collect::<HashMap<_, _>>();
            for &i in &matched {
                let p = &processes[i];
                if let Some(parent) = p.parent.and_then(|pid| by_pid.get(&pid).copied())
                    && parent != i
                    && !born_after(processes[parent].key, p.key)
                {
                    nodes[i].parent = Some(parent);
                }
            }
            // A stale equal-second PID pair must never cause a loop or hide the entire subtree.
            let mut seen = vec![0u8; nodes.len()];
            let mut path = Vec::new();
            for &first in &matched {
                let mut i = first;
                while seen[i] == 0 {
                    seen[i] = 1;
                    path.push(i);
                    let Some(parent) = nodes[i].parent else { break };
                    if seen[parent] == 1 {
                        nodes[i].parent = None;
                        break;
                    }
                    i = parent;
                }
                for i in path.drain(..) {
                    seen[i] = 2;
                }
            }
        }
        let mut roots = Vec::new();
        for &i in &matched {
            if let Some(parent) = nodes[i].parent {
                nodes[parent].children.push(i);
            } else {
                roots.push(i);
            }
        }
        let mut order = roots.clone();
        let mut next = 0;
        while next < order.len() {
            let i = order[next];
            nodes[i].depth = nodes[i].parent.map_or(0, |p| nodes[p].depth + 1);
            let p = &processes[i];
            let auto_open = view == ProcessView::Tree
                && (p.key.pid <= 4
                    || matches!(
                        p.binary.to_ascii_lowercase().as_str(),
                        "explorer.exe" | "services.exe" | "wininit.exe" | "launchd" | "systemd"
                    ));
            nodes[i].open =
                !nodes[i].children.is_empty() && expanded.get(&p.key).copied().unwrap_or(auto_open);
            order.extend_from_slice(&nodes[i].children);
            next += 1;
        }
        // A collapsed family can occupy several engines concurrently. Add only
        // time spent on the same physical engine before taking the maximum.
        let mut pending = HashMap::<usize, HashMap<(usize, u32), f32>>::new();
        for &i in order.iter().rev() {
            if nodes[i].parent.is_some() || nodes[i].count > 1 {
                for (device, gpu) in gpus.iter().enumerate() {
                    if let Some(loads) = gpu.processes.get(&processes[i].key.pid) {
                        let totals = pending.entry(i).or_default();
                        for &(engine, load) in loads {
                            *totals.entry((device, engine)).or_default() += load;
                        }
                    }
                }
                if let Some(totals) = pending.remove(&i) {
                    nodes[i].total.gpu =
                        Some(totals.values().copied().fold(0., f32::max).min(100.));
                    if let Some(parent) = nodes[i].parent {
                        let target = pending.entry(parent).or_default();
                        for (engine, value) in totals {
                            *target.entry(engine).or_default() += value;
                        }
                    }
                }
            }
            let node = &nodes[i];
            if let Some(parent) = node.parent {
                let (usage, count, sockets) = (node.total, node.count, node.sockets);
                nodes[parent].include(usage, count, sockets);
            }
        }
        Self {
            nodes,
            counts,
            roots,
        }
    }

    // Sort siblings by the branch total, keeping the group in place while it opens.
    pub fn rows(&self, processes: &[Process], sort: Sort, descending: bool) -> Vec<usize> {
        let compare = |&a: &usize, &b: &usize| {
            let (left, right) = (&processes[a], &processes[b]);
            let (l, r) = (&self.nodes[a], &self.nodes[b]);
            let order = match sort {
                Sort::Name => left.name.cmp(&right.name),
                Sort::Pid => left.key.pid.cmp(&right.key.pid),
                Sort::Owner => left.owner.cmp(&right.owner),
                Sort::Cpu => l.total.cpu.total_cmp(&r.total.cpu),
                Sort::Memory => l.total.memory.cmp(&r.total.memory),
                Sort::Disk => l.total.disk.total().total_cmp(&r.total.disk.total()),
                Sort::Read => l.total.disk.read.total_cmp(&r.total.disk.read),
                Sort::Write => l.total.disk.write.total_cmp(&r.total.disk.write),
                Sort::Network => match (l.total.network, r.total.network) {
                    (Some(a), Some(b)) => a.total_cmp(&b),
                    (Some(_), None) => return Ordering::Less,
                    (None, Some(_)) => return Ordering::Greater,
                    (None, None) => l.sockets.cmp(&r.sockets),
                },
                Sort::Gpu => match (l.total.gpu, r.total.gpu) {
                    (Some(a), Some(b)) => a.total_cmp(&b),
                    (None, Some(_)) => return Ordering::Greater,
                    (Some(_), None) => return Ordering::Less,
                    (None, None) => Ordering::Equal,
                },
            };
            let order = if descending { order.reverse() } else { order };
            order.then_with(|| left.key.cmp(&right.key))
        };
        let mut stack = self.roots.clone();
        let sort_reversed = |b: &usize, a: &usize| -> Ordering { compare(a, b) };
        stack.sort_unstable_by(sort_reversed);
        let mut rows = Vec::with_capacity(self.counts[0]);
        while let Some(i) = stack.pop() {
            rows.push(i);
            if self.nodes[i].open {
                let start = stack.len();
                stack.extend_from_slice(&self.nodes[i].children);
                stack[start..].sort_unstable_by(sort_reversed);
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn process(pid: u32, parent: Option<u32>, binary: &str) -> Process {
        Process {
            key: ProcessKey { pid, started: 100 },
            parent,
            name: tasker::monitor::display_name(binary),
            binary: binary.to_string(),
            exe: Some(binary.into()),
            owner: "Иван".into(),
            kind: Kind::Background,
            usage: Usage {
                cpu: 1.,
                gpu: None,
                memory: 2,
                disk: tasker::data::IoRates {
                    read: 1.,
                    write: 2.,
                },
                network: None,
            },
            sockets: 4,
            threads: Some(1),
            runtime: 1,
            paused: false,
            protected: false,
        }
    }

    fn forest(ps: &[Process], view: ProcessView, open: &[usize]) -> Forest {
        let expanded = open.iter().map(|&i| (ps[i].key, true)).collect();
        Forest::build(ps, (0..ps.len()).collect(), view, 0, &expanded, &[])
    }

    #[test]
    fn network_counts_measured_children_and_sorts_by_rate_before_socket_count() {
        let mut ps = vec![
            process(10, None, "browser"),
            process(11, Some(10), "helper"),
            process(12, Some(10), "helper"),
            process(20, None, "other"),
            process(30, None, "unknown"),
        ];
        ps[1].usage.network = Some(12.);
        ps[2].usage.network = Some(23.);
        ps[3].usage.network = Some(17.);
        ps[3].sockets = 75;
        ps[4].sockets = 400;
        let tree = forest(&ps, ProcessView::Tree, &[]);
        assert_eq!(tree.nodes[0].total.network, Some(35.));
        assert_eq!(tree.nodes[4].total.network, None);
        assert_eq!(tree.rows(&ps, Sort::Network, true), [0, 3, 4]);
        assert_eq!(tree.rows(&ps, Sort::Network, false), [3, 0, 4]);
    }

    #[test]
    fn chrome_is_one_row_with_totals_and_an_expandable_main_pid() {
        let mut ps = vec![
            process(10, None, "explorer.exe"),
            process(20, Some(10), "chrome.exe"),
        ];
        ps[1].kind = Kind::App;
        ps.extend((21..=65).map(|id| process(id, Some(20), "chrome.exe")));
        let grouped = forest(&ps, ProcessView::Applications, &[]);
        assert_eq!(grouped.counts, [47, 46, 1, 0]);
        assert_eq!(grouped.rows(&ps, Sort::Memory, true), vec![1, 0]);
        let chrome = &grouped.nodes[1];
        assert!(chrome.folded());
        assert_eq!(chrome.count, 46);
        assert_eq!(chrome.total.cpu, 46.);
        assert_eq!(chrome.total.memory, 92);
        assert_eq!(chrome.total.disk.read, 46.);
        assert_eq!(chrome.total.disk.write, 92.);
        assert_eq!(chrome.total.disk.total(), 138.);
        assert_eq!(chrome.sockets, 184);
        let opened = forest(&ps, ProcessView::Applications, &[1]);
        assert_eq!(opened.rows(&ps, Sort::Memory, true).len(), 47);
        assert_eq!(opened.nodes[42].parent, Some(1));
        assert_eq!(opened.nodes[42].depth, 1);
        assert_eq!(opened.nodes[1].total.memory, 92);
        let flat = forest(&ps, ProcessView::Flat, &[]);
        assert_eq!(flat.rows(&ps, Sort::Pid, false).len(), 47);
        assert!(
            flat.nodes
                .iter()
                .all(|n| n.count == 1 && n.parent.is_none())
        );
    }

    #[test]
    fn browser_channels_group_and_command_line_tools_stay_independent() {
        let ps = [
            process(1, None, "chromium"),
            process(2, Some(1), "chromium"),
            process(3, None, "firefox-nightly"),
            process(4, Some(3), "firefox-nightly"),
            process(5, None, "cargo"),
            process(6, None, "cargo"),
        ];
        let grouped = forest(&ps, ProcessView::Applications, &[]);
        assert_eq!(grouped.nodes[0].count, 2);
        assert_eq!(grouped.nodes[2].count, 2);
        assert_eq!(grouped.nodes[4].count, 1);
        assert_eq!(grouped.nodes[5].count, 1);
    }

    #[test]
    fn gpu_group_totals_respect_adapter_and_engine_boundaries() {
        let ps = [
            process(10, None, "chrome.exe"),
            process(11, Some(10), "chrome.exe"),
            process(12, None, "idle.exe"),
        ];
        let gpus = [
            Gpu {
                processes: HashMap::from([(10, vec![(0, 24.), (2, 35.)]), (11, vec![(0, 26.)])]),
                ..Default::default()
            },
            Gpu {
                processes: HashMap::from([(11, vec![(0, 43.)])]),
                ..Default::default()
            },
        ];
        let forest = Forest::build(
            &ps,
            vec![0, 1, 2],
            ProcessView::Applications,
            0,
            &HashMap::new(),
            &gpus,
        );
        assert_eq!(forest.nodes[0].total.gpu, Some(50.));
        assert_eq!(forest.nodes[1].total.gpu, Some(43.));
        assert_eq!(forest.rows(&ps, Sort::Gpu, false), vec![0, 2]);
        assert_eq!(forest.rows(&ps, Sort::Gpu, true), vec![0, 2]);
    }

    #[test]
    fn docker_groups_packaged_helpers_even_without_a_visible_window() {
        let mut ps = vec![
            process(10, Some(99), "Docker Desktop.exe"),
            process(11, Some(10), "Docker Desktop.exe"),
            process(12, Some(10), "Docker Desktop.exe"),
            process(13, Some(21), "Docker Desktop.exe"),
            process(20, Some(10), "com.docker.backend.exe"),
            process(21, Some(20), "com.docker.backend.exe"),
            process(22, Some(21), "com.docker.build.exe"),
            process(30, Some(78), "docker.exe"),
            process(31, Some(79), "docker.exe"),
        ];
        for p in &mut ps {
            let sub = match p.binary.as_str() {
                "Docker Desktop.exe" => "",
                "docker.exe" => "resources/bin/",
                _ => "resources/",
            };
            p.exe = Some(format!("C:/Program Files/Docker/Docker/{sub}{}", p.binary).into());
        }
        let mut other = ps[8].clone();
        other.key.pid = 33;
        other.exe = Some("D:/Dev/docker.exe".into());
        ps.push(other);
        let grouped = forest(&ps, ProcessView::Applications, &[]);
        assert_eq!(grouped.rows(&ps, Sort::Memory, true), vec![0, 9]);
        assert_eq!(grouped.nodes[0].count, 9);
        assert_eq!(grouped.nodes[0].total.memory, 18);
        assert_eq!(ps[4].name, "com.docker.backend");
        assert_eq!(ps[6].name, "com.docker.build");
        let opened = forest(&ps, ProcessView::Applications, &[0]);
        assert_eq!(opened.rows(&ps, Sort::Pid, false).len(), 10);
    }

    #[test]
    fn owners_executables_and_independent_workers_stay_separate() {
        let mut ps = vec![
            process(10, None, "chrome.exe"),
            process(20, None, "chrome.exe"),
            process(30, None, "chrome.exe"),
            process(40, None, "svchost.exe"),
            process(41, None, "svchost.exe"),
        ];
        ps[1].owner = "Анна".into();
        ps[2].exe = Some("other/chrome.exe".into());
        let grouped = forest(&ps, ProcessView::Applications, &[]);
        assert_eq!(grouped.rows(&ps, Sort::Pid, false), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn tree_sorts_siblings_and_promotes_filtered_children() {
        let ps = vec![
            process(60, Some(50), "worker"),
            process(50, Some(40), "service"),
            process(40, None, "parent"),
            process(70, Some(40), "other"),
        ];
        let tree = forest(&ps, ProcessView::Tree, &[1, 2]);
        assert_eq!(tree.rows(&ps, Sort::Pid, true), vec![2, 3, 1, 0]);
        assert_eq!(tree.nodes[0].depth, 2);
        assert_eq!(tree.nodes[2].count, 4);
        let filtered = Forest::build(&ps, vec![0], ProcessView::Tree, 0, &HashMap::new(), &[]);
        assert_eq!(filtered.rows(&ps, Sort::Pid, true), vec![0]);
        assert_eq!(filtered.nodes[0].depth, 0);
    }

    #[test]
    fn reused_pid_cycles_and_missing_parents_cannot_hide_a_process() {
        let mut ps = vec![
            process(10, Some(20), "a"),
            process(20, Some(10), "b"),
            process(30, Some(30), "self"),
            process(40, Some(999), "orphan"),
            process(50, Some(60), "old"),
            process(60, None, "new"),
        ];
        ps[5].key.started += 1;
        let tree = forest(&ps, ProcessView::Tree, &[0, 1, 2, 3, 4, 5]);
        assert!(tree.nodes[4].parent.is_none());
        let mut visible = tree.rows(&ps, Sort::Pid, true);
        visible.sort_unstable();
        assert_eq!(visible, vec![0, 1, 2, 3, 4, 5]);
        let mut map = HashMap::new();
        map.insert(
            ProcessKey {
                started: 30,
                pid: 10,
            },
            true,
        );
        let ps = [
            process(10, None, "chrome.exe"),
            process(11, Some(10), "chrome.exe"),
        ];
        let tree = Forest::build(&ps, vec![0, 1], ProcessView::Applications, 0, &map, &[]);
        assert!(tree.nodes[0].folded());
    }
}
