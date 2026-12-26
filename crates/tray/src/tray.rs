use std::sync::mpsc;

use drakeflake_open::OpenRequest;
use drakeflake_tray_core::{
    Action, MenuEntry, MenuItem as Entry, Request, State, menu, open_link, open_manager,
};
use ksni::menu::{StandardItem, Submenu};
use ksni::{MenuItem, Status, ToolTip};

const ICONS: [(&str, &str); 2] = [
    (
        "drakeflake-tray.svg",
        include_str!("../../../data/icons/drakeflake-tray.svg"),
    ),
    (
        "drakeflake-tray-update.svg",
        include_str!("../../../data/icons/drakeflake-tray-update.svg"),
    ),
];

pub struct Tray {
    pub state: State,
    pub requests: mpsc::Sender<Request>,
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "drakeflake".to_owned()
    }

    /// The user's theme lacks our icons unless the package is installed system-wide.
    fn icon_theme_path(&self) -> String {
        icon_dir()
    }

    fn activate(&mut self, _x: i32, _y: i32, xdg_token: Option<String>) {
        open_window(OpenRequest::default(), xdg_token);
    }

    fn title(&self) -> String {
        "DrakeFlake".to_owned()
    }

    fn status(&self) -> Status {
        if self.state.needs_attention() {
            Status::NeedsAttention
        } else {
            Status::Passive
        }
    }

    fn icon_name(&self) -> String {
        if self.state.needs_attention() {
            "drakeflake-tray-update".to_owned()
        } else {
            "drakeflake-tray".to_owned()
        }
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "DrakeFlake".to_owned(),
            description: core::iter::once(self.state.summary())
                .chain(self.state.notes())
                .collect::<Vec<_>>()
                .join("\n"),
            icon_name: self.icon_name(),
            ..ToolTip::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        menu(&self.state)
            .into_iter()
            .map(|entry| match entry {
                MenuEntry::Separator => MenuItem::Separator,
                MenuEntry::Item(item) => drawn(item),
                MenuEntry::Submenu { label, icon, items } => Submenu {
                    label: escaped(&label),
                    icon_name: icon.to_owned(),
                    submenu: items.into_iter().map(drawn).collect(),
                    ..Submenu::default()
                }
                .into(),
            })
            .collect()
    }
}

impl Tray {
    fn act(&self, action: Action, token: Option<String>) {
        match action {
            Action::Open(request) => open_window(request, token),
            Action::Link(url) => open_link(&url),
            Action::Tray(request) => {
                if self.requests.send(request).is_err() {
                    drakeflake_log::warn!("the update checks have stopped");
                }
            }
        }
    }
}

fn open_window(request: OpenRequest, token: Option<String>) {
    open_manager(OpenRequest { token, ..request });
}

fn drawn(
    Entry {
        label,
        icon,
        action,
    }: Entry,
) -> MenuItem<Tray> {
    StandardItem {
        label: escaped(&label),
        icon_name: icon.to_owned(),
        enabled: action.is_some(),
        activate: Box::new(move |tray: &mut Tray, token| {
            if let Some(action) = &action {
                tray.act(action.clone(), token);
            }
        }),
        ..StandardItem::default()
    }
    .into()
}

/// A single underscore marks the access key.
fn escaped(label: &str) -> String {
    label.replace('_', "__")
}

/// A cargo build has no `share/icons`, so the built-in icons are written to the cache then.
fn icon_dir() -> String {
    drakeflake_tray_core::icon_dir("share/icons")
        .filter(|dir| dir.join("hicolor").is_dir())
        .or_else(cached_icons)
        .map(|dir| dir.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn cached_icons() -> Option<std::path::PathBuf> {
    let base = drakeflake_fs::cache_dir()
        .inspect_err(|error| drakeflake_log::warn!("no place for the tray icons: {error}"))
        .ok()?
        .join("tray-icons");

    let dir = base.join("hicolor/scalable/status");

    let written = std::fs::create_dir_all(&dir).and_then(|()| {
        ICONS
            .iter()
            .try_for_each(|(name, svg)| std::fs::write(dir.join(name), svg))
    });

    match written {
        Ok(()) => {
            drakeflake_log::debug!("tray icons from {}", base.display());
            Some(base)
        }
        Err(error) => {
            drakeflake_log::warn!("cannot write the tray icons to {}: {error}", dir.display());
            None
        }
    }
}
