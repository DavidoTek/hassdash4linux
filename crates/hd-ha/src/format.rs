//! Human-readable entity states for the tray menu and windows.
//!
//! Everything returned here is plain text; callers must never interpret it
//! as markup.

use hd_core::i18n::{language, tr};

use crate::EntityState;

/// Format a number with `decimals` places using the UI language's decimal separator.
pub fn number(value: f64, decimals: Option<usize>) -> String {
    let s = match decimals {
        Some(d) => format!("{value:.d$}", d = d.min(6)),
        None => {
            let s = format!("{value}");
            if s.contains('e') {
                format!("{value:.3}")
            } else {
                s
            }
        }
    };
    if language() == Some("de") {
        s.replace('.', ",")
    } else {
        s
    }
}

/// `value unit`, with no space before `%` (English) as Home Assistant does.
fn with_unit(value: &str, unit: Option<&str>) -> String {
    match unit.map(str::trim).filter(|u| !u.is_empty()) {
        None => value.to_owned(),
        Some("%") if language() != Some("de") => format!("{value}%"),
        Some(u) => format!("{value} {}", hd_core::truncate_chars(u, 20)),
    }
}

/// The value of a sensor or binary sensor. `display_precision` comes from the
/// entity registry, if known.
pub fn sensor_value(st: &EntityState, display_precision: Option<usize>) -> String {
    if st.is_unavailable() {
        return "—".to_owned();
    }
    if st.domain() == "binary_sensor" {
        return binary_sensor_value(st).to_owned();
    }
    let unit = st.attr_str("unit_of_measurement");
    let value = match st.state.parse::<f64>() {
        Ok(f) if f.is_finite() => number(f, display_precision),
        _ => hd_core::truncate_chars(&st.state, 60),
    };
    with_unit(&value, unit)
}

/// On/off wording for binary sensors, depending on the device class.
pub fn binary_sensor_value(st: &EntityState) -> &'static str {
    let on = st.is_on();
    let pick = |a: &'static str, b: &'static str| if on { a } else { b };
    match st.attr_str("device_class").unwrap_or("") {
        "door" | "garage_door" | "opening" | "window" => pick(tr("Open"), tr("Closed")),
        "motion" | "occupancy" | "sound" | "vibration" | "moving" | "gas" | "smoke"
        | "carbon_monoxide" | "tamper" | "safety" | "problem" => pick(tr("Detected"), tr("Clear")),
        "presence" => pick(tr("Home"), tr("Away")),
        "moisture" => pick(tr("Wet"), tr("Dry")),
        "lock" => pick(tr("Unlocked"), tr("Locked")),
        "battery" => pick(tr("Low"), tr("Normal")),
        "connectivity" => pick(tr("Connected"), tr("Disconnected")),
        "plug" => pick(tr("Plugged in"), tr("Unplugged")),
        "running" => pick(tr("Running"), tr("Not running")),
        _ => pick(tr("On"), tr("Off")),
    }
}

/// Brightness in percent (0–100) of a light.
pub fn brightness_percent(st: &EntityState) -> Option<u8> {
    st.attr_f64("brightness")
        .map(|b| ((b / 255.0) * 100.0).round().clamp(0.0, 100.0) as u8)
}

/// Speed of a fan in percent (0–100).
pub fn fan_percent(st: &EntityState) -> Option<u8> {
    st.attr_f64("percentage")
        .map(|p| p.round().clamp(0.0, 100.0) as u8)
}

/// A temperature with one decimal if needed, e.g. `21.5 °C`. Without a known
/// unit only `°` is shown.
pub fn temperature(value: f64, unit: Option<&str>) -> String {
    let decimals = if (value * 10.0).round() % 10.0 == 0.0 {
        0
    } else {
        1
    };
    let n = number(value, Some(decimals));
    match unit {
        Some(u) => with_unit(&n, Some(u)),
        None => format!("{n}°"),
    }
}

/// The translated name of an HVAC mode.
pub fn hvac_mode_label(mode: &str) -> String {
    match mode {
        "off" => tr("Off"),
        "heat" => tr("Heat"),
        "cool" => tr("Cool"),
        "heat_cool" => tr("Heat/Cool"),
        "auto" => tr("Auto"),
        "dry" => tr("Dry"),
        "fan_only" => tr("Fan only"),
        other => return hd_core::truncate_chars(other, 40),
    }
    .to_owned()
}

