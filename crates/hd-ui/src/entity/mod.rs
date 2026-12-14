//! Control windows for devices (lights, switches, fans, climate), with live
//! state updates.
//!
//! This module holds the window and the plumbing shared by all device types;
//! `light`, `fan` and `climate` build their controls. Every change is a
//! [`Command`] that `hd_core::control::service_call` checks against the
//! entity's latest attributes before anything is sent.

mod climate;
mod fan;
mod light;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::glib;
use serde_json::{Map, Value};

use hd_core::control::{self, Command};
use hd_core::entry::domain_of;
use hd_core::i18n::tr;
use hd_ha::{EntityCache, EntityState, format};

use crate::rt::{on_tokio, runtime};
use crate::ui::Ui;

/// Ignore state updates for a control this long after the user changed it.
const USER_GRACE: Duration = Duration::from_millis(1500);
/// Minimum interval between service calls while a slider moves.
const THROTTLE: Duration = Duration::from_millis(150);
/// Temperatures are sent once the value has been still this long, so a
/// thermostat gets one call instead of one per click.
const DEBOUNCE: Duration = Duration::from_millis(700);

/// A control the user can change: used for rate limiting and to ignore state
/// updates that arrive while it is being changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Ctl {
    Power,
    Brightness,
    ColorTemp,
    Color,
    Speed,
    Preset,
    Oscillate,
    Mode,
    Target,
}

/// The controls of one device type.
trait Panel {
    /// Show the entity's state. Signal handlers are suppressed meanwhile.
    fn update(&self, st: &EntityState);
}

/// Window state shared by all device types.
struct Device {
    entity_id: String,
    window: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    banner: adw::Banner,
    spinner_page: adw::StatusPage,
    stack: gtk::Stack,
    /// The group the panel adds its rows to.
    controls: adw::PreferencesGroup,
    changed_row: adw::ActionRow,
    /// Set while widgets are updated from Home Assistant (suppresses handlers).
    updating: Cell<bool>,
    last_user: RefCell<HashMap<Ctl, Instant>>,
    pending: RefCell<HashMap<Ctl, Command>>,
    timers: RefCell<HashMap<Ctl, glib::SourceId>>,
    /// The entity's latest attributes; commands are checked against them.
    attributes: RefCell<Map<String, Value>>,
    /// The instance's temperature unit (climate devices only).
    temp_unit: RefCell<Option<String>>,
}

pub fn open(ui: &Rc<Ui>, entity_id: &str) {
    if let Some(w) = ui.entity_windows.borrow().get(entity_id) {
        w.present();
        return;
    }
    let domain = domain_of(entity_id);
    if !control::CONTROL_DOMAINS.contains(&domain) {
        tracing::warn!("no controls for {entity_id:?}");
        return;
    }
    let window = adw::ApplicationWindow::builder()
        .application(&ui.app)
        .title(entity_id)
        .default_width(440)
        .default_height(if domain == "light" || domain == "switch" {
            470
        } else {
            520
        })
        .width_request(340)
        .resizable(true)
        .build();

    let header = adw::HeaderBar::new();
    let banner = adw::Banner::new(tr("This device is unavailable."));
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.add_top_bar(&banner);

    let page = adw::PreferencesPage::new();
    let controls = adw::PreferencesGroup::new();
    page.add(&controls);
    let info = adw::PreferencesGroup::new();
    let changed_row = adw::ActionRow::builder()
        .title(tr("Last changed"))
        .use_markup(false)
        .build();
    info.add(&changed_row);
    page.add(&info);

    let spinner = gtk::Spinner::builder()
        .spinning(true)
        .width_request(32)
        .height_request(32)
        .halign(gtk::Align::Center)
        .build();
    let spinner_page = adw::StatusPage::builder()
        .title(tr("Connecting…"))
        .child(&spinner)
        .build();
    let stack = gtk::Stack::new();
    stack.add_named(&spinner_page, Some("loading"));
    stack.add_named(&page, Some("controls"));
    toolbar.set_content(Some(&stack));
    let toasts = adw::ToastOverlay::new();
    toasts.set_child(Some(&toolbar));
    window.set_content(Some(&toasts));

    let d = Rc::new(Device {
        entity_id: entity_id.to_owned(),
        window: window.clone(),
        toasts,
        banner,
        spinner_page,
        stack,
        controls,
        changed_row,
        updating: Cell::new(false),
        last_user: RefCell::default(),
        pending: RefCell::default(),
        timers: RefCell::default(),
        attributes: RefCell::default(),
        temp_unit: RefCell::default(),
    });
    let panel: Box<dyn Panel> = match domain {
        "light" => Box::new(light::Light::new(&d)),
        "fan" => Box::new(fan::Fan::new(&d)),
        "climate" => Box::new(climate::Climate::new(&d)),
        _ => Box::new(Switch::new(&d)),
    };

    // Closing the channel stops the subscription task and the update loop.
    let (tx, rx) = async_channel::bounded::<Value>(64);
    let id = entity_id.to_owned();
    let rx_close = rx.clone();
    let d_close = d.clone();
    window.connect_close_request(move |_| {
        // Send what is still waiting for its throttle or debounce timer: the
        // process may exit with the last window, and the timers with it.
        d_close.flush();
        rx_close.close();
        crate::ui::get().entity_windows.borrow_mut().remove(&id);
        glib::Propagation::Proceed
    });
    ui.entity_windows
        .borrow_mut()
        .insert(entity_id.to_owned(), window.clone());
    window.present();

    subscribe(ui, d, panel, tx, rx);
}

