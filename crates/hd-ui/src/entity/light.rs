//! Light controls: power, brightness, color temperature and color.

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use serde_json::Value;

use hd_core::control::{COLOR_PRESETS, Command, LightCaps, color_preset_label};
use hd_core::i18n::tr;
use hd_ha::{EntityState, format};

use super::{Ctl, Device, Panel, power_row, slider_row, update_power};

pub(super) struct Light {
    d: Rc<Device>,
    power: adw::SwitchRow,
    brightness_row: adw::ActionRow,
    brightness: gtk::Scale,
    temp_row: adw::ActionRow,
    temp: gtk::Scale,
    color_row: adw::ActionRow,
    color: gtk::ColorDialogButton,
}

impl Light {
    pub(super) fn new(d: &Rc<Device>) -> Self {
        install_css();
        let power = power_row(d);

        let (brightness_row, brightness) =
            slider_row(d, tr("Brightness"), (1.0, 100.0, 1.0), |v| {
                format!("{v:.0} %")
            });
        let d2 = d.clone();
        brightness.connect_value_changed(move |s| {
            let pct = s.value().round().clamp(1.0, 100.0) as u8;
            d2.change(Ctl::Brightness, Command::Brightness(pct));
        });

        let (temp_row, temp) =
            slider_row(d, tr("Color temperature"), (2000.0, 6500.0, 50.0), |v| {
                format!("{v:.0} K")
            });
        temp.add_css_class("hd-temp-scale");
        let d2 = d.clone();
        temp.connect_value_changed(move |s| {
            d2.change(Ctl::ColorTemp, Command::ColorTemp(s.value().round() as u32));
        });

        let color = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).build(),
        ));
        color.set_valign(gtk::Align::Center);
        color.update_property(&[gtk::accessible::Property::Label(tr("Color"))]);
        let color_row = adw::ActionRow::builder()
            .title(tr("Color"))
            .visible(false)
            .build();
        let presets = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        presets.set_valign(gtk::Align::Center);
        for (id, rgb) in COLOR_PRESETS {
            let b = gtk::Button::builder()
                .css_classes(["circular", "hd-swatch", &format!("hd-swatch-{id}")])
                .tooltip_text(color_preset_label(id))
                .width_request(22)
                .height_request(22)
                .build();
            b.update_property(&[gtk::accessible::Property::Label(color_preset_label(id))]);
            let d2 = d.clone();
            b.connect_clicked(move |_| d2.change(Ctl::Color, Command::Color(rgb)));
            presets.append(&b);
        }
        color_row.add_suffix(&presets);
        color_row.add_suffix(&color);
        d.controls.add(&color_row);
        let d2 = d.clone();
        color.connect_rgba_notify(move |b| {
            let rgba = b.rgba();
            let rgb = [rgba.red(), rgba.green(), rgba.blue()]
                .map(|x| (x * 255.0).round().clamp(0.0, 255.0) as u8);
            d2.change(Ctl::Color, Command::Color(rgb));
        });

        Self {
            d: d.clone(),
            power,
            brightness_row,
            brightness,
            temp_row,
            temp,
            color_row,
            color,
        }
    }
}

impl Panel for Light {
    fn update(&self, st: &EntityState) {
        let d = &self.d;
        update_power(d, &self.power, st);
        let caps = LightCaps::from_attrs(&st.attributes);
        let on = st.is_on();

        self.brightness_row.set_visible(caps.dimmable);
        self.brightness.set_sensitive(on);
        if let Some(p) = format::brightness_percent(st)
            && !d.recently_changed(Ctl::Brightness)
        {
            self.brightness.set_value(f64::from(p.max(1)));
        }

        self.temp_row.set_visible(caps.color_temp.is_some());
        self.temp.set_sensitive(on);
        if let Some((min, max)) = caps.color_temp {
            self.temp.set_range(f64::from(min), f64::from(max));
            if let Some(k) = st.attr_f64("color_temp_kelvin")
                && !d.recently_changed(Ctl::ColorTemp)
            {
                self.temp.set_value(k);
            }
        }

        self.color_row.set_visible(caps.color);
        self.color_row.set_sensitive(on);
        if let Some(rgb) = st.attributes.get("rgb_color").and_then(Value::as_array) {
            let v: Vec<f32> = rgb
                .iter()
                .filter_map(Value::as_f64)
                .map(|x| (x / 255.0).clamp(0.0, 1.0) as f32)
                .collect();
            if v.len() == 3 && !d.recently_changed(Ctl::Color) {
                self.color
                    .set_rgba(&gtk::gdk::RGBA::new(v[0], v[1], v[2], 1.0));
            }
        }
    }
}

fn install_css() {
    thread_local!(static DONE: Cell<bool> = const { Cell::new(false) });
    if DONE.with(|d| d.replace(true)) {
        return;
    }
    let mut css = String::from(
        ".hd-swatch { min-width: 22px; min-height: 22px; padding: 0; border: 1px solid alpha(currentColor, 0.25); }\n\
         .hd-temp-scale trough { background-image: linear-gradient(to right, #ff9f43, #fff4e0, #cfe3ff); }\n",
    );
    for (id, [r, g, b]) in COLOR_PRESETS {
        css.push_str(&format!(
            ".hd-swatch-{id} {{ background: rgb({r},{g},{b}); }}\n"
        ));
    }
    let provider = gtk::CssProvider::new();
    provider.load_from_string(&css);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
