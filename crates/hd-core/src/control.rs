//! Device controls: what entity windows and tray submenus may change, and the
//! only place that turns such a change into a Home Assistant service call.
//!
//! Security note: callers describe a change as a [`Command`]. The service
//! name and every payload key are fixed here, and every value is checked
//! against the capabilities and limits that the entity itself reports
//! (supported features, color modes, preset and HVAC mode lists, temperature
//! range). Names that come from Home Assistant, such as fan presets, are only
//! ever sent back to the same entity, and only if that entity listed them.

use serde_json::{Map, Value, json};

use crate::entry::{ServiceCall, domain_of, is_valid_entity_id};
use crate::i18n::tr;

/// Entity domains that have a control window (and optional tray controls).
pub const CONTROL_DOMAINS: &[&str] = &["light", "switch", "fan", "climate"];

/// HVAC modes known to Home Assistant. Other values are ignored.
pub const HVAC_MODES: [&str; 7] = [
    "off",
    "heat",
    "cool",
    "heat_cool",
    "auto",
    "dry",
    "fan_only",
];

/// Longest preset name accepted from Home Assistant (characters).
const MAX_PRESET_CHARS: usize = 64;
/// Most presets shown for one entity.
const MAX_PRESETS: usize = 32;

// `supported_features` bits (homeassistant.components.fan / climate).
const FAN_SET_SPEED: u64 = 1;
const FAN_OSCILLATE: u64 = 2;
const FAN_PRESET_MODE: u64 = 8;
const CLIMATE_TARGET_TEMPERATURE: u64 = 1;
const CLIMATE_TARGET_TEMPERATURE_RANGE: u64 = 2;

/// Preset colors for lights: an ID and its RGB value.
pub const COLOR_PRESETS: [(&str, [u8; 3]); 8] = [
    ("red", [237, 51, 59]),
    ("orange", [255, 120, 0]),
    ("yellow", [246, 211, 45]),
    ("green", [51, 209, 122]),
    ("cyan", [0, 200, 220]),
    ("blue", [53, 132, 228]),
    ("purple", [145, 65, 172]),
    ("pink", [255, 105, 180]),
];

/// The translated name of a color preset.
pub fn color_preset_label(id: &str) -> &'static str {
    match id {
        "red" => tr("Red"),
        "orange" => tr("Orange"),
        "yellow" => tr("Yellow"),
        "green" => tr("Green"),
        "cyan" => tr("Cyan"),
        "blue" => tr("Blue"),
        "purple" => tr("Purple"),
        _ => tr("Pink"),
    }
}

/// A change the user asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Turn a light, switch or fan on or off.
    Power(bool),
    /// Light brightness in percent (1–100).
    Brightness(u8),
    /// Light color temperature in kelvin.
    ColorTemp(u32),
    /// Light color.
    Color([u8; 3]),
    /// Fan speed in percent (0 turns the fan off).
    FanSpeed(u8),
    /// Fan preset, one of the entity's `preset_modes`.
    FanPreset(String),
    /// Fan oscillation.
    Oscillate(bool),
    /// Climate HVAC mode, one of [`HVAC_MODES`] that the entity supports.
    HvacMode(&'static str),
    /// Climate target temperature.
    Temperature(f64),
    /// Climate target temperature range.
    TemperatureRange { low: f64, high: f64 },
}

fn features(attrs: &Map<String, Value>) -> u64 {
    attrs
        .get("supported_features")
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

fn attr_f64(attrs: &Map<String, Value>, key: &str) -> Option<f64> {
    attrs
        .get(key)
        .and_then(Value::as_f64)
        .filter(|f| f.is_finite())
}

/// What a light can do.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LightCaps {
    pub dimmable: bool,
    /// Supported color temperature range in kelvin.
    pub color_temp: Option<(u32, u32)>,
    pub color: bool,
}

impl LightCaps {
    pub fn from_attrs(attrs: &Map<String, Value>) -> Self {
        let modes: Vec<&str> = attrs
            .get("supported_color_modes")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let color_temp = modes.contains(&"color_temp").then(|| {
            let k = |key, default: f64| {
                attr_f64(attrs, key)
                    .unwrap_or(default)
                    .clamp(1000.0, 20000.0)
                    .round() as u32
            };
            let (min, max) = (
                k("min_color_temp_kelvin", 2000.0),
                k("max_color_temp_kelvin", 6500.0),
            );
            if min < max { (min, max) } else { (2000, 6500) }
        });
        Self {
            dimmable: modes.iter().any(|m| *m != "onoff" && *m != "unknown"),
            color_temp,
            color: modes
                .iter()
                .any(|m| matches!(*m, "hs" | "xy" | "rgb" | "rgbw" | "rgbww")),
        }
    }
}

