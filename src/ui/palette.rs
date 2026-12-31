//! Cross-view search. Keep commands bound to identities, never to a row index
//! from a previous snapshot.
use super::*;

struct Hit {
    glyph: &'static str,
    title: String,
    detail: String,
    action: Cmd,
}

#[derive(Default)]
pub(super) struct Palette {
    hits: Vec<Hit>,
    cursor: usize,
    scroll: ScrollHandle,
}

impl Palette {
    pub fn step(&mut self, up: bool) {
        let n = self.hits.len();
        if n == 0 {
            return;
        }
        self.cursor = (self.cursor + if up { n - 1 } else { 1 }) % n;
        self.scroll.scroll_to_item(self.cursor);
    }

    pub fn selected(&self) -> Option<Cmd> {
        self.hits.get(self.cursor).map(|h| h.action.clone())
    }
}

fn score(query: &str, values: &[&str]) -> Option<u8> {
    if query.is_empty() {
        return Some(0);
    }
    values
        .iter()
        .filter_map(|s| {
            let lower = s.to_lowercase();
            if lower == query {
                Some(0)
            } else if lower.starts_with(query) {
                Some(1)
            } else if lower.contains(query) {
                Some(2)
            } else {
                None
            }
        })
        .min()
}

fn file_query(text: &str) -> Option<&std::path::Path> {
    // Preserve the original case, including paths copied with quotes from
    // Explorer. Filesystem access only happens once the user selects the hit.
    let path = std::path::Path::new(text.trim().trim_matches('"'));
    (path.is_absolute() && path.file_name().is_some()).then_some(path)
}

fn port(address: &str) -> &str {
    address.rsplit_once(':').map_or("", |(_, p)| p)
}

impl Tasker {
    pub(super) fn update_palette(&mut self, reset: bool, cx: &Context<Self>) {
        let input = self.program.read(cx).text.trim();
        let query = input.to_lowercase();
        let mut hits = Vec::new();
        let mut add = |score: u8, glyph, title: String, detail: String, action| {
            hits.push((
                score,
                Hit {
                    glyph,
                    title,
                    detail,
                    action,
                },
            ));
        };
        if let Some(path) = file_query(input) {
            add(
                0,
                "file-search",
                tr::find_file_users().into(),
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                Cmd::InspectFile(path.to_owned()),
            );
        }
        for (glyph, name, alias, action) in [
            (
                "file-search",
                tr::find_file_users(),
                "file lock",
                Modal::FileUsers,
            ),
            (
                "thermometer",
                tr::temperatures(),
                "°c sensors",
                Modal::Temperatures,
            ),
            ("plus", tr::run_program(), "", Modal::Launch),
            ("settings", tr::settings(), "", Modal::Settings),
            ("keyboard", tr::shortcuts(), "", Modal::Shortcuts),
        ] {
            if let Some(rank) = score(&query, &[name, alias]) {
                add(rank, glyph, name.into(), String::new(), Cmd::Modal(action));
            }
        }
        for page in Page::ALL {
            if let Some(rank) = score(&query, &[page.title()]) {
                add(
                    rank,
                    page.icon(),
                    page.title().into(),
                    tr::switch_view().into(),
                    Cmd::Go(page),
                );
            }
        }
        if !query.is_empty() {
            for &(backend, name) in Backend::ALL {
                if let Some(rank) = score(&query, &[name]) {
                    add(
                        rank,
                        "component",
                        name.into(),
                        tr::environments().into(),
                        Cmd::Backend(backend),
                    );
                }
            }
            for item in &self.environments.inventory.entries {
                if item.matches(&query) {
                    let rank = score(&query, &[&item.name, &item.ports, &item.image]).unwrap_or(2);
                    add(
                        rank,
                        "component",
                        item.name.clone(),
                        item.status.clone(),
                        Cmd::Modal(Modal::Environment(item.id.clone())),
                    );
                }
            }
            for p in &self.sample.processes {
                let pid = p.key.pid.to_string();
                let path = p
                    .exe
                    .as_deref()
                    .and_then(|path| path.to_str())
                    .unwrap_or_default();
                if let Some(rank) = score(&query, &[&p.name, &p.binary, &pid, &p.owner, path]) {
                    add(
                        rank,
                        "app-window",
                        p.name.clone(),
                        format!("PID {pid}  ·  {}", p.owner),
                        Cmd::Modal(Modal::Process(p.key)),
                    );
                }
            }
            for s in &self.sample.sockets {
                let remote = s.remote.as_deref().unwrap_or_default();
                let pid = s.pid.map(|v| v.to_string()).unwrap_or_default();
                if let Some(rank) = score(
                    &query,
                    &[
                        &s.local,
                        remote,
                        s.protocol,
                        &pid,
                        port(&s.local),
                        port(remote),
                    ],
                ) {
                    let owner = s
                        .pid
                        .and_then(|pid| self.sample.by_pid(pid))
                        .map(|p| p.name.as_str());
                    let mut addr = s.local.clone();
                    if !remote.is_empty() {
                        addr.push_str(" → ");
                        addr.push_str(remote);
                    }
                    add(
                        rank,
                        "network",
                        addr,
                        if pid.is_empty() {
                            format!("{}  ·  {}", s.protocol, s.state)
                        } else {
                            format!(
                                "{}  ·  PID {pid}  ·  {}",
                                s.protocol,
                                owner.unwrap_or(&s.state)
                            )
                        },
                        Cmd::Modal(Modal::Connection(s.clone())),
                    );
                }
            }
            for service in &self.services {
                let pid = service.pid.map(|v| v.to_string()).unwrap_or_default();
                if let Some(rank) = score(
                    &query,
                    &[&service.title, &service.name, &pid, &service.description],
                ) {
                    add(
                        rank,
                        "layers",
                        service.title.clone(),
                        format!("{}  ·  {}", tr::service(), service.state.label()),
                        Cmd::Service(service.name.clone()),
                    );
                }
            }
            for item in &self.startups {
                if let Some(rank) = score(
                    &query,
                    &[&item.name, &item.command, &item.source, &item.key],
                ) {
                    add(
                        rank,
                        "rocket",
                        item.name.clone(),
                        format!("{} · {}", tr::startup(), item.source),
                        Cmd::Modal(Modal::Startup(item.clone())),
                    );
                }
            }
        }
        hits.sort_by_key(|h| h.0);
        let palette = &mut self.palette;
        let old = palette.hits.get(palette.cursor);
        palette.cursor = if reset || palette.cursor == 0 {
            0
        } else {
            old.and_then(|prev| {
                hits.iter()
                    .take(80)
                    .position(|(_, h)| h.title == prev.title && h.detail == prev.detail)
            })
            .unwrap_or_default()
        };
        if reset {
            palette.scroll.set_offset(Point::default());
        }
        palette.hits = hits.into_iter().take(80).map(|(_, h)| h).collect();
    }