impl Device {
    fn mark(&self, ctl: Ctl) {
        self.last_user.borrow_mut().insert(ctl, Instant::now());
    }

    /// Whether the user changed `ctl` a moment ago (then a state update may
    /// still carry the old value and must not move the control back).
    fn recently_changed(&self, ctl: Ctl) -> bool {
        self.last_user
            .borrow()
            .get(&ctl)
            .is_some_and(|t| t.elapsed() < USER_GRACE)
    }

    /// A user change: sent at once, then at most every [`THROTTLE`] while
    /// changes keep coming (slider drags).
    fn change(self: &Rc<Self>, ctl: Ctl, command: Command) {
        if self.updating.get() {
            return;
        }
        self.mark(ctl);
        if self.timers.borrow().contains_key(&ctl) {
            self.pending.borrow_mut().insert(ctl, command);
            return;
        }
        self.call(command);
        let d = self.clone();
        let id = glib::timeout_add_local(THROTTLE, move || {
            let next = d.pending.borrow_mut().remove(&ctl);
            match next {
                Some(command) => {
                    d.mark(ctl);
                    d.call(command);
                    glib::ControlFlow::Continue
                }
                None => {
                    d.timers.borrow_mut().remove(&ctl);
                    glib::ControlFlow::Break
                }
            }
        });
        self.timers.borrow_mut().insert(ctl, id);
    }

    /// A user change that is sent once the value has been still for [`DEBOUNCE`].
    fn change_later(self: &Rc<Self>, ctl: Ctl, command: Command) {
        if self.updating.get() {
            return;
        }
        self.mark(ctl);
        self.pending.borrow_mut().insert(ctl, command);
        let previous = self.timers.borrow_mut().remove(&ctl);
        if let Some(id) = previous {
            id.remove();
        }
        let d = self.clone();
        let id = glib::timeout_add_local_once(DEBOUNCE, move || {
            d.timers.borrow_mut().remove(&ctl);
            let next = d.pending.borrow_mut().remove(&ctl);
            if let Some(command) = next {
                d.mark(ctl);
                d.call(command);
            }
        });
        self.timers.borrow_mut().insert(ctl, id);
    }

    /// Send all changes that are waiting for a timer now.
    fn flush(self: &Rc<Self>) {
        for (_, id) in self.timers.borrow_mut().drain() {
            id.remove();
        }
        let pending: Vec<Command> = self.pending.borrow_mut().drain().map(|(_, c)| c).collect();
        for command in pending {
            self.call(command);
        }
    }

    fn call(self: &Rc<Self>, command: Command) {
        let call = control::service_call(&self.entity_id, &command, &self.attributes.borrow());
        let Some(call) = call else {
            tracing::warn!("refusing {command:?} for {}", self.entity_id);
            return;
        };
        let ui = crate::ui::get();
        let d = self.clone();
        // Keep the process alive until the call is done, even if this was the
        // last window and it has just been closed.
        let hold = ui.app.hold();
        glib::spawn_future_local(async move {
            let _hold = hold;
            let res = async {
                let session = ui.session().await?;
                on_tokio(async move {
                    session
                        .call_service(call.domain, call.service, &call.entity_id, call.data)
                        .await
                })
                .await
            }
            .await;
            if let Err(e) = res {
                d.toast(&e.to_string());
            }
        });
    }

    fn toast(&self, text: &str) {
        self.toasts
            .add_toast(adw::Toast::builder().title(text).use_markup(false).build());
    }

    fn temp_unit(&self) -> Option<String> {
        self.temp_unit.borrow().clone()
    }

    /// Show a new state of the entity.
    fn show(&self, st: &EntityState, panel: &dyn Panel) {
        self.updating.set(true);
        self.window.set_title(Some(&st.friendly_name()));
        self.stack.set_visible_child_name("controls");
        let unavailable = st.is_unavailable();
        self.banner.set_title(tr("This device is unavailable."));
        self.banner.set_revealed(unavailable);
        self.controls.set_sensitive(!unavailable);
        *self.attributes.borrow_mut() = st.attributes.clone();
        panel.update(st);
        match st
            .last_changed
            .and_then(|t| glib::DateTime::from_unix_local(t as i64).ok())
        {
            Some(dt) => self.changed_row.set_subtitle(
                &dt.format("%x %X")
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
            ),
            None => self.changed_row.set_subtitle("—"),
        }
        self.updating.set(false);
    }
}