/// The translated name of what a climate device is doing (`hvac_action`).
pub fn hvac_action_label(action: &str) -> String {
    match action {
        "off" => tr("Off"),
        "heating" => tr("Heating"),
        "cooling" => tr("Cooling"),
        "drying" => tr("Drying"),
        "idle" => tr("Idle"),
        "fan" => tr("Fan running"),
        "preheating" => tr("Preheating"),
        "defrosting" => tr("Defrosting"),
        other => return hd_core::truncate_chars(other, 40),
    }
    .to_owned()
}

/// The target of a climate device: `22 °C` or `20–24 °C`.
pub fn climate_target(st: &EntityState, unit: Option<&str>) -> Option<String> {
    match (
        st.attr_f64("target_temp_low"),
        st.attr_f64("target_temp_high"),
    ) {
        (Some(low), Some(high)) => Some(format!(
            "{}–{}",
            number(low, Some(if low.fract() == 0.0 { 0 } else { 1 })),
            temperature(high, unit)
        )),
        _ => st.attr_f64("temperature").map(|t| temperature(t, unit)),
    }
}

/// Short state of a device, e.g. `On · 60 %` or `Heat · 21 °C → 22 °C`.
/// `temp_unit` is the instance's temperature unit (for climate devices).
pub fn entity_state(st: &EntityState, temp_unit: Option<&str>) -> String {
    if st.is_unavailable() {
        return tr("Unavailable").to_owned();
    }
    let percent = match st.domain() {
        "light" => brightness_percent(st),
        "fan" => fan_percent(st),
        "climate" => return climate_state(st, temp_unit),
        _ => None,
    };
    match st.state.as_str() {
        "on" => match percent {
            Some(p) => format!("{} · {}", tr("On"), with_unit(&p.to_string(), Some("%"))),
            None => tr("On").to_owned(),
        },
        "off" => tr("Off").to_owned(),
        other => hd_core::truncate_chars(other, 40),
    }
}

fn climate_state(st: &EntityState, unit: Option<&str>) -> String {
    let mode = hvac_mode_label(&st.state);
    let current = st
        .attr_f64("current_temperature")
        .map(|t| temperature(t, unit));
    match (current, climate_target(st, unit)) {
        (Some(c), Some(t)) => format!("{mode} · {c} → {t}"),
        (Some(v), None) | (None, Some(v)) => format!("{mode} · {v}"),
        (None, None) => mode,
    }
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

    #[test]
    fn sensors() {
        // The test environment's language is not forced; only check structure.
        let s = st("sensor.t", "21.456", json!({"unit_of_measurement": "°C"}));
        let v = sensor_value(&s, Some(1));
        assert!(v == "21.5 °C" || v == "21,5 °C", "{v}");
        assert_eq!(
            sensor_value(&st("sensor.t", "unavailable", json!({})), None),
            "—"
        );
        let b = st("binary_sensor.d", "on", json!({"device_class": "door"}));
        assert_eq!(binary_sensor_value(&b), tr("Open"));
        assert_eq!(
            sensor_value(&st("sensor.mode", "eco", json!({})), None),
            "eco"
        );
    }

    #[test]
    fn lights() {
        let l = st("light.k", "on", json!({"brightness": 153}));
        assert_eq!(brightness_percent(&l), Some(60));
        assert!(entity_state(&l, None).starts_with(tr("On")));
        assert_eq!(
            entity_state(&st("switch.s", "off", json!({})), None),
            tr("Off")
        );
    }

    #[test]
    fn fans_and_climate() {
        let f = st("fan.f", "on", json!({"percentage": 66.7}));
        assert_eq!(fan_percent(&f), Some(67));
        assert!(
            entity_state(&f, None).ends_with("67%") || entity_state(&f, None).ends_with("67 %")
        );
        let c = st(
            "climate.c",
            "heat",
            json!({"current_temperature": 20, "temperature": 21.5}),
        );
        let s = entity_state(&c, Some("°C"));
        assert!(s.starts_with(tr("Heat")), "{s}");
        assert!(s.contains("20 °C → 21") && s.ends_with("5 °C"), "{s}");
        let r = st(
            "climate.r",
            "heat_cool",
            json!({"target_temp_low": 20, "target_temp_high": 24.5}),
        );
        assert!(climate_target(&r, None).unwrap().starts_with("20–24"));
        assert_eq!(temperature(21.0, None), "21°");
        assert_eq!(hvac_mode_label("warp_drive"), "warp_drive");
    }
}
