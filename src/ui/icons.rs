use super::*;

#[cfg(windows)]
pub(super) struct CachedIcon {
    image: std::sync::Arc<Image>,
    needs_light_background: bool,
}

#[cfg(windows)]
pub(super) type ProgramIcons = std::collections::HashMap<std::path::PathBuf, Option<CachedIcon>>;

impl Tasker {
    #[cfg(windows)]
    pub(super) fn load_icons(&mut self, cx: &mut Context<Self>) {
        use std::collections::{HashSet, hash_map::Entry};
        let active = self
            .sample
            .processes
            .iter()
            .filter_map(|p| p.exe.as_ref())
            .collect::<HashSet<_>>();
        self.program_icons.retain(|path, _| active.contains(path));
        let mut pending = Vec::new();
        for p in &self.sample.processes {
            // Docker's separate helper binaries should use the same family logo.
            if tasker::monitor::docker_component(&p.binary) {
                continue;
            }
            if let Some(path) = &p.exe
                && let Entry::Vacant(slot) = self.program_icons.entry(path.clone())
            {
                slot.insert(None);
                pending.push(path.clone());
            }
        }
        if pending.is_empty() {
            return;
        }
        let task = cx.background_executor().spawn(async move {
            pending
                .into_iter()
                .filter_map(|path| Some((path.clone(), tasker::platform::program_icon(&path)?)))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let icons = task.await;
            let _ = this.update(cx, |this, cx| {
                for (path, icon) in icons {
                    if let Some(slot) = this.program_icons.get_mut(&path) {
                        *slot = Some(CachedIcon {
                            image: std::sync::Arc::new(Image::from_bytes(
                                ImageFormat::Png,
                                icon.png,
                            )),
                            needs_light_background: icon.needs_light_background,
                        });
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn process_icon(&self, p: &Process, side: f32) -> Div {
        #[cfg(windows)]
        if let Some(icon) = p
            .exe
            .as_ref()
            .and_then(|path| self.program_icons.get(path))
            .and_then(|v| v.as_ref())
        {
            return raster_icon(icon.image.clone(), side, icon.needs_light_background);
        }
        // Linux may truncate a process name even when the complete executable
        // path is available. Prefer its precise basename to a generic glyph.
        if let Some(key) = p
            .exe
            .as_deref()
            .and_then(|path| path.to_str())
            .and_then(tasker::monitor::app_logo)
            .or_else(|| tasker::monitor::app_logo(&p.binary))
        {
            return logo(key, side);
        }
        generic_icon(&p.binary, side)
    }

    pub(super) fn process_label(&self, p: &Process) -> Div {
        row()
            .flex_1()
            .gap(px(12.))
            .overflow_hidden()
            .child(self.process_icon(p, 20.))
            .child(clipped(p.name.clone(), 14., INK).flex_1())
            .when(p.paused, |d| d.child(icon("pause", 13., WARN)))
    }
}