/// What a fan can do.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FanCaps {
    pub speed: bool,
    /// Size of one speed step in percent (1–100).
    pub speed_step: f64,
    pub oscillate: bool,
    /// Preset names reported by the entity (untrusted plain text).
    pub presets: Vec<String>,
}

impl FanCaps {
    pub fn from_attrs(attrs: &Map<String, Value>) -> Self {
        let f = features(attrs);
        let presets = if f & FAN_PRESET_MODE != 0 {
            attrs
                .get("preset_modes")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|p| is_valid_name(p))
                .take(MAX_PRESETS)
                .map(str::to_owned)
                .collect()
        } else {
            Vec::new()
        };
        Self {
            speed: f & FAN_SET_SPEED != 0,
            speed_step: attr_f64(attrs, "percentage_step")
                .unwrap_or(1.0)
                .clamp(1.0, 100.0),
            oscillate: f & FAN_OSCILLATE != 0,
            presets,
        }
    }
}

/// What a climate entity can do.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ClimateCaps {
    /// Supported HVAC modes, in the entity's order.
    pub hvac_modes: Vec<&'static str>,
    /// A single target temperature can be set.
    pub target: bool,
    /// A target temperature range can be set.
    pub range: bool,
    pub min_temp: f64,
    pub max_temp: f64,
    /// The entity's `target_temp_step`, if it reports one.
    pub step: Option<f64>,
}

