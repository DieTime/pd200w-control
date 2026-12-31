//! Which register holds which setting on which model. The PD200X map is the one the protocol was
//! captured from (pd200x `src/protocol.rs`); the PD100X follows it (USB capture of MAONO Link, #25).
//! The PD300X answers every query but keeps its settings elsewhere: its map comes from read-only
//! register sweeps before and after using the knob and tap-to-mute (#28), and every setting not
//! mapped there yet is `None`, so it is neither shown nor written.

use serde::Serialize;

use crate::model::MicModel;
use crate::protocol::reg;

/// A setting, or a group of registers that belong together (an EQ band, the ring light).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Mute,
    Gain,
    Monitor,
    MonitorMode,
    Headphone,
    NoiseCancellation,
    Eq,
    Compressor,
    Limiter,
    Reverb,
    Lighting,
    LightingEffect,
    LightingLinkage,
    Level,
}

/// Registers of the PD200W (USB 352f:0411 and 2.4 GHz wireless RX 352f:040e).
pub mod pd200w {
    /// USB Product ID reported by the firmware: 0x0411 on USB, 0x040E on 2.4 GHz RX.
    pub const PRODUCT_ID: u16 = 0x0017;
    /// Battery charge percentage (0–100).
    pub const BATTERY: u16 = 0x0042;
    /// Live level, pushed ~10 times a second as 0–60 dB above −60 dBFS (low byte on USB, both bytes on RX).
    pub const LEVEL: u16 = 0x0044;
    /// 0 = not charging, 1 = actively charging (works over both USB and 2.4 GHz RX).
    pub const CHARGING: u16 = 0x0049;
    /// Active scene / custom EQ slot (0x0000 Original, 0x0001+ Custom, bit 0x8000 commits slot).
    pub const SCENE: u16 = 0x2022;
    /// Custom slot id used when writing EQ bands.
    pub const CUSTOM_SCENE: u16 = 0x0001;
    /// High bit set on [`SCENE`] to activate/commit a scene or custom EQ slot.
    pub const SCENE_COMMIT: u16 = 0x8000;
    /// Seven EQ bands, five registers each: 0x2023..=0x2045 (5 parametric + HPF + LPF).
    pub const EQ_BASE: u16 = 0x2023;
    /// 0 = live, 1 = muted.
    pub const MUTE: u16 = 0x207D;
    /// 0–20 hardware gain steps.
    pub const GAIN: u16 = 0x207E;
    /// 0–20 headphone volume steps.
    pub const HEADPHONE_VOLUME: u16 = 0x207F;
    /// 0 = off, 1 = on.
    pub const REVERB_ENABLE: u16 = 0x2082;
    /// 0–9 firmware reverb depth (1–10 in the UI).
    pub const REVERB_LEVEL: u16 = 0x2083;
    /// 0 = off, 1 = on.
    pub const NC_ENABLE: u16 = 0x2084;
    /// 0 = slight, 1 = moderate, 2 = aggressive.
    pub const NC_LEVEL: u16 = 0x2085;
    /// 0 = off, 1 = on.
    pub const RGB_ENABLE: u16 = 0x2089;
    /// 0–20 brightness steps.
    pub const RGB_BRIGHTNESS: u16 = 0x208A;
    /// 0 = fixed colour, 1 = rainbow loop, 2 = breathing.
    pub const RGB_EFFECT: u16 = 0x208B;
    /// 0–7: white, red, orange, yellow, green, cyan, blue, purple.
    pub const RGB_COLOR: u16 = 0x208C;
    /// Bitmask: base bit 0x4, mic bit 0x1, computer audio bit 0x2 (6 = PC only, 7 = mic + PC).
    pub const MONITOR: u16 = 0x20AF;
}

