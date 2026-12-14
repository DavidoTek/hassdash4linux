//! Climate controls: current temperature, HVAC mode and target temperature
//! (a single target or a low/high range, whichever the device uses now).

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use hd_core::control::{ClimateCaps, Command};
use hd_core::i18n::tr;
use hd_ha::{EntityState, format};

use super::{Ctl, Device, Panel, set_combo_items};

pub(super) struct Climate {
    d: Rc<Device>,
    current: adw::ActionRow,
    mode: adw::ComboRow,
    modes: Rc<RefCell<Vec<&'static str>>>,
    target: adw::SpinRow,
    low: adw::SpinRow,
    high: adw::SpinRow,
}

fn spin_row(d: &Device, title: &str) -> adw::SpinRow {
    let row = adw::SpinRow::with_range(0.0, 100.0, 0.5);
    row.set_use_markup(false); // the subtitle shows the unit from Home Assistant
    row.set_title(title);
    row.set_visible(false);
    d.controls.add(&row);
    row
}

/// Send the range when either end changes; keep low ≤ high.
fn connect_range(
    d: &Rc<Device>,
    changed: &adw::SpinRow,
    low: &adw::SpinRow,
    high: &adw::SpinRow,
    is_low: bool,
) {
    let (d, low, high) = (d.clone(), low.clone(), high.clone());
    changed.connect_value_notify(move |_| {
        if d.updating.get() {
            return;
        }
        let (l, h) = (low.value(), high.value());
        if l > h {
            d.updating.set(true);
            if is_low {
                high.set_value(l);
            } else {
                low.set_value(h);
            }
            d.updating.set(false);
        }
        d.change_later(
            Ctl::Target,
            Command::TemperatureRange {
                low: low.value(),
                high: high.value(),
            },
        );
    });
}

impl Climate {
    pub(super) fn new(d: &Rc<Device>) -> Self {
        let current = adw::ActionRow::builder()
            .title(tr("Current temperature"))
            .use_markup(false)
            .visible(false)
            .build();
        current.set_subtitle_selectable(true);
        d.controls.add(&current);

        let mode = adw::ComboRow::builder()
            .title(tr("Mode"))
            .model(&gtk::StringList::new(&[]))
            .visible(false)
            .build();
        d.controls.add(&mode);
        let modes = Rc::new(RefCell::new(Vec::<&'static str>::new()));
        let (d2, m) = (d.clone(), modes.clone());
        mode.connect_selected_notify(move |row| {
            let selected = m.borrow().get(row.selected() as usize).copied();
            if let Some(mode) = selected {
                d2.change(Ctl::Mode, Command::HvacMode(mode));
            }
        });

        let target = spin_row(d, tr("Target temperature"));
        let d2 = d.clone();
        target.connect_value_notify(move |r| {
            d2.change_later(Ctl::Target, Command::Temperature(r.value()));
        });
        let low = spin_row(d, tr("Heat to"));
        let high = spin_row(d, tr("Cool to"));
        connect_range(d, &low, &low, &high, true);
        connect_range(d, &high, &low, &high, false);

        Self {
            d: d.clone(),
            current,
            mode,
            modes,
            target,
            low,
            high,
        }
    }
}

impl Panel for Climate {
    fn update(&self, st: &EntityState) {
        let d = &self.d;
        let caps = ClimateCaps::from_attrs(&st.attributes);
        let unit = d.temp_unit();
        let unit = unit.as_deref();

        let mut current = Vec::new();
        if let Some(t) = st.attr_f64("current_temperature") {
            current.push(format::temperature(t, unit));
        }
        if let Some(a) = st.attr_str("hvac_action") {
            current.push(format::hvac_action_label(a));
        }
        self.current.set_visible(!current.is_empty());
        self.current.set_subtitle(&current.join(" · "));

        self.mode.set_visible(!caps.hvac_modes.is_empty());
        if *self.modes.borrow() != caps.hvac_modes {
            let labels: Vec<String> = caps
                .hvac_modes
                .iter()
                .map(|m| format::hvac_mode_label(m))
                .collect();
            set_combo_items(&self.mode, &labels);
            *self.modes.borrow_mut() = caps.hvac_modes.clone();
        }
        if !d.recently_changed(Ctl::Mode) {
            let index = caps.hvac_modes.iter().position(|m| *m == st.state);
            self.mode
                .set_selected(index.map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
        }

        // The attributes that are set tell which target the current mode uses.
        let step = caps.ui_step(unit);
        let digits = if step.fract() == 0.0 { 0 } else { 1 };
        let target = st.attr_f64("temperature").filter(|_| caps.target);
        let range = match (
            st.attr_f64("target_temp_low"),
            st.attr_f64("target_temp_high"),
        ) {
            (Some(l), Some(h)) if caps.range => Some((l, h)),
            _ => None,
        };
        let keep = d.recently_changed(Ctl::Target);
        for (row, value) in [
            (&self.target, target),
            (&self.low, range.map(|r| r.0)),
            (&self.high, range.map(|r| r.1)),
        ] {
            row.set_visible(value.is_some());
            row.set_subtitle(unit.unwrap_or(""));
            let adj = row.adjustment();
            adj.set_lower(caps.min_temp);
            adj.set_upper(caps.max_temp);
            adj.set_step_increment(step);
            adj.set_page_increment(step * 4.0);
            row.set_digits(digits);
            if let Some(v) = value
                && !keep
            {
                row.set_value(v);
            }
        }
    }
}
