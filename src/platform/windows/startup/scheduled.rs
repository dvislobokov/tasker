//! Task Scheduler is a separate list. A switch controls the whole registered
//! task, including its non-startup triggers, and never rewrites its definition.
use super::{Apartment, Location, StartupTarget, os_error, stale, verify};
use crate::data::{Startup, StartupInventory};
use crate::i18n::text as tr;
use std::io;
use windows::{
    Win32::{
        Foundation::{VARIANT_FALSE, VARIANT_TRUE},
        System::{
            Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
            TaskScheduler::{
                IRegisteredTask, ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler,
            },
            Variant::VARIANT,
        },
    },
    core::BSTR,
};

fn service() -> io::Result<ITaskService> {
    unsafe {
        let service: ITaskService =
            CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER).map_err(os_error)?;
        let empty = VARIANT::default();
        service
            .Connect(&empty, &empty, &empty, &empty)
            .map_err(os_error)?;
        Ok(service)
    }
}

fn from_xml(path: &str, xml: &str, enabled: bool) -> io::Result<Option<Startup>> {
    let doc = roxmltree::Document::parse(xml).map_err(io::Error::other)?;
    let root = doc.root_element();
    let mut boot = false;
    let mut logon = false;
    let mut commands = Vec::new();
    for section in root.children().filter(|n| n.is_element()) {
        match section.tag_name().name() {
            "Triggers" => {
                for trigger in section.children().filter(|n| n.is_element()) {
                    match trigger.tag_name().name() {
                        "BootTrigger" => boot = true,
                        "LogonTrigger" => logon = true,
                        _ => {}
                    }
                }
            }
            "Actions" => {
                for action in section.children().filter(|n| n.is_element()) {
                    let fields = action
                        .children()
                        .filter(|node| {
                            node.is_element()
                                && matches!(
                                    node.tag_name().name(),
                                    "Command" | "Arguments" | "ClassId"
                                )
                        })
                        .filter_map(|n| n.text())
                        .collect::<Vec<_>>();
                    if !fields.is_empty() {
                        commands.push(fields.join(" "));
                    }
                }
            }
            _ => {}
        }
    }
    let source = match (boot, logon) {
        (true, true) => tr::startup_boot_logon(),
        (true, false) => tr::startup_boot(),
        (false, true) => tr::startup_logon(),
        _ => return Ok(None),
    };
    Ok(Some(Startup {
        name: path.rsplit('\\').next().unwrap_or(path).to_owned(),
        source: source.into(),
        icon_path: None,
        missing_file: false,
        key: path.to_owned(),
        command: if commands.is_empty() {
            path.to_owned()
        } else {
            commands.join("\n")
        },
        enabled,
        editable: true,
        target: StartupTarget::new(
            Location::Scheduled,
            path,
            &[xml.as_bytes(), &[u8::from(enabled)]],
        ),
    }))
}

fn row(task: &IRegisteredTask) -> io::Result<Option<Startup>> {
    unsafe {
        let xml = task.Xml().map_err(os_error)?.to_string();
        if !xml.contains("LogonTrigger") && !xml.contains("BootTrigger") {
            return Ok(None);
        }
        let path = task.Path().map_err(os_error)?.to_string();
        let enabled = task.Enabled().map_err(os_error)?.as_bool();
        from_xml(&path, &xml, enabled)
    }
}

fn walk(folder: &ITaskFolder, list: &mut StartupInventory) -> windows::core::Result<()> {
    unsafe {
        let tasks = folder.GetTasks(TASK_ENUM_HIDDEN.0)?;
        for index in 1..=tasks.Count()? {
            let item = tasks
                .get_Item(&VARIANT::from(index))
                .map_err(os_error)
                .and_then(|task| row(&task));
            match item {
                Ok(Some(item)) => list.entries.push(item),
                Ok(None) => {}
                Err(_) => list.warn(tr::startup_scheduler()),
            }
        }
        let children = folder.GetFolders(0)?;
        for index in 1..=children.Count()? {
            if children
                .get_Item(&VARIANT::from(index))
                .and_then(|child| walk(&child, list))
                .is_err()
            {
                list.warn(tr::startup_scheduler());
            }
        }
    }
    Ok(())
}

pub(super) fn collect(list: &mut StartupInventory) -> io::Result<()> {
    let _apartment = Apartment::enter()?;
    let scheduler = service()?;
    let root = unsafe { scheduler.GetFolder(&BSTR::from("\\")) }.map_err(os_error)?;
    walk(&root, list).map_err(os_error)
}

pub(super) fn set(item: &Startup, on: bool) -> io::Result<()> {
    let _apartment = Apartment::enter()?;
    let scheduler = service()?;
    let (parent, name) = item.key.rsplit_once('\\').ok_or_else(stale)?;
    let path = if parent.is_empty() { "\\" } else { parent };
    unsafe {
        let folder = scheduler.GetFolder(&BSTR::from(path)).map_err(os_error)?;
        let task = folder.GetTask(&BSTR::from(name)).map_err(os_error)?;
        let current = row(&task)?.ok_or_else(stale)?;
        if current.target != item.target || current.enabled == on {
            return Err(stale());
        }
        task.SetEnabled(if on { VARIANT_TRUE } else { VARIANT_FALSE })
            .map_err(os_error)?;
        verify(task.Enabled().map_err(os_error)?.as_bool() == on)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_boot_and_logon_triggers_qualify_even_in_mixed_tasks() {
        let xml = r#"<Task xmlns="urn:task">
            <Triggers><CalendarTrigger/><LogonTrigger/><BootTrigger/></Triggers>
            <Actions><Exec><Command>Lightshot.exe</Command><Arguments>/silent</Arguments></Exec></Actions>
        </Task>"#;
        let item = from_xml(r"\Vendor\Lightshot", xml, false).unwrap().unwrap();
        assert_eq!(item.name, "Lightshot");
        assert_eq!(item.command, "Lightshot.exe /silent");
        assert!(item.editable && !item.enabled && item.may_require_admin());
        assert_eq!(item.source, tr::startup_boot_logon());
        let calendar = xml.replace("<LogonTrigger/><BootTrigger/>", "");
        assert!(from_xml(r"\Test", &calendar, true).unwrap().is_none());
        let changed = xml.replace("Lightshot.exe", "other.exe");
        assert_ne!(
            from_xml(&item.key, &changed, false)
                .unwrap()
                .unwrap()
                .target,
            item.target
        );
    }
}
