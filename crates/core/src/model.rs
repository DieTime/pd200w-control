//! The data the app and the CLI work with: what the microphone reports, what
//! it only accepts (EQ, dynamics, lighting) and what is remembered between runs.

use serde::{Deserialize, Serialize};

/// Shape of an EQ band. The numbers are the firmware's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum FilterType {
    Peaking,
    LowPass,
    HighPass,
    LowShelf,
    HighShelf,
}

impl FilterType {
    pub fn code(self) -> u16 {
        match self {
            FilterType::Peaking => 0,
            FilterType::LowPass => 1,
            FilterType::HighPass => 2,
            FilterType::LowShelf => 3,
            FilterType::HighShelf => 4,
        }
    }

    pub fn from_code(code: u16) -> FilterType {
        match code {
            1 => FilterType::LowPass,
            2 => FilterType::HighPass,
            3 => FilterType::LowShelf,
            4 => FilterType::HighShelf,
            _ => FilterType::Peaking,
        }
    }

    /// Filter type code for `model`. The PD200W numbers them differently
    /// (verified from MAONO Link USB capture): 0 = LowShelf, 1 = Peaking,
    /// 2 = HighShelf, 3 = LowPass, 5 = HighPass.
    pub fn code_on(self, model: MicModel) -> u16 {
        if model == MicModel::Pd200w {
            match self {
                FilterType::LowShelf => 0,
                FilterType::Peaking => 1,
                FilterType::HighShelf => 2,
                FilterType::LowPass => 3,
                FilterType::HighPass => 5,
            }
        } else {
            self.code()
        }
    }

    pub fn from_code_on(model: MicModel, code: u16) -> FilterType {
        if model == MicModel::Pd200w {
            match code {
                0 => FilterType::LowShelf,
                2 => FilterType::HighShelf,
                3 => FilterType::LowPass,
                5 => FilterType::HighPass,
                _ => FilterType::Peaking,
            }
        } else {
            FilterType::from_code(code)
        }
    }
}

/// One of the seven EQ bands: five parametric ones, then the high-pass and
/// the low-pass filter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EqBand {
    pub enabled: bool,
    pub filter: FilterType,
    /// Hz, 20–22000.
    pub frequency: u16,
    /// dB, −12 … +12; ignored by the firmware for HPF and LPF.
    pub gain_db: f32,
    /// 0.1 – 10.
    pub q: f32,
}

pub const EQ_BANDS: usize = 7;
pub const HPF_INDEX: usize = 5;
pub const LPF_INDEX: usize = 6;

impl EqBand {
    /// Keeps every value inside what the firmware accepts.
    pub fn clamped(self) -> EqBand {
        EqBand {
            frequency: self.frequency.clamp(20, 22_000),
            gain_db: round1(self.gain_db.clamp(-12.0, 12.0)),
            q: (self.q.clamp(0.1, 10.0) * 100.0).round() / 100.0,
            ..self
        }
    }
}

/// Compressor or limiter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Dynamics {
    pub enabled: bool,
    pub threshold_db: f32,
}

/// Lower ends of the thresholds, as MAONO Link offers them.
pub const COMPRESSOR_MIN_DB: f32 = -40.0;
pub const LIMITER_MIN_DB: f32 = -80.0;

impl Dynamics {
    pub fn clamped(self, min_db: f32) -> Dynamics {
        Dynamics { threshold_db: round1(self.threshold_db.clamp(min_db, 0.0)), ..self }
    }
}

/// Onboard reverb (PD200W: enable on 0x2082, depth 0–9 on 0x2083, shown as 1–10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Reverb {
    pub enabled: bool,
    /// 1–10 in the UI (firmware stores 0–9).
    pub level: u8,
}

impl Default for Reverb {
    fn default() -> Self {
        Reverb { enabled: false, level: 1 }
    }
}

impl Reverb {
    pub fn clamped(self) -> Reverb {
        Reverb { level: self.level.clamp(1, 10), ..self }
    }
}

/// The colours of the ring light, in firmware order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum RgbColor {
    White,
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
    Rainbow,
}

impl RgbColor {
    pub const ALL: [RgbColor; 9] = [
        RgbColor::White,
        RgbColor::Red,
        RgbColor::Orange,
        RgbColor::Yellow,
        RgbColor::Green,
        RgbColor::Cyan,
        RgbColor::Blue,
        RgbColor::Purple,
        RgbColor::Rainbow,
    ];

    pub fn code(self) -> u16 {
        RgbColor::ALL.iter().position(|&c| c == self).unwrap_or(0) as u16
    }

    pub fn from_code(code: u16) -> RgbColor {
        RgbColor::ALL.get(usize::from(code)).copied().unwrap_or(RgbColor::White)
    }

    /// The colour's number on `model`. The PD100X counts the other way round at the ends:
    /// 0 is its built-in rainbow and 8 is white (Gr0niec/rgbman `MaonoDevice`: "0 is the mic's
    /// built-in rainbow, 8 is white"; #25: white and rainbow came out swapped).
    pub fn code_on(self, model: MicModel) -> u16 {
        swap_ends(model, self.code())
    }