    pub(super) fn palette_view(&self, cx: &mut Context<Self>) -> Div {
        let palette = &self.palette;
        let mut list = col()
            .id("search-results")
            .track_scroll(&palette.scroll)
            .overflow_y_scroll()
            .max_h(px((self.layout.height - 230.).clamp(152., 392.)));
        for (i, hit) in palette.hits.iter().enumerate() {
            let selected = i == palette.cursor;
            let image = match hit.action {
                Cmd::Modal(Modal::Process(key)) => {
                    self.sample.process(key).map(|p| self.process_icon(p, 18.))
                }
                _ => None,
            };
            let item = row()
                .gap(px(12.))
                .rounded(px(7.))
                .h(px(39.))
                .flex_shrink_0()
                .px(px(10.))
                .when(selected, |d| d.bg(SELECT.rgb()))
                .hover(|d| d.bg(HOVER.rgb()))
                .child(image.unwrap_or_else(|| {
                    row().child(icon(hit.glyph, 18., if selected { ACCENT } else { MUTED }))
                }))
                .child(clipped(hit.title.clone(), 14., INK).flex_1())
                .child(hint(hit.detail.clone()).max_w(px(230.)))
                .when(selected, |d| d.child(keys("Enter")));
            list = list.child(self.click(("search-hit", i), item, hit.action.clone(), cx));
        }
        if palette.hits.is_empty() {
            let message = if self.services_busy || self.startup_busy {
                tr::working()
            } else {
                tr::no_results()
            };
            list = list.child(row().h(px(72.)).justify_center().child(hint(message)));
        }
        col().gap(px(12.)).child(self.picker_search()).child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::{file_query, port, score};
    #[test]
    fn file_search_accepts_quoted_absolute_paths_without_touching_the_disk() {
        let path = std::env::temp_dir().join("Tasker 文件 Исходный File.txt");
        let text = format!("  \"{}\"  ", path.display());
        assert_eq!(file_query(&text), Some(path.as_path()));
        assert_eq!(file_query("firefox"), None);
        assert_eq!(file_query("127.0.0.1:8080"), None);
    }

    #[test]
    fn exact_identifiers_beat_substrings_and_ipv6_ports_match() {
        assert!(score("42", &["42"]) < score("42", &["1422"]));
        assert_eq!(score("443", &[port("[::1]:443")]), Some(0));
        assert_eq!(score("прилож", &["Приложение"]), Some(1));
        assert_eq!(score("not here", &["abc"]), None);
    }
}
