//! Fan controls: power, speed, preset and oscillation.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value;

use hd_core::control::{Command, FanCaps};
use hd_core::i18n::tr;
use hd_ha::{EntityState, format};

use super::{Ctl, Device, Panel, power_row, set_combo_items, slider_row, update_power};

pub(super) struct Fan {
    d: Rc<Device>,
    power: adw::SwitchRow,
    speed_row: adw::ActionRow,
    /// The slider counts speed steps (1…n); its label shows percent.
    speed: gtk::Scale,
    step: Rc<Cell<f64>>,
    preset: adw::ComboRow,
    presets: Rc<RefCell<Vec<String>>>,
    oscillate: adw::SwitchRow,
}

/// Number of speed steps for a step size in percent.
fn steps(step: f64) -> f64 {
    (100.0 / step).round().max(1.0)
}

fn percent(i: f64, step: f64) -> u8 {
    (i * step).round().clamp(0.0, 100.0) as u8
}

impl Fan {
    pub(super) fn new(d: &Rc<Device>) -> Self {
        let power = power_row(d);

        let step = Rc::new(Cell::new(1.0));
        let s = step.clone();
        let (speed_row, speed) = slider_row(d, tr("Speed"), (1.0, 100.0, 1.0), move |v| {
            format!("{} %", percent(v, s.get()))
        });
        let (d2, s) = (d.clone(), step.clone());
        speed.connect_value_changed(move |sc| {
            let pct = percent(sc.value().round(), s.get()).max(1);
            d2.change(Ctl::Speed, Command::FanSpeed(pct));
        });

        let preset = adw::ComboRow::builder()
            .title(tr("Preset"))
            .model(&gtk::StringList::new(&[]))
            .visible(false)
            .build();
        d.controls.add(&preset);
        let presets = Rc::new(RefCell::new(Vec::<String>::new()));
        let (d2, p) = (d.clone(), presets.clone());
        preset.connect_selected_notify(move |row| {
            let name = p.borrow().get(row.selected() as usize).cloned();
            if let Some(name) = name {
                d2.change(Ctl::Preset, Command::FanPreset(name));
            }
        });

        let oscillate = adw::SwitchRow::builder()
            .title(tr("Oscillate"))
            .visible(false)
            .build();
        d.controls.add(&oscillate);
        let d2 = d.clone();
        oscillate.connect_active_notify(move |r| {
            d2.change(Ctl::Oscillate, Command::Oscillate(r.is_active()));
        });

        Self {
            d: d.clone(),
            power,
            speed_row,
            speed,
            step,
            preset,
            presets,
            oscillate,
        }
    }
}

impl Panel for Fan {
    fn update(&self, st: &EntityState) {
        let d = &self.d;
        update_power(d, &self.power, st);
        let caps = FanCaps::from_attrs(&st.attributes);
        let on = st.is_on();

        self.speed_row.set_visible(caps.speed);
        self.speed.set_sensitive(on);
        if caps.speed {
            if (self.step.get() - caps.speed_step).abs() > 1e-6 {
                self.step.set(caps.speed_step);
                let n = steps(caps.speed_step);
                self.speed.set_range(1.0, n);
                self.speed.clear_marks();
                if n <= 10.0 {
                    for i in 1..=n as u32 {
                        self.speed
                            .add_mark(f64::from(i), gtk::PositionType::Bottom, None);
                    }
                }
            }
            if let Some(p) = format::fan_percent(st).filter(|p| *p > 0)
                && !d.recently_changed(Ctl::Speed)
            {
                self.speed
                    .set_value((f64::from(p) / caps.speed_step).round().max(1.0));
            }
        }

        self.preset.set_visible(!caps.presets.is_empty());
        self.preset.set_sensitive(on);
        if *self.presets.borrow() != caps.presets {
            set_combo_items(&self.preset, &caps.presets);
            *self.presets.borrow_mut() = caps.presets.clone();
        }
        if !d.recently_changed(Ctl::Preset) {
            let current = st.attr_str("preset_mode");
            let index = caps
                .presets
                .iter()
                .position(|p| Some(p.as_str()) == current);
            self.preset
                .set_selected(index.map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
        }

        self.oscillate.set_visible(caps.oscillate);
        self.oscillate.set_sensitive(on);
        if !d.recently_changed(Ctl::Oscillate) {
            self.oscillate.set_active(
                st.attributes
                    .get("oscillating")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn speed_steps() {
        let step = 33.333333333333336;
        assert_eq!(super::steps(step), 3.0);
        assert_eq!(super::percent(2.0, step), 67);
        assert_eq!(super::percent(3.0, step), 100);
        assert_eq!(super::steps(1.0), 100.0);
    }
}