    pub fn from_code_on(model: MicModel, code: u16) -> RgbColor {
        RgbColor::from_code(swap_ends(model, code))
    }
}

fn swap_ends(model: MicModel, code: u16) -> u16 {
    match (model, code) {
        (MicModel::Pd100x, 0) => 8,
        (MicModel::Pd100x, 8) => 0,
        _ => code,
    }
}

/// Which microphone of the family is plugged in. They share the protocol, but not every
/// register means the same on each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MicModel {
    /// PD200X and PD200XS, the models the protocol was captured from.
    #[default]
    Pd200x,
    /// PD200W (USB 352f:0411 and 2.4 GHz wireless receiver 352f:040e).
    Pd200w,
    Pd300x,
    Pd100x,
}

impl MicModel {
    pub fn from_product_id(pid: u16) -> MicModel {
        match pid {
            0x0411 | 0x040E => MicModel::Pd200w,
            0x0008 => MicModel::Pd300x,
            0x0108 | 0x010C => MicModel::Pd100x,
            _ => MicModel::Pd200x,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            MicModel::Pd200x => "PD200X",
            MicModel::Pd200w => "PD200W",
            MicModel::Pd300x => "PD300X",
            MicModel::Pd100x => "PD100X",
        }
    }
}

/// RGB lighting effect on models that support multiple effects (PD200W).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum RgbEffect {
    #[default]
    Fixed,
    Rainbow,
    Breathing,
}

impl RgbEffect {
    pub fn code(self) -> u16 {
        match self {
            RgbEffect::Fixed => 0,
            RgbEffect::Rainbow => 1,
            RgbEffect::Breathing => 2,
        }
    }

    pub fn from_code(code: u16) -> RgbEffect {
        match code {
            1 => RgbEffect::Rainbow,
            2 => RgbEffect::Breathing,
            _ => RgbEffect::Fixed,
        }
    }
}

/// Headphone jack routing on models with independent mic/computer monitoring (PD200W, register 0x20AF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum MonitorMode {
    Off,
    Mic,
    Computer,
    #[default]
    Both,
}

impl MonitorMode {
    pub fn code(self) -> u16 {
        match self {
            MonitorMode::Off => 3,
            MonitorMode::Mic => 5,
            MonitorMode::Computer => 6,
            MonitorMode::Both => 7,
        }
    }

    pub fn from_code(code: u16) -> MonitorMode {
        match code {
            3 | 4 => MonitorMode::Off,
            5 => MonitorMode::Mic,
            6 => MonitorMode::Computer,
            _ => MonitorMode::Both,
        }
    }

    pub fn has_mic(self) -> bool {
        matches!(self, MonitorMode::Mic | MonitorMode::Both)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Lighting {
    pub enabled: bool,
    /// 0–100.
    pub brightness: u8,
    pub color: RgbColor,
    /// Lighting effect (static, rainbow loop, breathing); used on PD200W.
    #[serde(default)]
    pub effect: RgbEffect,
    /// The ring goes dark while the microphone is muted.
    pub linkage: bool,
}

impl Default for Lighting {
    fn default() -> Self {
        Lighting { enabled: true, brightness: 60, color: RgbColor::Rainbow, effect: RgbEffect::Fixed, linkage: false }
    }
}

/// What the microphone reports when asked; the knob and the buttons on the
/// device change these too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LiveState {
    pub mute: bool,
    /// 0–100, the hardware preamp (0 … about +42 dB).
    pub gain: u8,
    /// Hear yourself on the headphone output.
    pub monitor: bool,
    /// Detailed headphone routing on models that support it (PD200W).
    #[serde(default)]
    pub monitor_mode: Option<MonitorMode>,
    /// 0–100.
    pub headphone: u8,
    pub noise_cancellation: bool,
    /// 0–40.
    pub nc_strength: u8,
    /// Battery percentage (0–100) on wireless models (PD200W).
    #[serde(default)]
    pub battery: Option<u8>,
    /// Whether the battery is actively charging (PD200W, register 0x0049).
    #[serde(default)]
    pub charging: Option<bool>,
    /// `true` when connected via the 2.4 GHz wireless receiver, `false` over USB (PD200W).
    #[serde(default)]
    pub wireless: Option<bool>,
}

/// EQ, compressor and limiter, as read from the device or remembered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Tone {
    /// Id of the preset or own profile the EQ came from; `None` once changed by hand.
    pub source: Option<String>,
    /// Always [`EQ_BANDS`] entries.
    pub eq: Vec<EqBand>,
    pub compressor: Dynamics,
    pub limiter: Dynamics,
    /// Onboard reverb (PD200W); defaults to off so older settings files deserialize cleanly.
    #[serde(default)]
    pub reverb: Reverb,
}

