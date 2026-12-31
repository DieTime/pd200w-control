//! The eight EQ presets of the MAONO Link app, from USB captures by pd200x
//! (advnpzn, `src/presets.rs`, MIT). Bands 1–5, then HPF and LPF.

use crate::model::{EqBand, FilterType, Reverb, Settings, EQ_BANDS};

const fn band(enabled: bool, filter: FilterType, frequency: u16, gain_db: f32, q: f32) -> EqBand {
    EqBand { enabled, filter, frequency, gain_db, q }
}

use FilterType::{HighPass as Hp, HighShelf as Hs, LowPass as Lp, LowShelf as Ls, Peaking as Pk};

pub type PresetEq = [EqBand; EQ_BANDS];

pub const FLAT: PresetEq = [
    band(false, Pk, 3000, 3.0, 1.39),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 5000, 0.0, 1.0),
    band(false, Hp, 108, 0.0, 0.69),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const LOW_CUT: PresetEq = [
    band(false, Pk, 3000, 3.0, 1.39),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 5000, 0.0, 1.0),
    band(true, Hp, 108, 0.0, 0.69),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const MID_BOOST: PresetEq = [
    band(true, Pk, 3000, 3.0, 1.39),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 5000, 0.0, 1.0),
    band(false, Hp, 108, 0.0, 0.69),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const LOW_CUT_MID_BOOST: PresetEq = [
    band(true, Pk, 3000, 3.0, 1.39),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 1000, 0.0, 0.69),
    band(false, Pk, 5000, 0.0, 1.0),
    band(true, Hp, 108, 0.0, 0.69),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const BRIGHT: PresetEq = [
    band(true, Ls, 200, -5.0, 0.8),
    band(true, Pk, 366, -2.0, 0.5),
    band(true, Pk, 1000, 0.0, 1.0),
    band(true, Pk, 5000, 0.0, 1.0),
    band(true, Pk, 10000, 3.0, 0.5),
    band(true, Hp, 110, 0.0, 1.0),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const NATURAL: PresetEq = [
    band(true, Pk, 120, -3.0, 1.5),
    band(true, Pk, 500, 0.0, 1.0),
    band(true, Pk, 1320, 2.5, 1.0),
    band(true, Pk, 4310, 2.0, 1.5),
    band(true, Pk, 5000, 0.0, 1.0),
    band(true, Hp, 80, 0.0, 1.0),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const CLASSIC: PresetEq = [
    band(true, Pk, 400, -8.0, 3.0),
    band(true, Pk, 250, -3.0, 1.5),
    band(true, Pk, 1300, 2.5, 0.69),
    band(true, Pk, 10000, 0.0, 1.0),
    band(true, Pk, 5000, 0.0, 1.0),
    band(true, Hp, 50, 0.0, 1.0),
    band(false, Lp, 22000, 0.0, 1.0),
];

pub const DEEP: PresetEq = [
    band(true, Pk, 110, 3.0, 0.5),
    band(true, Pk, 500, 0.0, 1.0),
    band(true, Pk, 1000, 0.0, 1.0),
    band(true, Pk, 2000, 0.0, 1.0),
    band(true, Pk, 5000, 0.0, 1.0),
    band(false, Hp, 10, 0.0, 1.0),
    band(true, Lp, 7000, 0.0, 1.0),
];

/// Every preset with its id; the app shows translated names for the ids.
pub const ALL: [(&str, &PresetEq); 8] = [
    ("flat", &FLAT),
    ("low_cut", &LOW_CUT),
    ("mid_boost", &MID_BOOST),
    ("low_cut_mid_boost", &LOW_CUT_MID_BOOST),
    ("bright", &BRIGHT),
    ("natural", &NATURAL),
    ("classic", &CLASSIC),
    ("deep", &DEEP),
];

/// Native PD200W scene presets, captured from MAONO Link (`scenes - all.pcapng`).
pub const PD200W_ORIGINAL: PresetEq = [
    band(true, Pk, 125, 0.0, 1.0),
    band(true, Pk, 250, 0.0, 1.0),
    band(true, Pk, 500, 0.0, 1.0),
    band(true, Pk, 1000, 0.0, 1.0),
    band(true, Pk, 2000, 0.0, 1.0),
    band(true, Hp, 20, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_PODCAST_1: PresetEq = [
    band(true, Pk, 100, 2.5, 0.7),
    band(true, Pk, 300, -4.1, 2.0),
    band(true, Pk, 1100, 0.0, 0.7),
    band(true, Pk, 4880, -3.0, 5.0),
    band(true, Hs, 10000, 0.0, 0.7),
    band(true, Hp, 20, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_PODCAST_2: PresetEq = [
    band(true, Pk, 110, 3.5, 0.7),
    band(true, Pk, 210, -2.5, 1.5),
    band(true, Pk, 546, -3.0, 1.5),
    band(true, Pk, 5170, -3.0, 5.0),
    band(true, Hs, 8000, -3.0, 0.7),
    band(true, Hp, 20, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_GAME_1: PresetEq = [
    band(true, Ls, 60, -4.5, 0.5),
    band(true, Pk, 117, -3.0, 1.5),
    band(true, Pk, 900, 3.0, 0.5),
    band(true, Pk, 5370, 0.0, 1.0),
    band(true, Hs, 10000, -7.1, 0.7),
    band(true, Hp, 20, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_GAME_2: PresetEq = [
    band(true, Ls, 70, -12.0, 0.7),
    band(true, Pk, 500, 0.0, 1.0),
    band(true, Pk, 1200, 2.0, 0.7),
    band(true, Pk, 5009, 0.0, 3.0),
    band(true, Pk, 9880, -5.0, 5.0),
    band(true, Hp, 20, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_SING_POP: PresetEq = [
    band(true, Pk, 199, -3.1, 1.0),
    band(true, Pk, 500, 0.0, 1.0),
    band(true, Pk, 1000, 0.0, 1.0),
    band(true, Pk, 7010, -3.0, 8.0),
    band(true, Hs, 11000, 1.5, 0.7),
    band(true, Hp, 63, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_SING_FOLK: PresetEq = [
    band(true, Pk, 171, -2.0, 1.0),
    band(true, Pk, 3150, -2.0, 5.0),
    band(true, Pk, 500, 3.0, 0.5),
    band(true, Pk, 5700, -4.4, 5.0),
    band(true, Hs, 8810, -3.0, 0.5),
    band(true, Hp, 40, 0.0, 1.0),
    band(true, Lp, 20000, 0.0, 1.0),
];

pub const PD200W_ALL: [(&str, &PresetEq); 7] = [
    ("pd200w_original", &PD200W_ORIGINAL),
    ("pd200w_podcast_1", &PD200W_PODCAST_1),
    ("pd200w_podcast_2", &PD200W_PODCAST_2),
    ("pd200w_game_1", &PD200W_GAME_1),
    ("pd200w_game_2", &PD200W_GAME_2),
    ("pd200w_sing_pop", &PD200W_SING_POP),
    ("pd200w_sing_folk", &PD200W_SING_FOLK),
];

/// Native reverb setting for a PD200W preset, `None` for non-PD200W presets.
pub fn pd200w_reverb(id: &str) -> Option<Reverb> {
    match id {
        "pd200w_sing_pop" => Some(Reverb { enabled: true, level: 6 }),
        "pd200w_sing_folk" => Some(Reverb { enabled: true, level: 2 }),
        "pd200w_original" | "pd200w_podcast_1" | "pd200w_podcast_2" | "pd200w_game_1" | "pd200w_game_2" => {
            Some(Reverb { enabled: false, level: 1 })
        }
        _ => None,
    }
}

pub fn find(id: &str) -> Option<&'static PresetEq> {
    ALL.iter().chain(PD200W_ALL.iter()).find(|(i, _)| *i == id).map(|(_, eq)| *eq)
}

/// Two EQs sound the same: disabled bands do not count, values match within rounding.
pub fn same_eq(a: &[EqBand], b: &[EqBand]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.enabled == y.enabled
                && (!x.enabled
                    || (x.filter == y.filter
                        && x.frequency == y.frequency
                        && (x.gain_db - y.gain_db).abs() < 0.05
                        && (x.q - y.q).abs() < 0.011))
        })
}

/// Which preset or own profile an EQ read from the device is, if any. When
/// two sound the same, the one chosen last (`settings.tone.source`) wins.
pub fn detect(eq: &[EqBand], settings: &Settings) -> Option<String> {
    let saved = settings.tone.as_ref().and_then(|t| t.source.clone());
    let own = settings.profiles.iter().map(|p| (p.id.clone(), p.eq.clone()));
    let builtin = ALL.iter().chain(PD200W_ALL.iter()).map(|(id, eq)| ((*id).to_string(), eq.to_vec()));
    let mut candidates: Vec<(String, Vec<EqBand>)> = own.chain(builtin).collect();
    candidates.sort_by_key(|(id, _)| Some(id) != saved.as_ref());
    candidates.into_iter().find(|(_, c)| same_eq(eq, c)).map(|(id, _)| id)
}

/// An id from the name that is neither `taken` nor a preset's: `podcast`, `podcast-2`, …
pub fn unique_id(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if base.is_empty() || find(&base).is_some() { format!("profile-{base}") } else { base };
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|id| !taken(id)).expect("some number is free")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{HPF_INDEX, LPF_INDEX};

    #[test]
    fn ids_from_names() {
        assert_eq!(unique_id("Podcast (eigen)", |_| false), "podcast-eigen");
        assert_eq!(unique_id("Podcast", |id| id == "podcast"), "podcast-2");
        assert_eq!(unique_id("Natural", |_| false), "profile-natural");
        assert_eq!(unique_id("!!!", |_| false), "profile-");
    }

    #[test]
    fn every_preset_keeps_band_order() {
        for (id, eq) in ALL.iter().chain(PD200W_ALL.iter()) {
            assert_eq!(eq[HPF_INDEX].filter, FilterType::HighPass, "{id}");
            assert_eq!(eq[LPF_INDEX].filter, FilterType::LowPass, "{id}");
        }
    }

    #[test]
    fn detects_presets_and_profiles() {
        use crate::model::Profile;
        let s = Settings::default();
        assert_eq!(detect(&NATURAL, &s).as_deref(), Some("natural"));
        // Factory state: every band off at other frequencies – sounds like "flat"
        let mut factory = FLAT.to_vec();
        factory[0].frequency = 63;
        assert_eq!(detect(&factory, &s).as_deref(), Some("flat"));
        let mut custom = NATURAL.to_vec();
        custom[2].gain_db = 5.0;
        assert_eq!(detect(&custom, &s), None);
        let own = Settings {
            profiles: vec![Profile { id: "talk".into(), name: "Talk".into(), eq: custom.clone() }],
            ..Settings::default()
        };
        assert_eq!(detect(&custom, &own).as_deref(), Some("talk"));
    }

    #[test]
    fn find_by_id() {
        assert_eq!(find("natural"), Some(&NATURAL));
        assert_eq!(find("nope"), None);
    }
}
