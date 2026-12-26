//! `AppKit` objects live on the main thread only, so state from the check thread arrives as blocks on the main queue.

use core::cell::RefCell;
use core::fmt;
use std::sync::{Arc, mpsc};

use dispatch2::DispatchQueue;
use drakeflake_tray_core::{
    Action, MenuEntry, MenuItem as Entry, Request, State, open_link, open_manager,
};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{TrayIcon, TrayIconBuilder};

use crate::icons::Icons;

thread_local! {
    static MENU_BAR: RefCell<Option<MenuBar>> = const { RefCell::new(None) };
}

#[derive(Debug)]
enum MenuBarError {
    Menu(tray_icon::menu::Error),
    Item(tray_icon::Error),
}

struct MenuBar {
    item: TrayIcon,
    actions: Vec<Action>,
    icons: Icons,
}

impl fmt::Display for MenuBarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Menu(error) => error.fmt(f),
            Self::Item(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for MenuBarError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Menu(error) => Some(error),
            Self::Item(error) => Some(error),
        }
    }
}

impl MenuBar {
    fn new() -> Result<Self, MenuBarError> {
        let icons = Icons::load();
        let state = State::default();
        let (menu, actions) = menu(&state).map_err(MenuBarError::Menu)?;

        let builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("DrakeFlake");

        // Without its icon the item shows its name, so it can still be found.
        let builder = match icons.normal.clone() {
            Some(icon) => builder.with_icon_templated(icon),
            None => builder.with_title("DrakeFlake"),
        };

        let item = builder.build().map_err(MenuBarError::Item)?;

        Ok(Self {
            item,
            actions,
            icons,
        })
    }

    fn update(&mut self, state: &State) {
        match menu(state) {
            Ok((menu, actions)) => {
                self.item.set_menu(Some(Box::new(menu)));
                self.actions = actions;
            }
            Err(error) => drakeflake_log::warn!("cannot rebuild the menu: {error}"),
        }

        if let Err(error) = self
            .item
            .set_tooltip(Some(format!("DrakeFlake: {}", state.summary())))
        {
            drakeflake_log::warn!("cannot set the tooltip: {error}");
        }

        let icon = if state.needs_attention() {
            self.icons.update.clone()
        } else {
            self.icons.normal.clone()
        };

        if icon.is_some()
            && let Err(error) = self.item.set_icon_templated(icon)
        {
            drakeflake_log::warn!("cannot change the menu bar icon: {error}");
        }
    }
}

fn menu(state: &State) -> Result<(Menu, Vec<Action>), tray_icon::menu::Error> {
    let menu = Menu::new();
    let mut actions = Vec::new();

    menu.append(&MenuItem::new(escaped(&state.summary()), false, None))?;
    for entry in drakeflake_tray_core::menu(state) {
        match entry {
            MenuEntry::Separator => menu.append(&PredefinedMenuItem::separator())?,
            MenuEntry::Item(item) => menu.append(&drawn(item, &mut actions))?,
            MenuEntry::Submenu {
                label,
                icon: _,
                items,
            } => {
                let submenu = Submenu::new(escaped(&label), true);

                for item in items {
                    submenu.append(&drawn(item, &mut actions))?;
                }

                menu.append(&submenu)?;
            }
        }
    }

    Ok((menu, actions))
}

fn drawn(
    Entry {
        label,
        icon: _,
        action,
    }: Entry,
    actions: &mut Vec<Action>,
) -> MenuItem {
    let label = escaped(&label);

    match action {
        Some(action) => {
            let item = MenuItem::with_id(id(&action), label, true, None);
            actions.push(action);
            item
        }
        None => MenuItem::new(label, false, None),
    }
}

/// Built from the content, so a click on a menu that was just replaced never runs another action.
fn id(action: &Action) -> String {
    format!("{action:?}")
}

/// A single ampersand marks the access key.
fn escaped(label: &str) -> String {
    label.replace('&', "&&")
}

/// Installs the menu bar on the main thread, whose run loop `tray-icon` needs.
pub fn install(requests: mpsc::Sender<Request>) {
    // Menu actions arrive on the main thread, where the item lives.
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        match clicked(event.id().as_ref()) {
            Some(Action::Open(request)) => open_manager(request),
            Some(Action::Link(url)) => open_link(&url),
            Some(Action::Tray(request)) => {
                if requests.send(request).is_err() {
                    drakeflake_log::warn!("the update checks have stopped");
                }
            }
            None => {}
        }
    })));

    DispatchQueue::main().exec_async(|| match MenuBar::new() {
        Ok(menu_bar) => MENU_BAR.with(|slot| *slot.borrow_mut() = Some(menu_bar)),
        Err(error) => {
            drakeflake_log::error!("no menu bar item: {error}");
            #[expect(clippy::exit, reason = "AppKit's run loop never returns by itself")]
            std::process::exit(1);
        }
    });
}

fn clicked(clicked: &str) -> Option<Action> {
    MENU_BAR.with(|slot| {
        slot.borrow()
            .as_ref()?
            .actions
            .iter()
            .find(|action| id(action) == clicked)
            .cloned()
    })
}

pub fn show(state: &State) {
    let state = state.clone();
    DispatchQueue::main().exec_async(move || {
        MENU_BAR.with(|slot| {
            if let Some(menu_bar) = slot.borrow_mut().as_mut() {
                menu_bar.update(&state);
            }
        });
    });
}
