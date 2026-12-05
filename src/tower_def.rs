use bevy::prelude::*;

#[derive(Clone)]
pub struct TowerDef {
    pub name: &'static str,
    pub gold: i32,
    pub dmg_min: f32,
    pub dmg_max: f32,
    pub range: f32,
    pub interval: f32,
    pub splash: f32,
    pub slow_per: f32,
    pub slow_max: f32,
    pub push_chance: f32,
    pub push_dist: f32,
    pub dot_dps: f32,
    pub dot_dur: f32,
    pub chain: u32,
    pub color: Color,
}

pub fn get_tower_def(kind: u8, level: u32) -> TowerDef {
    let mut def = base_tower_def(kind);
    let special = crate::constants::is_special_tower(kind);
    let level = level.clamp(1, crate::constants::tower_rank_cap(kind));
    let rank = level as usize - 1;
    // nasobky ranku (stat-sheet): aplikuji se na zaklad R1, ne postupne na predchozi rank
    let (damage_mul, interval_mul, range_mul) = if special {
        (
            [1.0, 1.65, 2.50][rank],
            [1.0, 0.92, 0.84][rank],
            [1.0, 1.08, 1.16][rank],
        )
    } else {
        (
            [1.0, 1.35, 1.80, 2.35, 3.05, 3.90, 5.00][rank],
            [1.0, 0.96, 0.92, 0.88, 0.84, 0.80, 0.75][rank],
            [1.0, 1.06, 1.12, 1.18, 1.24, 1.30, 1.36][rank], // kazdy rank trochu zvetsi dosah
        )
    };

    def.dmg_min *= damage_mul;
    def.dmg_max *= damage_mul;
    def.dot_dps *= damage_mul;
    def.interval *= interval_mul;
    def.range *= range_mul * crate::constants::tower_range_scale();
    def.splash *= crate::constants::tower_range_scale();
    if kind == crate::special::TESLA {
        def.chain = if level >= 7 { 4 } else { 2 }; // + prvni zasah = 3 cile, na R7 5 cilu (GDD 7)
    } else if kind == crate::special::KAKTUS && level >= 7 {
        def.dot_dps = 10.0;
    } else if kind == crate::special::PEPA && level >= 7 {
        def.chain = 2;
    }
    def
}

