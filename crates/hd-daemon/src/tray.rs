//! The StatusNotifierItem (tray icon) and its menu.

use tokio::sync::mpsc;

use crate::app::Control;
use crate::icons::{self, TrayIcon};
use crate::quick::QuickItem;
use hd_core::entry::Entry;
use hd_core::i18n::tr;

/// One line of the user part of the menu.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuLine {
    /// Clickable entry; the index refers to `config.entries`, and `entry` is
    /// the entry shown, so a click on an outdated menu can be detected.
    Item {
        index: usize,
        entry: Entry,
        label: String,
        enabled: bool,
    },
    /// A device entry with quick controls: a submenu that starts with
    /// "Open controls…" (same as clicking an `Item`), followed by `items`.
    Controls {
        index: usize,
        entry: Entry,
        label: String,
        items: Vec<QuickItem>,
    },
    /// Read-only text (sensors, hints).
    Text(String),
    Separator,
}

pub struct Tray {
    pub tx: mpsc::UnboundedSender<Control>,
    pub icon: TrayIcon,
    /// Optional status line shown at the top (e.g. "Reconnecting…").
    pub status: Option<String>,
    pub lines: Vec<MenuLine>,
}

/// DBusMenu treats `_` as a mnemonic marker; double it to show it literally.
fn escape(s: &str) -> String {
    s.replace('_', "__")
}

impl ksni::Tray for Tray {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        hd_core::APP_NAME.into()
    }

    fn title(&self) -> String {
        hd_core::APP_NAME.into()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::ApplicationStatus
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        icons::tray(self.icon)
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: hd_core::APP_NAME.into(),
            // The description may be interpreted as markup by some hosts.
            description: crate::push::escape_markup(
                self.status
                    .as_deref()
                    .unwrap_or(tr("Connected to Home Assistant")),
            ),
            icon_name: String::new(),
            icon_pixmap: Vec::new(),
        }
    }

    fn watcher_online(&self) {
        let _ = self.tx.send(Control::WatcherOnline);
    }

    fn watcher_offline(&self, reason: ksni::OfflineReason) -> bool {
        tracing::warn!("StatusNotifierWatcher offline: {reason:?}");
        // `No` means the watcher's bus name went away, so it was there before.
        // On GNOME this happens on every screen lock, because the shell
        // disables user extensions (AppIndicator included) while locked.
        let vanished = matches!(reason, ksni::OfflineReason::No);
        let _ = self.tx.send(Control::WatcherOffline { vanished });
        true // keep running; the watcher may come back
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::{MenuItem, StandardItem, SubMenu};
        let mut items: Vec<MenuItem<Self>> = Vec::new();
        if let Some(status) = &self.status {
            items.push(
                StandardItem {
                    label: escape(status),
                    enabled: false,
                    ..Default::default()
                }
                .into(),
            );
            items.push(MenuItem::Separator);
        }
        for line in &self.lines {
            match line {
                MenuLine::Item {
                    index,
                    entry,
                    label,
                    enabled,
                } => {
                    let index = *index;
                    let entry = entry.clone();
                    items.push(
                        StandardItem {
                            label: escape(label),
                            enabled: *enabled,
                            activate: Box::new(move |t: &mut Self| {
                                let _ = t.tx.send(Control::Activate {
                                    index,
                                    entry: entry.clone(),
                                });
                            }),
                            ..Default::default()
                        }
                        .into(),
                    );
                }
                MenuLine::Controls {
                    index,
                    entry,
                    label,
                    items: quick,
                } => {
                    let (index, open_entry) = (*index, entry.clone());
                    let mut submenu: Vec<MenuItem<Self>> = vec![
                        StandardItem {
                            label: tr("Open controls…").into(),
                            icon_name: "window-new-symbolic".into(),
                            activate: Box::new(move |t: &mut Self| {
                                let _ = t.tx.send(Control::Activate {
                                    index,
                                    entry: open_entry.clone(),
                                });
                            }),
                            ..Default::default()
                        }
                        .into(),
                        MenuItem::Separator,
                    ];
                    submenu.extend(quick_menu(index, entry, quick));
                    items.push(
                        SubMenu {
                            label: escape(label),
                            submenu,
                            ..Default::default()
                        }
                        .into(),
                    );
                }
                MenuLine::Text(text) => items.push(text_item(text)),
                MenuLine::Separator => items.push(MenuItem::Separator),
            }
        }
        if !self.lines.is_empty() {
            items.push(MenuItem::Separator);
        }
        items.push(
            StandardItem {
                label: tr("Settings").into(),
                icon_name: "emblem-system-symbolic".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.tx.send(Control::ShowSettings);
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: tr("Close hassdash4linux").into(),
                icon_name: "application-exit-symbolic".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.tx.send(Control::Quit);
                }),
                ..Default::default()
            }
            .into(),
        );
        items
    }
}