/// Registers of the PD300X, from the sweeps in #28.
pub mod pd300x {
    /// 0 = live, 1 = muted (tap-to-mute).
    pub const MUTE: u16 = 0x2025;
    /// 0–100, the knob in gain mode.
    pub const GAIN: u16 = 0x2026;
    /// The live level as a linear amplitude, 0–32767; answered when asked, never sent on its own.
    pub const LEVEL: u16 = 0x2029;
    /// 0–100, the knob in headphone mode.
    pub const HEADPHONE_VOLUME: u16 = 0x202C;
}

/// The register of `setting` on `model`; the first one for a group. `None`: not known on this model.
pub fn register(model: MicModel, setting: Setting) -> Option<u16> {
    match model {
        MicModel::Pd200x | MicModel::Pd100x => match setting {
            Setting::Mute => Some(reg::MUTE),
            Setting::Gain => Some(reg::GAIN),
            Setting::Monitor => Some(reg::MONITOR),
            Setting::Headphone => Some(reg::HEADPHONE_VOLUME),
            Setting::NoiseCancellation => Some(reg::NC_ENABLE),
            Setting::Eq => Some(reg::EQ_BASE),
            Setting::Compressor => Some(reg::COMPRESSOR_ENABLE),
            Setting::Limiter => Some(reg::LIMITER_ENABLE),
            Setting::Lighting => Some(reg::RGB_ENABLE),
            Setting::LightingLinkage => Some(reg::LIGHTING_LINKAGE),
            Setting::Level => Some(reg::LEVEL),
            Setting::MonitorMode | Setting::LightingEffect | Setting::Reverb => None,
        },
        MicModel::Pd200w => match setting {
            Setting::Mute => Some(pd200w::MUTE),
            Setting::Gain => Some(pd200w::GAIN),
            Setting::Monitor | Setting::MonitorMode => Some(pd200w::MONITOR),
            Setting::Headphone => Some(pd200w::HEADPHONE_VOLUME),
            Setting::NoiseCancellation => Some(pd200w::NC_ENABLE),
            Setting::Eq => Some(pd200w::EQ_BASE),
            Setting::Reverb => Some(pd200w::REVERB_ENABLE),
            Setting::Lighting => Some(pd200w::RGB_ENABLE),
            Setting::LightingEffect => Some(pd200w::RGB_EFFECT),
            Setting::Level => Some(pd200w::LEVEL),
            // Official MAONO Link for PD200W has no compressor, limiter or RGB mute linkage.
            Setting::Compressor | Setting::Limiter | Setting::LightingLinkage => None,
        },
        MicModel::Pd300x => match setting {
            Setting::Mute => Some(pd300x::MUTE),
            Setting::Gain => Some(pd300x::GAIN),
            Setting::Headphone => Some(pd300x::HEADPHONE_VOLUME),
            Setting::Level => Some(pd300x::LEVEL),
            // No monitoring switch was found on the knob; noise cancellation, compressor and
            // limiter are not mapped; the EQ looks like computed biquad coefficients from 0x2098 on.
            // The light registers read 0 and no write was tried.
            _ => None,
        },
    }
}

pub fn supports(model: MicModel, setting: Setting) -> bool {
    register(model, setting).is_some()
}

/// How the model reports its level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelReport {
    /// Sent on its own about 18 times a second, as `2000 + dB × 10` (PD200X, PD100X).
    Pushed { register: u16 },
    /// Sent on its own about 10 times a second, as 0–60 dB above −60 dBFS (PD200W).
    PushedPd200w { register: u16 },
    /// Only answered when asked, as a linear amplitude 0–32767 (PD300X).
    Polled { register: u16 },
}

pub fn level_report(model: MicModel) -> LevelReport {
    match model {
        MicModel::Pd200w => LevelReport::PushedPd200w { register: pd200w::LEVEL },
        MicModel::Pd300x => LevelReport::Polled { register: pd300x::LEVEL },
        MicModel::Pd200x | MicModel::Pd100x => LevelReport::Pushed { register: reg::LEVEL },
    }
}

