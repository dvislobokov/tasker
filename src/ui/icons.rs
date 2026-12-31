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
            .filter(|p| !tasker::monitor::docker_component(&p.binary))
            .filter_map(|p| p.exe.as_ref())
            .chain(self.startups.iter().filter_map(|s| s.icon_path.as_ref()))
            .collect::<HashSet<_>>();
        self.program_icons.retain(|path, _| active.contains(path));
        let mut pending = Vec::new();
        for path in active {
            if let Entry::Vacant(slot) = self.program_icons.entry(path.clone()) {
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

    pub(super) fn startup_icon(&self, item: &Startup, side: f32) -> Div {
        #[cfg(windows)]
        if let Some(icon) = item
            .icon_path
            .as_ref()
            .and_then(|path| self.program_icons.get(path))
            .and_then(|icon| icon.as_ref())
        {
            return raster_icon(icon.image.clone(), side, icon.needs_light_background);
        }
        // A Store package can share a name with an unrelated desktop app.
        #[cfg(windows)]
        if item.packaged() || item.missing_file {
            return generic_icon(&item.name, side);
        }
        tasker::monitor::startup_logo(&item.name, &item.command)
            .map_or_else(|| generic_icon(&item.name, side), |key| logo(key, side))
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