fn text_item(text: &str) -> ksni::MenuItem<Tray> {
    ksni::menu::StandardItem {
        label: escape(text),
        enabled: false,
        ..Default::default()
    }
    .into()
}

/// Menu items for a device's quick controls. A click sends the command with
/// the entry it belongs to; the main loop validates both before acting.
fn quick_menu(index: usize, entry: &Entry, quick: &[QuickItem]) -> Vec<ksni::MenuItem<Tray>> {
    use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem, SubMenu};
    let send = move |entry: Entry, command: hd_core::control::Command| {
        move |t: &mut Tray| {
            let _ = t.tx.send(Control::Quick {
                index,
                entry: entry.clone(),
                command: Clone::clone(&command),
            });
        }
    };
    quick
        .iter()
        .map(|item| match item {
            QuickItem::Check {
                label,
                checked,
                command,
            } => CheckmarkItem {
                label: escape(label),
                checked: *checked,
                activate: Box::new(send(entry.clone(), command.clone())),
                ..Default::default()
            }
            .into(),
            QuickItem::Button { label, command } => StandardItem {
                label: escape(label),
                activate: Box::new(send(entry.clone(), command.clone())),
                ..Default::default()
            }
            .into(),
            QuickItem::Radio { options, selected } => {
                let commands: Vec<_> = options.iter().map(|(_, c)| c.clone()).collect();
                let entry = entry.clone();
                RadioGroup {
                    // An index past the end selects nothing.
                    selected: selected.unwrap_or(usize::MAX),
                    select: Box::new(move |t: &mut Tray, i| {
                        if let Some(command) = commands.get(i) {
                            send(entry.clone(), command.clone())(t);
                        }
                    }),
                    options: options
                        .iter()
                        .map(|(label, _)| RadioItem {
                            label: escape(label),
                            ..Default::default()
                        })
                        .collect(),
                }
                .into()
            }
            QuickItem::Text(text) => text_item(text),
            QuickItem::Submenu { label, items } => SubMenu {
                label: escape(label),
                submenu: quick_menu(index, entry, items),
                ..Default::default()
            }
            .into(),
            QuickItem::Separator => MenuItem::Separator,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hd_core::control::Command;
    use hd_core::entry::EntryKind;
    use ksni::{MenuItem, Tray as _};

    #[test]
    fn escapes_underscores() {
        assert_eq!(super::escape("a_b__c"), "a__b____c");
    }

    /// A device submenu starts with "Open controls…", and choosing an option
    /// sends the option's command together with the entry it belongs to.
    #[test]
    fn device_submenu_sends_commands() {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let entry = Entry::new(EntryKind::Entity, "fan.f");
        let mut tray = Tray {
            tx,
            icon: TrayIcon::Connected,
            status: None,
            lines: vec![MenuLine::Controls {
                index: 3,
                entry: entry.clone(),
                label: "Fan_1".into(),
                items: vec![QuickItem::Radio {
                    options: vec![
                        ("50 %".into(), Command::FanSpeed(50)),
                        ("100 %".into(), Command::FanSpeed(100)),
                    ],
                    selected: None,
                }],
            }],
        };
        let menu = tray.menu();
        let Some(MenuItem::SubMenu(sub)) = menu.first() else {
            panic!("expected a submenu, got {menu:?}");
        };
        assert_eq!(sub.label, "Fan__1");
        let MenuItem::Standard(open) = &sub.submenu[0] else {
            panic!("expected Open controls");
        };
        assert_eq!(open.label, tr("Open controls…"));
        let MenuItem::RadioGroup(radio) = &sub.submenu[2] else {
            panic!("expected the speed options");
        };
        assert_eq!(radio.selected, usize::MAX);
        (radio.select)(&mut tray, 1);
        match rx.try_recv() {
            Ok(Control::Quick {
                index: 3,
                entry: e,
                command: Command::FanSpeed(100),
            }) if e == entry => {}
            other => panic!("unexpected {other:?}"),
        }
    }
}