/// What the app shows for the plugged-in model; a control whose flag is `false` is not known on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Features {
    pub mute: bool,
    pub gain: bool,
    pub monitor: bool,
    /// Independent mic / computer headphone routing (PD200W).
    pub monitor_modes: bool,
    pub headphone: bool,
    pub noise_cancellation: bool,
    /// Three discrete noise cancellation levels instead of a 0–40 slider (PD200W).
    pub discrete_nc: bool,
    pub eq: bool,
    /// Compressor and limiter.
    pub dynamics: bool,
    /// Onboard reverb (PD200W).
    pub reverb: bool,
    pub lighting: bool,
    /// Multiple RGB effects such as breathing (PD200W).
    pub lighting_effects: bool,
    pub lighting_linkage: bool,
}

impl Features {
    pub fn of(model: MicModel) -> Features {
        let has = |s| supports(model, s);
        Features {
            mute: has(Setting::Mute),
            gain: has(Setting::Gain),
            monitor: has(Setting::Monitor),
            monitor_modes: has(Setting::MonitorMode),
            headphone: has(Setting::Headphone),
            noise_cancellation: has(Setting::NoiseCancellation),
            discrete_nc: model == MicModel::Pd200w,
            eq: has(Setting::Eq),
            dynamics: has(Setting::Compressor) && has(Setting::Limiter),
            reverb: has(Setting::Reverb),
            lighting: has(Setting::Lighting),
            lighting_effects: has(Setting::LightingEffect),
            lighting_linkage: has(Setting::LightingLinkage),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pd200x_and_pd100x_share_the_captured_map() {
        for model in [MicModel::Pd200x, MicModel::Pd100x] {
            assert_eq!(register(model, Setting::Mute), Some(0x2022));
            assert_eq!(register(model, Setting::Gain), Some(0x2023));
            assert_eq!(register(model, Setting::Headphone), Some(0x2030));
            assert_eq!(level_report(model), LevelReport::Pushed { register: 0x2034 });
            assert!(Features::of(model).eq);
        }
    }

    #[test]
    fn the_pd200w_has_live_eq_reverb_and_lighting_but_no_dynamics() {
        let m = MicModel::Pd200w;
        assert_eq!(register(m, Setting::Mute), Some(pd200w::MUTE));
        assert_eq!(register(m, Setting::Gain), Some(pd200w::GAIN));
        assert_eq!(register(m, Setting::Headphone), Some(pd200w::HEADPHONE_VOLUME));
        assert_eq!(register(m, Setting::Monitor), Some(pd200w::MONITOR));
        assert_eq!(register(m, Setting::NoiseCancellation), Some(pd200w::NC_ENABLE));
        assert_eq!(register(m, Setting::Eq), Some(pd200w::EQ_BASE));
        assert_eq!(register(m, Setting::Reverb), Some(pd200w::REVERB_ENABLE));
        assert_eq!(register(m, Setting::Lighting), Some(pd200w::RGB_ENABLE));
        assert_eq!(level_report(m), LevelReport::PushedPd200w { register: pd200w::LEVEL });
        let f = Features::of(m);
        assert!(f.mute && f.gain && f.monitor && f.headphone && f.noise_cancellation && f.lighting);
        assert!(f.eq && f.reverb);
        assert!(!f.dynamics && !f.lighting_linkage);
    }

    #[test]
    fn the_pd300x_has_only_what_its_sweeps_showed() {
        let m = MicModel::Pd300x;
        assert_eq!(register(m, Setting::Mute), Some(0x2025));
        assert_eq!(register(m, Setting::Gain), Some(0x2026));
        assert_eq!(register(m, Setting::Headphone), Some(0x202C));
        assert_eq!(level_report(m), LevelReport::Polled { register: 0x2029 });
        let f = Features::of(m);
        assert!(f.mute && f.gain && f.headphone);
        assert!(!f.monitor && !f.noise_cancellation && !f.eq && !f.dynamics && !f.lighting);
    }
}