fn base_tower_def(kind: u8) -> TowerDef {
    let cell = crate::constants::CELL;
    let make = |name, gold, damage, interval, range, splash, slow, dot_dps, dot_dur, chain, color| {
        TowerDef {
            name,
            gold,
            dmg_min: damage,
            dmg_max: damage,
            range: range * cell,
            interval,
            splash: splash * cell,
            slow_per: slow,
            slow_max: slow,
            push_chance: 0.0,
            push_dist: 0.0,
            dot_dps,
            dot_dur,
            chain,
            color,
        }
    };

    use Color as C;
    // staty R1 podle stat-sheetu (navrh k testovani): cena, damage, interval utoku (s), dosah a splash v polickach
    match kind {
        1 => make("Packet Bomb", 60, 18.0, 1.20, 2.00, 0.4, 0.0, 0.0, 0.0, 0, C::srgb(0.9, 0.6, 0.2)),
        2 => make("Cooked", 40, 4.0, 0.25, 1.50, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.9, 0.3, 0.55)),
        3 => make("Caps Lock", 60, 12.0, 0.80, 1.75, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.7, 0.45, 0.25)),
        4 => make("Guest Wi-Fi", 60, 7.0, 0.70, 2.00, 0.0, 0.12, 0.0, 0.0, 0, C::srgb(0.2, 0.8, 0.9)),
        5 => make("Needle Firewall", 60, 11.0, 0.70, 1.75, 0.0, 0.0, 2.0, 3.0, 0, C::srgb(0.2, 0.7, 0.25)),
        6 => make("CPU Without Thermal Paste", 80, 12.0, 1.10, 1.75, 0.0, 0.0, 8.0, 3.0, 0, C::srgb(1.0, 0.35, 0.1)),
        // rychla, ale jen na kratkou vzdalenost; +10 % attack speed za kazdy dalsi Glitch Injector v dosahu (2+ = i +10 % dosahu)
        7 => make("Glitch Injector", 60, 5.0, 0.30, 1.20, 0.0, 0.0, 2.0, 4.0, 0, C::srgb(0.1, 0.85, 0.95)),
        // plosny mraz: splash + trvale zmrazi cil (zadne zpomaleni); kazda dalsi strela si vezme dalsiho neoznaceneho
        8 => make("Loading: 99%", 80, 8.0, 0.95, 2.00, 0.85, 0.0, 0.0, 0.0, 0, C::srgb(0.3, 0.7, 1.0)),
        9 => make("Chain Mail", 80, 13.0, 1.00, 2.00, 0.0, 0.0, 0.0, 0.0, 2, C::srgb(0.95, 0.85, 0.2)),
        10 => make("Aimbot.exe", 100, 42.0, 1.80, 3.25, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.4, 0.5, 0.95)),
        11 => make("ZIP Bomb", 100, 38.0, 2.00, 2.50, 0.65, 0.0, 0.0, 0.0, 0, C::srgb(0.55, 0.4, 0.25)),
        12 => {
            let mut def = make("Bass Boost 200%", 80, 10.0, 0.85, 1.75, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.8, 0.3, 0.9));
            def.push_chance = 1.0;
            def.push_dist = cell * 0.7;
            def
        }
        13 => make("Ctrl+Z", 80, 9.0, 1.00, 1.75, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.65, 0.4, 0.2)),
        15 => make("Cancel Premium", 100, 10.0, 1.00, 2.00, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.55, 0.45, 0.9)),
        16 => make("Alt+F4", 240, 45.0, 1.50, 2.00, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.9, 0.2, 0.2)),
        17 => make("Skill issue.", 200, 32.0, 1.20, 2.00, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.7, 0.2, 0.55)),
        18 => make("Log In Again", 240, 12.0, 1.25, 2.00, 0.0, 0.6, 0.0, 0.0, 0, C::srgb(0.2, 0.55, 0.2)),
        19 => make("RGB Boosts FPS", 200, 14.0, 0.90, 1.75, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.9, 0.45, 0.2)),
        20 => make("Browser Miner", 160, 6.0, 1.10, 1.50, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.9, 0.8, 0.2)),
        21 => make("Desync", 200, 16.0, 1.00, 2.00, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.65, 0.8, 0.3)),
        22 => make("Script Kiddie", 200, 18.0, 0.85, 2.25, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.2, 0.9, 0.8)),
        23 => make("Mod on a Power Trip", 200, 15.0, 0.95, 2.25, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.95, 0.55, 0.7)),
        24 => make("Return to Sender", 240, 16.0, 1.30, 2.25, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.25, 0.15, 0.4)),
        25 => make("sudo ban", 240, 24.0, 0.90, 2.00, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.7, 0.7, 0.75)),
        _ => make("Unknown", 999, 1.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0, C::srgb(0.5, 0.5, 0.5)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_matches_the_stat_sheet() {
        let expected = [
            ("PACKET BOMB", 60, 18.0, 1.20, 2.00),
            ("COOKED", 40, 4.0, 0.25, 1.50),
            ("CAPS LOCK", 60, 12.0, 0.80, 1.75),
            ("GUEST WI-FI", 60, 7.0, 0.70, 2.00),
            ("NEEDLE FIREWALL", 60, 11.0, 0.70, 1.75),
            ("CPU WITHOUT THERMAL PASTE", 80, 12.0, 1.10, 1.75),
            ("GLITCH INJECTOR", 60, 5.0, 0.30, 1.20),
            ("LOADING: 99%", 80, 8.0, 0.95, 2.00),
            ("CHAIN MAIL", 80, 13.0, 1.00, 2.00),
            ("AIMBOT.EXE", 100, 42.0, 1.80, 3.25),
            ("ZIP BOMB", 100, 38.0, 2.00, 2.50),
            ("BASS BOOST 200%", 80, 10.0, 0.85, 1.75),
            ("CTRL+Z", 80, 9.0, 1.00, 1.75),
            ("CANCEL PREMIUM", 100, 10.0, 1.00, 2.00),
            ("ALT+F4", 240, 45.0, 1.50, 2.00),
            ("SKILL ISSUE.", 200, 32.0, 1.20, 2.00),
            ("LOG IN AGAIN", 240, 12.0, 1.25, 2.00),
            ("RGB BOOSTS FPS", 200, 14.0, 0.90, 1.75),
            ("BROWSER MINER", 160, 6.0, 1.10, 1.50),
            ("DESYNC", 200, 16.0, 1.00, 2.00),
            ("SCRIPT KIDDIE", 200, 18.0, 0.85, 2.25),
            ("MOD ON A POWER TRIP", 200, 15.0, 0.95, 2.25),
            ("RETURN TO SENDER", 240, 16.0, 1.30, 2.25),
            ("SUDO BAN", 240, 24.0, 0.90, 2.00),
        ];
        assert_eq!(crate::constants::ALL_TOWERS.len(), expected.len());
        for ((kind, actual), (name, cost, damage, interval, range_cells)) in
            crate::constants::ALL_TOWERS.iter().zip(expected)
        {
            assert_eq!(*actual, name);
            let def = get_tower_def(*kind, 1);
            assert_eq!(*actual, def.name.to_uppercase());
            assert_eq!(def.gold, cost);
            assert!((def.dmg_min - damage).abs() < 0.001);
            assert!((def.interval - interval).abs() < 0.001);
            assert!((def.range - range_cells * crate::constants::CELL * crate::constants::tower_range_scale()).abs() < 0.001);
        }
    }

    #[test]
    fn basic_upgrades_use_the_design_damage_and_interval_multipliers() {
        let base = get_tower_def(1, 1);
        let upgraded = get_tower_def(1, 2);

        assert!((upgraded.dmg_min - base.dmg_min * 1.35).abs() < 0.001);
        assert!((upgraded.dmg_max - base.dmg_max * 1.35).abs() < 0.001);
        assert!((upgraded.interval - base.interval * 0.96).abs() < 0.001);
        assert!((upgraded.range - base.range * 1.06).abs() < 0.001); // upgrade trochu zvetsi i dosah
    }

    #[test]
    fn rank_seven_uses_the_design_damage_multiplier() {
        let base = get_tower_def(1, 1);
        let upgraded = get_tower_def(1, 7);

        assert!((upgraded.dmg_min - base.dmg_min * 5.00).abs() < 0.001);
        assert!((upgraded.dmg_max - base.dmg_max * 5.00).abs() < 0.001);
        assert!((upgraded.interval - base.interval * 0.75).abs() < 0.001);
    }

    #[test]
    fn packet_bomb_rank_seven_matches_the_sheet_example() {
        let d = get_tower_def(crate::special::BRAMBOROMET, 7);
        assert!((d.dmg_min - 90.0).abs() < 0.001);
        assert!((d.interval - 0.90).abs() < 0.001);
        assert!((d.range - 2.72 * crate::constants::CELL).abs() < 0.01);
    }

    #[test]
    fn rank_seven_tesla_chains_to_five_targets_and_kaktus_bleeds_for_ten_dps() {
        assert_eq!(get_tower_def(crate::special::TESLA, 7).chain, 4);
        assert!((get_tower_def(crate::special::KAKTUS, 7).dot_dps - 10.0).abs() < 0.001);
    }
}