impl ClimateCaps {
    pub fn from_attrs(attrs: &Map<String, Value>) -> Self {
        let f = features(attrs);
        let hvac_modes = attrs
            .get("hvac_modes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(|m| HVAC_MODES.iter().copied().find(|k| *k == m))
            .fold(Vec::new(), |mut v, m| {
                if !v.contains(&m) {
                    v.push(m);
                }
                v
            });
        // Temperatures can only be set within limits the entity reports.
        let limits = match (attr_f64(attrs, "min_temp"), attr_f64(attrs, "max_temp")) {
            (Some(min), Some(max)) if min < max => Some((min, max)),
            _ => None,
        };
        let (min_temp, max_temp) = limits.unwrap_or_default();
        Self {
            hvac_modes,
            target: limits.is_some() && f & CLIMATE_TARGET_TEMPERATURE != 0,
            range: limits.is_some() && f & CLIMATE_TARGET_TEMPERATURE_RANGE != 0,
            min_temp,
            max_temp,
            step: attr_f64(attrs, "target_temp_step").filter(|s| *s >= 0.01 && *s <= 10.0),
        }
    }

    /// The step for changing the target in the UI: the entity's own, or
    /// 1° for Fahrenheit and 0.5° otherwise (as Home Assistant's frontend).
    pub fn ui_step(&self, temp_unit: Option<&str>) -> f64 {
        self.step
            .unwrap_or(if temp_unit.is_some_and(|u| u.contains('F')) {
                1.0
            } else {
                0.5
            })
    }

    /// Round `t` to the entity's step (or 0.1) and clamp it to its limits.
    pub fn snap(&self, t: f64) -> Option<f64> {
        if !t.is_finite() || self.min_temp >= self.max_temp {
            return None;
        }
        let step = self.step.unwrap_or(0.1);
        let t = ((t / step).round() * step).clamp(self.min_temp, self.max_temp);
        Some((t * 100.0).round() / 100.0)
    }
}

/// Whether a name from Home Assistant (a preset) is acceptable to show and send back.
fn is_valid_name(s: &str) -> bool {
    !s.trim().is_empty()
        && s.chars().count() <= MAX_PRESET_CHARS
        && !s.chars().any(char::is_control)
}

/// The service call for `command` on `entity_id`, whose current attributes
/// are `attrs`. Returns `None` if the entity's domain does not support the
/// command or a value is outside what the entity reports.
///
/// This is the only place where hassdash4linux decides which service an
/// entity window or a tray submenu calls.
pub fn service_call(
    entity_id: &str,
    command: &Command,
    attrs: &Map<String, Value>,
) -> Option<ServiceCall> {
    if !is_valid_entity_id(entity_id) {
        return None;
    }
    let mut data = Map::new();
    let mut set = |k: &str, v: Value| {
        data.insert(k.to_owned(), v);
    };
    let (domain, service): (&'static str, &'static str) = match (domain_of(entity_id), command) {
        ("light", Command::Power(on)) => ("light", turn(*on)),
        ("switch", Command::Power(on)) => ("switch", turn(*on)),
        ("fan", Command::Power(on)) => ("fan", turn(*on)),

        ("light", Command::Brightness(pct)) => {
            if !LightCaps::from_attrs(attrs).dimmable || !(1..=100).contains(pct) {
                return None;
            }
            set("brightness_pct", json!(pct));
            ("light", "turn_on")
        }
        ("light", Command::ColorTemp(k)) => {
            let (min, max) = LightCaps::from_attrs(attrs).color_temp?;
            set("color_temp_kelvin", json!((*k).clamp(min, max)));
            ("light", "turn_on")
        }
        ("light", Command::Color(rgb)) => {
            if !LightCaps::from_attrs(attrs).color {
                return None;
            }
            set("rgb_color", json!(rgb));
            ("light", "turn_on")
        }

        ("fan", Command::FanSpeed(pct)) => {
            if !FanCaps::from_attrs(attrs).speed || *pct > 100 {
                return None;
            }
            set("percentage", json!(pct));
            ("fan", "set_percentage")
        }
        ("fan", Command::FanPreset(preset)) => {
            if !FanCaps::from_attrs(attrs).presets.contains(preset) {
                return None;
            }
            set("preset_mode", json!(preset));
            ("fan", "set_preset_mode")
        }
        ("fan", Command::Oscillate(on)) => {
            if !FanCaps::from_attrs(attrs).oscillate {
                return None;
            }
            set("oscillating", json!(on));
            ("fan", "oscillate")
        }

        ("climate", Command::HvacMode(mode)) => {
            if !ClimateCaps::from_attrs(attrs).hvac_modes.contains(mode) {
                return None;
            }
            set("hvac_mode", json!(mode));
            ("climate", "set_hvac_mode")
        }
        ("climate", Command::Temperature(t)) => {
            let caps = ClimateCaps::from_attrs(attrs);
            if !caps.target {
                return None;
            }
            set("temperature", json!(caps.snap(*t)?));
            ("climate", "set_temperature")
        }
        ("climate", Command::TemperatureRange { low, high }) => {
            let caps = ClimateCaps::from_attrs(attrs);
            let (low, high) = (caps.snap(*low)?, caps.snap(*high)?);
            if !caps.range || low > high {
                return None;
            }
            set("target_temp_low", json!(low));
            set("target_temp_high", json!(high));
            ("climate", "set_temperature")
        }
        _ => return None,
    };
    Some(ServiceCall {
        domain,
        service,
        entity_id: entity_id.to_owned(),
        data,
    })
}

fn turn(on: bool) -> &'static str {
    if on { "turn_on" } else { "turn_off" }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attrs(v: Value) -> Map<String, Value> {
        v.as_object().cloned().unwrap()
    }

    fn call(id: &str, c: Command, a: Value) -> Option<(String, Map<String, Value>)> {
        service_call(id, &c, &attrs(a)).map(|s| (format!("{}.{}", s.domain, s.service), s.data))
    }

    #[test]
    fn power() {
        let (svc, data) = call("switch.coffee", Command::Power(true), json!({})).unwrap();
        assert_eq!(svc, "switch.turn_on");
        assert!(data.is_empty());
        assert_eq!(
            call("fan.x", Command::Power(false), json!({})).unwrap().0,
            "fan.turn_off"
        );
        assert!(call("climate.x", Command::Power(true), json!({})).is_none());
        assert!(call("lock.door", Command::Power(false), json!({})).is_none());
        assert!(call("light.", Command::Power(true), json!({})).is_none());
    }

    #[test]
    fn lights() {
        let rgb = json!({"supported_color_modes": ["hs", "color_temp"],
                         "min_color_temp_kelvin": 2200, "max_color_temp_kelvin": 4000});
        let (svc, d) = call("light.k", Command::Brightness(40), rgb.clone()).unwrap();
        assert_eq!(
            (svc.as_str(), &d["brightness_pct"]),
            ("light.turn_on", &json!(40))
        );
        assert!(call("light.k", Command::Brightness(0), rgb.clone()).is_none());
        let (_, d) = call("light.k", Command::ColorTemp(6500), rgb.clone()).unwrap();
        assert_eq!(d["color_temp_kelvin"], json!(4000));
        assert!(call("light.k", Command::Color([1, 2, 3]), rgb).is_some());
        let onoff = json!({"supported_color_modes": ["onoff"]});
        assert!(call("light.k", Command::Brightness(50), onoff.clone()).is_none());
        assert!(call("light.k", Command::Color([1, 2, 3]), onoff.clone()).is_none());
        assert!(call("light.k", Command::ColorTemp(3000), onoff).is_none());
        assert!(call("switch.k", Command::Brightness(50), json!({})).is_none());
    }

