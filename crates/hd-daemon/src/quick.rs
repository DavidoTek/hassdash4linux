//! Quick controls for device entries in the tray menu.
//!
//! DBusMenu has no sliders, so values are offered as fixed steps. Every item
//! carries a [`Command`]; when clicked, it is turned into a service call by
//! `hd_core::control::service_call`, which checks it against the entity's
//! current attributes again.

use hd_core::control::{
    COLOR_PRESETS, ClimateCaps, Command, FanCaps, LightCaps, color_preset_label,
};
use hd_core::i18n::{tr, trf};
use hd_ha::{EntityState, format};

/// One item of a device submenu (below "Open controls…").
#[derive(Debug, Clone, PartialEq)]
pub enum QuickItem {
    /// A checkmark item; clicking it sends `command`.
    Check {
        label: String,
        checked: bool,
        command: Command,
    },
    /// Mutually exclusive options; `selected` is the current one, if any.
    Radio {
        options: Vec<(String, Command)>,
        selected: Option<usize>,
    },
    Button {
        label: String,
        command: Command,
    },
    /// A disabled line, used as a heading or to show a value.
    Text(String),
    Submenu {
        label: String,
        items: Vec<QuickItem>,
    },
    Separator,
}

const BRIGHTNESS_STEPS: [u8; 5] = [10, 25, 50, 75, 100];
const MAX_PRESET_LABEL: usize = 40;

/// The quick controls for an available device.
pub fn items(st: &EntityState, temp_unit: Option<&str>) -> Vec<QuickItem> {
    match st.domain() {
        "light" => light(st),
        "switch" => vec![power(st)],
        "fan" => fan(st),
        "climate" => climate(st, temp_unit),
        _ => Vec::new(),
    }
}

fn power(st: &EntityState) -> QuickItem {
    QuickItem::Check {
        label: tr("Power").into(),
        checked: st.is_on(),
        command: Command::Power(!st.is_on()),
    }
}

fn percent_label(p: u8) -> String {
    format!("{} %", format::number(f64::from(p), Some(0)))
}

/// Radio options for percentages; the current value is selected if it is
/// within `tolerance` of an option.
fn percent_radio(
    steps: &[u8],
    current: Option<u8>,
    tolerance: u8,
    command: impl Fn(u8) -> Command,
) -> QuickItem {
    QuickItem::Radio {
        options: steps
            .iter()
            .map(|p| (percent_label(*p), command(*p)))
            .collect(),
        selected: current.and_then(|c| steps.iter().position(|p| p.abs_diff(c) <= tolerance)),
    }
}

fn light(st: &EntityState) -> Vec<QuickItem> {
    let caps = LightCaps::from_attrs(&st.attributes);
    let mut out = vec![power(st)];
    if caps.dimmable {
        out.push(QuickItem::Separator);
        out.push(QuickItem::Text(tr("Brightness").into()));
        let current = format::brightness_percent(st).filter(|_| st.is_on());
        out.push(percent_radio(
            &BRIGHTNESS_STEPS,
            current,
            2,
            Command::Brightness,
        ));
    }
    let mut colors = Vec::new();
    if let Some((min, max)) = caps.color_temp {
        colors.push(QuickItem::Button {
            label: tr("Warm white").into(),
            command: Command::ColorTemp(min),
        });
        colors.push(QuickItem::Button {
            label: tr("Neutral white").into(),
            command: Command::ColorTemp(min.midpoint(max)),
        });
        colors.push(QuickItem::Button {
            label: tr("Cool white").into(),
            command: Command::ColorTemp(max),
        });
    }
    if caps.color {
        if !colors.is_empty() {
            colors.push(QuickItem::Separator);
        }
        colors.extend(COLOR_PRESETS.iter().map(|(id, rgb)| QuickItem::Button {
            label: color_preset_label(id).into(),
            command: Command::Color(*rgb),
        }));
    }
    if !colors.is_empty() {
        out.push(QuickItem::Separator);
        out.push(QuickItem::Submenu {
            label: tr("Color").into(),
            items: colors,
        });
    }
    out
}

/// Speed options: every step for fans with few speeds, otherwise quarters.
fn fan_steps(step: f64) -> Vec<u8> {
    if step >= 10.0 {
        let n = (100.0 / step).round() as u32;
        (1..=n)
            .map(|i| (f64::from(i) * step).round().min(100.0) as u8)
            .collect()
    } else {
        vec![25, 50, 75, 100]
    }
}

fn fan(st: &EntityState) -> Vec<QuickItem> {
    let caps = FanCaps::from_attrs(&st.attributes);
    let mut out = vec![power(st)];
    if caps.speed {
        out.push(QuickItem::Separator);
        out.push(QuickItem::Text(tr("Speed").into()));
        let current = format::fan_percent(st).filter(|_| st.is_on());
        let tolerance = (caps.speed_step / 2.0).floor().min(12.0) as u8;
        out.push(percent_radio(
            &fan_steps(caps.speed_step),
            current,
            tolerance,
            Command::FanSpeed,
        ));
    }
    if !caps.presets.is_empty() {
        out.push(QuickItem::Separator);
        out.push(QuickItem::Text(tr("Preset").into()));
        let current = st.attr_str("preset_mode");
        out.push(QuickItem::Radio {
            selected: caps
                .presets
                .iter()
                .position(|p| Some(p.as_str()) == current),
            options: caps
                .presets
                .iter()
                .map(|p| {
                    (
                        hd_core::truncate_chars(p, MAX_PRESET_LABEL),
                        Command::FanPreset(p.clone()),
                    )
                })
                .collect(),
        });
    }
    if caps.oscillate {
        let on = st
            .attributes
            .get("oscillating")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        out.push(QuickItem::Separator);
        out.push(QuickItem::Check {
            label: tr("Oscillate").into(),
            checked: on,
            command: Command::Oscillate(!on),
        });
    }
    out
}