/// The "Power" switch of lights, switches and fans.
fn power_row(d: &Rc<Device>) -> adw::SwitchRow {
    // The subtitle shows the state from Home Assistant: plain text only.
    let row = adw::SwitchRow::builder()
        .title(tr("Power"))
        .use_markup(false)
        .build();
    let d2 = d.clone();
    row.connect_active_notify(move |r| d2.change(Ctl::Power, Command::Power(r.is_active())));
    d.controls.add(&row);
    row
}

fn update_power(d: &Device, row: &adw::SwitchRow, st: &EntityState) {
    if !d.recently_changed(Ctl::Power) {
        row.set_active(st.is_on());
    }
    row.set_subtitle(&format::entity_state(st, None));
}

/// A hidden row with a horizontal slider, added to the controls.
fn slider_row(
    d: &Device,
    title: &str,
    (min, max, step): (f64, f64, f64),
    format_value: impl Fn(f64) -> String + 'static,
) -> (adw::ActionRow, gtk::Scale) {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, step);
    scale.set_hexpand(true);
    scale.set_width_request(180);
    scale.set_draw_value(true);
    scale.set_value_pos(gtk::PositionType::Left);
    scale.set_round_digits(0);
    scale.set_format_value_func(move |_, v| format_value(v));
    scale.update_property(&[gtk::accessible::Property::Label(title)]);
    let row = adw::ActionRow::builder()
        .title(title)
        .visible(false)
        .build();
    row.add_suffix(&scale);
    d.controls.add(&row);
    (row, scale)
}

/// Replace the strings of a combo row's `StringList` model.
fn set_combo_items(row: &adw::ComboRow, items: &[String]) {
    let list = row
        .model()
        .and_downcast::<gtk::StringList>()
        .unwrap_or_else(|| {
            let l = gtk::StringList::new(&[]);
            row.set_model(Some(&l));
            l
        });
    let items: Vec<&str> = items.iter().map(String::as_str).collect();
    list.splice(0, list.n_items(), &items);
}

/// A switch or outlet: just the power switch.
struct Switch {
    d: Rc<Device>,
    power: adw::SwitchRow,
}

impl Switch {
    fn new(d: &Rc<Device>) -> Self {
        Self {
            d: d.clone(),
            power: power_row(d),
        }
    }
}

impl Panel for Switch {
    fn update(&self, st: &EntityState) {
        update_power(&self.d, &self.power, st);
    }
}

/// Subscribe to the entity and keep the widgets up to date while the window lives.
fn subscribe(
    ui: &Rc<Ui>,
    d: Rc<Device>,
    panel: Box<dyn Panel>,
    tx: async_channel::Sender<Value>,
    rx: async_channel::Receiver<Value>,
) {
    let ui = ui.clone();
    glib::spawn_future_local(async move {
        let session = match ui.session().await {
            Ok(s) => s,
            Err(e) => {
                d.spinner_page.set_title(tr("Could not connect"));
                d.spinner_page
                    .set_description(Some(&glib::markup_escape_text(&e.to_string())));
                d.spinner_page.set_child(None::<&gtk::Widget>);
                return;
            }
        };
        if domain_of(&d.entity_id) == "climate" {
            let s = session.clone();
            *d.temp_unit.borrow_mut() = on_tokio(async move { s.temperature_unit().await }).await;
        }
        let id = d.entity_id.clone();
        runtime().spawn(async move {
            let mut sub = match session.subscribe_entities(&[id]).await {
                Ok(s) => s,
                Err(e) => {
                    tracing::warn!("subscribe failed: {e}");
                    return;
                }
            };
            // Ends when the window closes (the channel is closed) or the session
            // ends; dropping the subscription unsubscribes. Waiting on
            // `tx.closed()` too matters for idle entities, which may not send
            // another event for a long time.
            loop {
                tokio::select! {
                    ev = sub.next() => {
                        let Some(ev) = ev else { break };
                        if tx.send(ev).await.is_err() {
                            break;
                        }
                    }
                    _ = tx.closed() => break,
                }
            }
        });
        drop(ui);
        let mut cache = EntityCache::new();
        while let Ok(ev) = rx.recv().await {
            cache.apply(&ev);
            if let Some(st) = cache.get(&d.entity_id) {
                d.show(st, panel.as_ref());
            }
        }
        if d.window.is_visible() {
            d.banner
                .set_title(tr("The connection to Home Assistant was closed."));
            d.banner.set_revealed(true);
        }
    });
}