    #[test]
    fn fans() {
        let a = json!({"supported_features": 1 | 2 | 8, "percentage_step": 33.333333333333336,
                       "preset_modes": ["auto", "sleep", "bad\nname", ""]});
        let caps = FanCaps::from_attrs(&attrs(a.clone()));
        assert_eq!(caps.presets, ["auto", "sleep"]);
        assert!((caps.speed_step - 33.33).abs() < 0.01);
        let (svc, d) = call("fan.f", Command::FanSpeed(67), a.clone()).unwrap();
        assert_eq!(
            (svc.as_str(), &d["percentage"]),
            ("fan.set_percentage", &json!(67))
        );
        assert!(call("fan.f", Command::FanSpeed(101), a.clone()).is_none());
        let (svc, d) = call("fan.f", Command::FanPreset("sleep".into()), a.clone()).unwrap();
        assert_eq!(
            (svc.as_str(), &d["preset_mode"]),
            ("fan.set_preset_mode", &json!("sleep"))
        );
        assert!(call("fan.f", Command::FanPreset("turbo".into()), a.clone()).is_none());
        assert!(call("fan.f", Command::FanPreset("bad\nname".into()), a.clone()).is_none());
        assert_eq!(
            call("fan.f", Command::Oscillate(true), a).unwrap().1["oscillating"],
            json!(true)
        );
        // No features: only on/off.
        assert!(call("fan.f", Command::FanSpeed(50), json!({})).is_none());
        assert!(call("fan.f", Command::Oscillate(true), json!({})).is_none());
        assert!(
            call(
                "fan.f",
                Command::FanPreset("auto".into()),
                json!({"preset_modes": ["auto"]})
            )
            .is_none()
        );
    }

    #[test]
    fn climate() {
        let a = json!({"supported_features": 1 | 2, "hvac_modes": ["off", "heat", "heat_cool", "warp"],
                       "min_temp": 7, "max_temp": 35, "target_temp_step": 0.5});
        let caps = ClimateCaps::from_attrs(&attrs(a.clone()));
        assert_eq!(caps.hvac_modes, ["off", "heat", "heat_cool"]);
        let (svc, d) = call("climate.c", Command::HvacMode("heat"), a.clone()).unwrap();
        assert_eq!(
            (svc.as_str(), &d["hvac_mode"]),
            ("climate.set_hvac_mode", &json!("heat"))
        );
        assert!(call("climate.c", Command::HvacMode("cool"), a.clone()).is_none());
        let (svc, d) = call("climate.c", Command::Temperature(21.3), a.clone()).unwrap();
        assert_eq!(
            (svc.as_str(), &d["temperature"]),
            ("climate.set_temperature", &json!(21.5))
        );
        let (_, d) = call("climate.c", Command::Temperature(99.0), a.clone()).unwrap();
        assert_eq!(d["temperature"], json!(35.0));
        assert!(call("climate.c", Command::Temperature(f64::NAN), a.clone()).is_none());
        let (_, d) = call(
            "climate.c",
            Command::TemperatureRange {
                low: 19.0,
                high: 24.0,
            },
            a.clone(),
        )
        .unwrap();
        assert_eq!(
            (&d["target_temp_low"], &d["target_temp_high"]),
            (&json!(19.0), &json!(24.0))
        );
        assert!(
            call(
                "climate.c",
                Command::TemperatureRange {
                    low: 25.0,
                    high: 20.0
                },
                a
            )
            .is_none()
        );
        // Without limits or the feature bit, temperatures cannot be set.
        assert!(
            call(
                "climate.c",
                Command::Temperature(21.0),
                json!({"supported_features": 1})
            )
            .is_none()
        );
        assert!(
            call(
                "climate.c",
                Command::Temperature(21.0),
                json!({"min_temp": 7, "max_temp": 35})
            )
            .is_none()
        );
    }
}