fn climate(st: &EntityState, unit: Option<&str>) -> Vec<QuickItem> {
    let caps = ClimateCaps::from_attrs(&st.attributes);
    let mut out = Vec::new();
    if let Some(t) = st.attr_f64("current_temperature") {
        let mut line = trf(
            "Current: {temperature}",
            &[("temperature", &format::temperature(t, unit))],
        );
        if let Some(a) = st.attr_str("hvac_action") {
            line = format!("{line} · {}", format::hvac_action_label(a));
        }
        out.push(QuickItem::Text(line));
    }
    let target = st.attr_f64("temperature").filter(|_| caps.target);
    if let Some(t) = format::climate_target(st, unit) {
        out.push(QuickItem::Text(trf(
            "Target: {temperature}",
            &[("temperature", &t)],
        )));
    }
    if let Some(t) = target {
        let step = caps.ui_step(unit);
        for warmer in [true, false] {
            let delta = if warmer { step } else { -step };
            let Some(new) = caps.snap(t + delta).filter(|n| (n - t).abs() > 1e-6) else {
                continue; // at the limit
            };
            let temperature = format::temperature(new, unit);
            let args = [("temperature", temperature.as_str())];
            out.push(QuickItem::Button {
                label: if warmer {
                    trf("Warmer: {temperature}", &args)
                } else {
                    trf("Cooler: {temperature}", &args)
                },
                command: Command::Temperature(new),
            });
        }
    }
    if !caps.hvac_modes.is_empty() {
        if !out.is_empty() {
            out.push(QuickItem::Separator);
        }
        out.push(QuickItem::Text(tr("Mode").into()));
        out.push(QuickItem::Radio {
            selected: caps.hvac_modes.iter().position(|m| *m == st.state),
            options: caps
                .hvac_modes
                .iter()
                .map(|m| (format::hvac_mode_label(m), Command::HvacMode(m)))
                .collect(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn st(id: &str, state: &str, attrs: serde_json::Value) -> EntityState {
        EntityState {
            entity_id: id.into(),
            state: state.into(),
            attributes: attrs.as_object().cloned().unwrap(),
            last_changed: None,
        }
    }

    /// Every command in the menu must pass the allowlist for that entity.
    fn assert_allowed(s: &EntityState, items: &[QuickItem]) {
        for i in items {
            let cmds: Vec<&Command> = match i {
                QuickItem::Check { command, .. } | QuickItem::Button { command, .. } => {
                    vec![command]
                }
                QuickItem::Radio { options, .. } => options.iter().map(|o| &o.1).collect(),
                QuickItem::Submenu { items, .. } => {
                    assert_allowed(s, items);
                    vec![]
                }
                _ => vec![],
            };
            for c in cmds {
                assert!(
                    hd_core::control::service_call(&s.entity_id, c, &s.attributes).is_some(),
                    "{c:?} rejected for {}",
                    s.entity_id
                );
            }
        }
    }

    #[test]
    fn fan_steps_follow_the_device() {
        assert_eq!(fan_steps(33.333333333333336), [33, 67, 100]);
        assert_eq!(fan_steps(25.0), [25, 50, 75, 100]);
        assert_eq!(fan_steps(1.0), [25, 50, 75, 100]);
    }

    #[test]
    fn menus_only_offer_allowed_commands() {
        let light = st(
            "light.l",
            "on",
            json!({"supported_color_modes": ["color_temp", "hs"], "brightness": 128}),
        );
        let items = items(&light, None);
        assert!(items.iter().any(|i| matches!(
            i,
            QuickItem::Radio {
                selected: Some(2),
                ..
            }
        )));
        assert_allowed(&light, &items);

        let fan = st(
            "fan.f",
            "on",
            json!({"supported_features": 11, "percentage": 67, "percentage_step": 33.333333333333336,
                   "preset_modes": ["auto", "smart"], "preset_mode": "smart", "oscillating": false}),
        );
        let fi = super::items(&fan, None);
        assert!(fi.iter().any(
            |i| matches!(i, QuickItem::Radio { selected: Some(1), options } if options.len() == 3)
        ));
        assert_allowed(&fan, &fi);

        let climate = st(
            "climate.c",
            "heat",
            json!({"supported_features": 1, "hvac_modes": ["off", "heat"], "min_temp": 7,
                   "max_temp": 35, "temperature": 21, "current_temperature": 19.5}),
        );
        let ci = super::items(&climate, Some("°C"));
        assert!(ci.iter().any(|i| matches!(i, QuickItem::Button { command: Command::Temperature(t), .. } if *t == 21.5)));
        assert_allowed(&climate, &ci);

        // At the upper limit there is no "warmer" button.
        let hot = st(
            "climate.c",
            "heat",
            json!({"supported_features": 1, "hvac_modes": ["heat"], "min_temp": 7,
                   "max_temp": 35, "temperature": 35}),
        );
        let hi = super::items(&hot, None);
        assert_eq!(
            hi.iter()
                .filter(|i| matches!(i, QuickItem::Button { .. }))
                .count(),
            1
        );
    }
}