impl Default for Tone {
    fn default() -> Self {
        Tone {
            source: Some("flat".into()),
            eq: crate::presets::FLAT.to_vec(),
            compressor: Dynamics { enabled: false, threshold_db: -20.0 },
            limiter: Dynamics { enabled: false, threshold_db: -3.0 },
            reverb: Reverb::default(),
        }
    }
}

/// An EQ the user saved under a name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub eq: Vec<EqBand>,
}

/// Everything for one use (meeting, stream, …) under a name, switched together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub gain: u8,
    pub noise_cancellation: bool,
    pub nc_strength: u8,
    /// The system volume in dB; `None` when PipeWire had no source for the microphone.
    pub boost_db: Option<f32>,
    /// `None` on a model whose EQ is not mapped.
    pub tone: Option<Tone>,
    pub lighting: Option<Lighting>,
}

/// Everything the app keeps in `settings.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `None` until the user changed the tone in the app; only then is it
    /// written to the microphone when it is plugged in.
    pub tone: Option<Tone>,
    pub lighting: Option<Lighting>,
    pub profiles: Vec<Profile>,
    pub scenes: Vec<Scene>,
    /// Send `tone` and `lighting` to the microphone when it is plugged in. Off
    /// by default: the microphone keeps its settings and the app reads them.
    pub restore_on_connect: bool,
    /// The software boost to go back to when it is switched on again.
    pub boost_db: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            tone: None,
            lighting: None,
            profiles: Vec::new(),
            scenes: Vec::new(),
            restore_on_connect: false,
            boost_db: 10.0,
        }
    }
}

pub(crate) fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_band_is_clamped_to_the_firmware_range() {
        let b = EqBand { enabled: true, filter: FilterType::Peaking, frequency: 5, gain_db: 30.04, q: 0.001 }.clamped();
        assert_eq!((b.frequency, b.gain_db, b.q), (20, 12.0, 0.1));
        let b = EqBand { enabled: true, filter: FilterType::Peaking, frequency: 60_000, gain_db: -2.04, q: 1.394 }
            .clamped();
        assert_eq!((b.frequency, b.gain_db, b.q), (22_000, -2.0, 1.39));
    }

    #[test]
    fn dynamics_threshold_stays_between_min_and_zero() {
        let d = Dynamics { enabled: true, threshold_db: 3.0 }.clamped(COMPRESSOR_MIN_DB);
        assert_eq!(d.threshold_db, 0.0);
        let d = Dynamics { enabled: true, threshold_db: -99.0 }.clamped(LIMITER_MIN_DB);
        assert_eq!(d.threshold_db, -80.0);
    }

    #[test]
    fn color_codes_follow_firmware_order() {
        assert_eq!(RgbColor::White.code(), 0);
        assert_eq!(RgbColor::Cyan.code(), 5);
        assert_eq!(RgbColor::Rainbow.code(), 8);
        assert_eq!(RgbColor::from_code(5), RgbColor::Cyan);
        assert_eq!(RgbColor::from_code(99), RgbColor::White);
    }

    #[test]
    fn the_pd100x_has_white_and_rainbow_swapped() {
        assert_eq!(RgbColor::White.code_on(MicModel::Pd100x), 8);
        assert_eq!(RgbColor::Rainbow.code_on(MicModel::Pd100x), 0);
        assert_eq!(RgbColor::Cyan.code_on(MicModel::Pd100x), 5);
        assert_eq!(RgbColor::from_code_on(MicModel::Pd100x, 0), RgbColor::Rainbow);
        assert_eq!(RgbColor::from_code_on(MicModel::Pd100x, 8), RgbColor::White);
        assert_eq!(RgbColor::White.code_on(MicModel::Pd200x), 0);
        assert_eq!(RgbColor::from_code_on(MicModel::Pd300x, 8), RgbColor::Rainbow);
    }

    #[test]
    fn models_by_product_id() {
        assert_eq!(MicModel::from_product_id(0x0104), MicModel::Pd200x);
        assert_eq!(MicModel::from_product_id(0x0411), MicModel::Pd200w);
        assert_eq!(MicModel::from_product_id(0x040E), MicModel::Pd200w);
        assert_eq!(MicModel::from_product_id(0x0008), MicModel::Pd300x);
        assert_eq!(MicModel::from_product_id(0x0108), MicModel::Pd100x);
        assert_eq!(MicModel::from_product_id(0x010C), MicModel::Pd100x);
    }

    #[test]
    fn filter_codes_round_trip() {
        for f in [
            FilterType::Peaking,
            FilterType::LowPass,
            FilterType::HighPass,
            FilterType::LowShelf,
            FilterType::HighShelf,
        ] {
            assert_eq!(FilterType::from_code(f.code()), f);
        }
    }

    #[test]
    fn settings_read_with_missing_fields() {
        let s: Settings = serde_json::from_str(r#"{"boostDb": 14.6}"#).unwrap();
        assert_eq!(s.boost_db, 14.6);
        assert!(!s.restore_on_connect);
        assert_eq!(s.tone, None);
    }
}
