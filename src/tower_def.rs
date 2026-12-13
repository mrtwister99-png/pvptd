// VEZE PODLE NAVRHU "Toner Defence" (verze 1, 2026-12-06): 5 frakci po 6 Basic vezich + 5 globalnich Special budov.
// Hrac si do balicku vezme 4 Basic typy (z libovolnych frakci) a 2 Special. Basic vez ma 7 ranku, Special 3.
// Vsechny staty R1 jsou v tabulce nize; ranky se vzdy pocitaji z R1 (ne z predchoziho zaokrouhleneho ranku).
use bevy::prelude::*;

// koho vez strili, kdyz ma v dosahu vic creepu
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TargetMode {
    #[default]
    Nearest,   // nejblizsi creep
    Strongest, // nejvic aktualnich HP (bossove veze)
    Weakest,   // nejmene aktualnich HP (doraz)
    Unslowed,  // prvni (nejblize cili) creep, ktery jeste neni zpomaleny
    Undotted,  // prvni creep, na kterem jeste nehori DoT
}

// co podporna vez (power-up) dava nejblizsim utocnym vezim
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SupportStat {
    #[default]
    None,
    Rate,  // + attack speed
    Range, // + dosah
    Dmg,   // + damage
}

// schopnosti veze nad ramec zakladniho damage / rychlosti / dosahu; kopiruje se do veze i do strely
#[derive(Clone, Copy, Debug, Default)]
pub struct Extra {
    pub splash_pct: f32,     // vedlejsi cile splashe dostanou tolik z rany (primarni cil celou)
    pub splash_max: u32,     // nejvic tolik vedlejsich cilu
    pub slow_dur: f32,       // jak dlouho slow drzi (s)
    pub multishot: u32,      // soucasne vystreli i na tolik dalsich ruznych cilu v dosahu
    pub multishot_pct: f32,  // ...za tolik z rany
    pub boss_bonus: f32,     // + damage do bossu a mini-bossu
    pub focus_after: u32,    // zasahy do stejneho cile: od kolikateho plati bonus
    pub focus_bonus: f32,    // ...a jaky
    pub focus_cycle: bool,   // true = jen kazdy N-ty zasah (Trojan), false = kazdy od N-teho (This PC)
    pub high_hp_bonus: f32,  // + damage, kdyz ma cil nad 50 % max HP
    pub far_bonus: f32,      // + damage, kdyz je cil pri vystrelu ve vnejsi polovine dosahu
    pub mark: f32,           // zasazeny cil dostava o tolik vic primeho damage od vezi (2 s)
    pub regen_cut: f32,      // DoT snizi regeneraci cile o tolik
    pub dot_spread: f32,     // polovicni DoT i na 1 souseda do tolika px
    pub target: TargetMode,
    pub support: SupportStat,
    pub support_pct: f32,    // kolik power-up dava (uz vynasobene rankem)
    pub support_count: u32,  // kolika nejblizsim utocnym vezim
}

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
    pub dot_dps: f32,
    pub dot_dur: f32,
    pub chain: u32,
    pub chain_radius: f32,
    pub chain_falloff: f32,
    pub extra: Extra,
    pub color: Color,
}

// === FRAKCE ===
pub const FACTIONS: [&str; 5] = ["TROLLS", "PROGRAMS", "ANTIVIRUS", "VIRUSES", "HARDWARE"];
pub const TOWERS_PER_FACTION: u8 = 6;

// frakce Basic veze (0-4); Special veze frakci nemaji
pub fn faction_of(kind: u8) -> Option<usize> {
    if (1..=crate::constants::BASIC_TOWER_COUNT as u8).contains(&kind) { Some(((kind - 1) / TOWERS_PER_FACTION) as usize) } else { None }
}

// frakcni bonus: kolik ruznych Basic typu jedne frakce je v balicku -> + damage pro veze te frakce (vcetne DoT)
pub fn faction_bonus(types_in_deck: usize) -> f32 {
    match types_in_deck { 0 | 1 => 0.0, 2 => 0.02, 3 => 0.03, _ => 0.05 }
}

// frakcni bonus veze `kind` v balicku `deck` (pocitaji se typy v balicku, ne postavene veze)
pub fn deck_faction_bonus(deck: &[u8], kind: u8) -> f32 {
    let Some(f) = faction_of(kind) else { return 0.0; };
    let mut kinds: Vec<u8> = deck.iter().copied().filter(|&k| faction_of(k) == Some(f)).collect();
    kinds.sort_unstable();
    kinds.dedup();
    faction_bonus(kinds.len())
}

// === RANKY BASIC VEZI (nasobky vuci R1) ===
pub const RANK_DPS: [f32; 7] = [1.0, 1.904, 3.2125, 5.152, 7.781, 11.186, 15.6325];
pub const RANK_AS: [f32; 7] = [1.0, 1.12, 1.25, 1.40, 1.55, 1.70, 1.85];
pub const RANK_RANGE: [f32; 7] = [1.0, 1.04, 1.08, 1.12, 1.16, 1.20, 1.25];
// cena kroku na dalsi rank jako nasobek ceny R1 (R1->R2 ... R6->R7); celkem do R7 = 15x cena R1
pub const RANK_STEP_COST: [f32; 6] = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0];
// sila slowu a power-upu roste linearne z 1,00x na R1 na 1,25x na R7
pub fn effect_mul(rank: u32) -> f32 { 1.0 + 0.25 * (rank.clamp(1, 7) - 1) as f32 / 6.0 }

// === SPECIAL BUDOVY (globalni, nestrili, max 1 kopie od kazde) ===
pub const SPECIAL_BONUS: [f32; 3] = [0.04, 0.07, 0.10];
// Special se nekupuje za gold: stavba i kazdy rank stoji 1 diamant (special_slots.rs)
pub fn special_bonus(rank: u32) -> f32 {
    if rank == 0 { 0.0 } else { SPECIAL_BONUS[(rank.min(3) - 1) as usize] }
}

// barvy frakci: kazda vez frakce ma vlastni odstin (poradi [zaklad, boss, skupina, slow, DoT, power-up])
// Trolls modra, Programs cervena, Antivirus zluta, Viruses cerna (tmave sede, aby byly na poli videt), Hardware zelena
pub const FACTION_SHADES: [[(f32, f32, f32); 6]; 5] = [
    [(0.35, 0.55, 1.00), (0.10, 0.20, 0.70), (0.55, 0.80, 1.00), (0.20, 0.70, 0.95), (0.15, 0.35, 0.85), (0.45, 0.45, 0.95)],
    [(1.00, 0.35, 0.35), (0.65, 0.05, 0.10), (1.00, 0.55, 0.50), (0.90, 0.20, 0.40), (0.80, 0.15, 0.10), (0.95, 0.40, 0.55)],
    [(1.00, 0.90, 0.30), (0.80, 0.60, 0.05), (1.00, 0.95, 0.60), (0.95, 0.75, 0.20), (0.85, 0.80, 0.10), (1.00, 0.85, 0.45)],
    [(0.22, 0.22, 0.24), (0.06, 0.06, 0.07), (0.34, 0.34, 0.37), (0.16, 0.16, 0.20), (0.12, 0.10, 0.12), (0.28, 0.26, 0.30)],
    [(0.30, 0.85, 0.35), (0.05, 0.50, 0.15), (0.60, 0.95, 0.55), (0.25, 0.75, 0.55), (0.45, 0.70, 0.10), (0.15, 0.65, 0.30)],
];
pub fn faction_shade(faction: usize, slot: usize) -> Color {
    let (r, g, b) = FACTION_SHADES[faction.min(4)][slot.min(5)];
    Color::srgb(r, g, b)
}

// barva veze (strely, ctverecek) bez prepoctu ranku
pub fn tower_color(kind: u8) -> Color { base_tower_def(kind).color }

pub fn get_tower_def(kind: u8, level: u32) -> TowerDef {
    let mut def = base_tower_def(kind);
    if crate::constants::is_special_tower(kind) { return def; }
    let rank = level.clamp(1, crate::constants::MAX_TOWER_LEVEL) as usize - 1;
    let dmg_mul = RANK_DPS[rank] / RANK_AS[rank]; // damage na zasah = DPS / attack speed
    let fx = effect_mul(rank as u32 + 1);
    def.dmg_min *= dmg_mul;
    def.dmg_max *= dmg_mul;
    def.dot_dps *= dmg_mul; // tik DoT roste jako damage na zasah
    def.interval /= RANK_AS[rank];
    def.range *= RANK_RANGE[rank] * crate::constants::tower_range_scale();
    def.splash *= crate::constants::tower_range_scale();
    def.chain_radius *= crate::constants::tower_range_scale();
    def.extra.dot_spread *= crate::constants::tower_range_scale();
    def.slow_per = (def.slow_per * fx).min(crate::wave_def::SLOW_CAP);
    def.extra.support_pct *= fx;
    // slow veze trefi na R1 2 creepy, DoT veze 3; kazdy dalsi rank o 1 vic (kazdy dostane celou ranu i efekt).
    // Miri na prvni (nejblize cili), ktery efekt jeste nema.
    let extra_targets = if def.slow_per > 0.0 { Some((rank as u32 + 1, TargetMode::Unslowed)) }
        else if def.dot_dps > 0.0 { Some((rank as u32 + 2, TargetMode::Undotted)) }
        else { None };
    if let Some((more, mode)) = extra_targets {
        def.extra.multishot = more;
        def.extra.multishot_pct = 1.0;
        def.extra.target = mode;
    }
    def
}

fn base_tower_def(kind: u8) -> TowerDef {
    let cell = crate::constants::CELL;
    // (nazev, cena, damage, utoky/s, dosah v polickach, barva)
    let make = |name, gold, damage: f32, attacks: f32, range: f32, color| TowerDef {
        name,
        gold,
        dmg_min: damage,
        dmg_max: damage,
        range: range * cell,
        interval: 1.0 / attacks,
        splash: 0.0,
        slow_per: 0.0,
        dot_dps: 0.0,
        dot_dur: 0.0,
        chain: 0,
        chain_radius: 0.0,
        chain_falloff: 1.0,
        extra: Extra::default(),
        color,
    };
    let splash = |mut d: TowerDef, radius: f32, pct: f32, max: u32| { d.splash = radius * cell; d.extra.splash_pct = pct; d.extra.splash_max = max; d };
    let slow = |mut d: TowerDef, strength: f32, secs: f32| { d.slow_per = strength; d.extra.slow_dur = secs; d };
    let dot = |mut d: TowerDef, dps: f32, secs: f32| { d.dot_dps = dps; d.dot_dur = secs; d };
    let support = |mut d: TowerDef, stat, pct: f32, count: u32| { d.extra.support = stat; d.extra.support_pct = pct; d.extra.support_count = count; d };
    let target = |mut d: TowerDef, mode| { d.extra.target = mode; d };

    use crate::special::*;
    use Color as C;
    use SupportStat::*;
    use TargetMode::*;
    let mut d = match kind {
        // === TROLLS: levny zacatek, huste skupiny, soustredena palba ===
        CAPS_LOCK => make("Caps Lock", 50, 8.0, 1.60, 3.0, C::srgb(0.85, 0.85, 0.3)),
        BANHAMMER => {
            let mut d = target(make("Banhammer", 95, 42.0, 0.56, 3.3, C::srgb(0.75, 0.75, 0.8)), Strongest);
            d.extra.boss_bonus = 0.25;
            d
        }
        COPYPASTA => {
            let mut d = make("Copypasta", 85, 14.0, 0.90, 3.1, C::srgb(1.0, 0.65, 0.9));
            d.chain = 2;
            d.chain_radius = 1.3 * cell;
            d.chain_falloff = 0.65; // 65 % a pak ~40 % zakladni rany
            d
        }
        BAIT_POST => slow(make("Bait Post", 65, 6.0, 1.00, 3.4, C::srgb(0.3, 0.75, 0.95)), 0.24, 2.0),
        FLAMEWAR => dot(make("Flamewar", 70, 5.0, 1.00, 3.2, C::srgb(1.0, 0.4, 0.15)), 4.0, 3.0),
        HYPE_CHAT => support(make("Hype Chat", 80, 5.0, 1.20, 3.0, C::srgb(0.85, 0.35, 0.95)), Rate, 0.18, 1),

        // === PROGRAMS: pokryti cesty a dobry pomer ceny k vykonu ===
        DOCUMENT_TXT => make("Document.txt", 50, 10.0, 1.25, 3.3, C::srgb(0.9, 0.9, 0.95)),
        THIS_PC => {
            let mut d = make("This PC", 100, 25.0, 0.92, 3.6, C::srgb(0.35, 0.6, 0.95));
            d.extra.focus_after = 3;
            d.extra.focus_bonus = 0.25;
            d
        }
        RECYCLE_BIN => splash(make("Recycle Bin", 85, 18.0, 0.72, 3.0, C::srgb(0.55, 0.65, 0.6)), 1.7, 0.45, 3),
        HOURGLASS => slow(make("Hourglass", 70, 5.0, 0.85, 3.3, C::srgb(0.3, 0.7, 1.0)), 0.16, 2.0),
        PRINT_QUEUE => dot(make("Print Queue", 70, 4.0, 1.00, 3.4, C::srgb(0.95, 0.55, 0.25)), 5.0, 3.0),
        SHORTCUT_LNK => support(make("Shortcut.lnk", 75, 6.0, 1.00, 3.0, C::srgb(0.4, 0.85, 0.85)), Range, 0.12, 1),

        // === ANTIVIRUS: stabilni obrana a kontrola skupin ===
        QUICK_SCAN => make("Quick Scan", 55, 7.0, 1.90, 3.2, C::srgb(0.4, 0.9, 0.5)),
        DEEP_SCAN => {
            let mut d = make("Deep Scan", 100, 40.0, 0.60, 3.8, C::srgb(0.2, 0.6, 0.35));
            d.extra.high_hp_bonus = 0.20;
            d
        }
        DEFRAGMENTER => splash(make("Defragmenter", 90, 16.0, 0.85, 3.2, C::srgb(0.45, 0.75, 0.95)), 1.95, 0.50, 3),
        FIREWALL => slow(make("Firewall", 75, 6.0, 0.80, 3.1, C::srgb(0.95, 0.45, 0.2)), 0.18, 2.0),
        QUARANTINE => {
            let mut d = dot(make("Quarantine", 75, 6.0, 0.85, 3.4, C::srgb(0.75, 0.9, 0.3)), 5.0, 3.0);
            d.extra.regen_cut = 0.35;
            d
        }
        SECURITY_UPDATE => support(make("Security Update", 85, 5.0, 1.10, 3.0, C::srgb(0.3, 0.8, 0.7)), Dmg, 0.08, 2),

        // === VIRUSES: postupne poskozeni a soustredeni na oznaceny cil ===
        POP_UP => target(make("Pop-up", 50, 6.0, 2.10, 3.0, C::srgb(0.9, 0.3, 0.55)), Weakest),
        TROJAN => {
            let mut d = make("Trojan", 95, 21.0, 1.05, 3.4, C::srgb(0.6, 0.4, 0.25));
            d.extra.focus_after = 4;
            d.extra.focus_bonus = 0.80;
            d.extra.focus_cycle = true;
            d
        }
        DDOS_SWARM => {
            let mut d = make("DDoS Swarm", 90, 12.0, 1.10, 3.2, C::srgb(0.1, 0.85, 0.95));
            d.extra.multishot = 2;
            d.extra.multishot_pct = 0.65;
            d
        }
        LAG_SPIKE => slow(make("Lag Spike", 65, 5.0, 1.15, 3.3, C::srgb(0.6, 0.5, 1.0)), 0.32, 0.9),
        WORM => dot(make("Worm", 80, 4.0, 0.90, 3.2, C::srgb(0.5, 0.8, 0.3)), 5.0, 4.0),
        BACKDOOR => {
            let mut d = make("Backdoor", 85, 5.0, 1.00, 3.5, C::srgb(0.35, 0.3, 0.45));
            d.extra.mark = 0.08;
            d
        }

        // === HARDWARE: silne jednotlive veze, zalezi na umisteni ===
        GAMING_MOUSE => make("Gaming Mouse", 55, 9.0, 1.50, 3.1, C::srgb(0.85, 0.3, 0.3)),
        CRT_MONITOR => {
            let mut d = make("CRT Monitor", 100, 47.0, 0.50, 4.0, C::srgb(0.4, 0.5, 0.95));
            d.extra.far_bonus = 0.20;
            d
        }
        KEYBOARD => splash(make("Keyboard", 85, 15.0, 0.90, 3.0, C::srgb(0.7, 0.7, 0.7)), 1.5, 0.45, 3),
        COOLING_FAN => slow(make("Cooling Fan", 70, 4.0, 1.00, 3.0, C::srgb(0.6, 0.85, 1.0)), 0.15, 1.5),
        OVERHEATED_CPU => {
            let mut d = dot(make("Overheated CPU", 75, 5.0, 0.90, 3.0, C::srgb(1.0, 0.35, 0.1)), 5.0, 3.0);
            d.extra.dot_spread = 0.8 * cell;
            d
        }
        POWER_SUPPLY => support(make("Power Supply", 85, 5.0, 1.00, 2.8, C::srgb(0.95, 0.8, 0.2)), Dmg, 0.16, 1),

        // === SPECIAL: globalni budovy, nestrili ===
        ACCOUNTING_DAEMON => make("Accounting Daemon", 0, 0.0, 1.0, 0.0, C::srgb(0.95, 0.85, 0.3)),
        TONER_BOOSTER => make("Toner Booster", 0, 0.0, 1.0, 0.0, C::srgb(0.9, 0.3, 0.3)),
        NETWORK_REPEATER => make("Network Repeater", 0, 0.0, 1.0, 0.0, C::srgb(0.3, 0.8, 0.95)),
        CLOCK_GENERATOR => make("Clock Generator", 0, 0.0, 1.0, 0.0, C::srgb(0.6, 0.4, 0.95)),
        EXPRESS_ROUTER => make("Express Router", 0, 0.0, 1.0, 0.0, C::srgb(0.3, 0.9, 0.4)),
        _ => make("Unknown", 999, 1.0, 1.0, 2.0, C::srgb(0.5, 0.5, 0.5)),
    };
    if let Some(f) = faction_of(kind) { d.color = faction_shade(f, ((kind - 1) % TOWERS_PER_FACTION) as usize); }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::special::*;

    #[test]
    fn roster_has_thirty_basic_towers_in_five_factions_and_five_specials() {
        assert_eq!(crate::constants::ALL_TOWERS.len(), 35);
        for (kind, name) in crate::constants::ALL_TOWERS.iter() {
            assert_eq!(*name, get_tower_def(*kind, 1).name.to_uppercase());
        }
        for f in 0..5 {
            let kinds: Vec<u8> = (1..=30).filter(|&k| faction_of(k) == Some(f)).collect();
            assert_eq!(kinds.len(), 6);
        }
        assert_eq!(faction_of(ACCOUNTING_DAEMON), None);
    }

    #[test]
    fn slow_towers_hit_two_creeps_and_dot_towers_three_plus_one_per_rank() {
        for f in 0..5u8 {
            let (slow, dot) = (f * 6 + 4, f * 6 + 5);
            for rank in 1..=7 {
                let s = get_tower_def(slow, rank);
                assert_eq!((s.extra.multishot + 1, s.extra.target), (rank + 1, TargetMode::Unslowed), "vez {}", slow);
                let d = get_tower_def(dot, rank);
                assert_eq!((d.extra.multishot + 1, d.extra.target), (rank + 2, TargetMode::Undotted), "vez {}", dot);
            }
        }
    }

    #[test]
    fn rank_one_stats_match_the_design_sheet() {
        let d = get_tower_def(DOCUMENT_TXT, 1);
        assert_eq!(d.gold, 50);
        assert!((d.dmg_min - 10.0).abs() < 0.001);
        assert!((1.0 / d.interval - 1.25).abs() < 0.001);
        let b = get_tower_def(BANHAMMER, 1);
        assert_eq!((b.gold, b.extra.target), (95, TargetMode::Strongest));
        assert!((b.dmg_min / b.interval - 23.52).abs() < 0.01); // DPS 42 x 0,56
    }

    #[test]
    fn rank_seven_document_matches_the_sheet_example() {
        // R7: 84,5 DMG x 2,3125 AS = 195,4 DPS, dosah 3,3 x 1,25
        let d = get_tower_def(DOCUMENT_TXT, 7);
        assert!((d.dmg_min - 84.5).abs() < 0.05);
        assert!((1.0 / d.interval - 2.3125).abs() < 0.001);
        assert!((d.dmg_min / d.interval - 195.4).abs() < 0.1);
        let r1 = get_tower_def(DOCUMENT_TXT, 1);
        assert!((d.range - r1.range * 1.25).abs() < 0.01);
    }

    #[test]
    fn slow_and_power_ups_grow_to_one_and_a_quarter_at_rank_seven() {
        assert!((get_tower_def(BAIT_POST, 7).slow_per - 0.30).abs() < 0.001);
        assert!((get_tower_def(POWER_SUPPLY, 7).extra.support_pct - 0.20).abs() < 0.001);
        assert!((effect_mul(4) - 1.125).abs() < 0.001);
    }

    #[test]
    fn faction_bonus_counts_distinct_types_in_the_deck() {
        let deck = [DOCUMENT_TXT, RECYCLE_BIN, TROJAN, LAG_SPIKE, ACCOUNTING_DAEMON, TONER_BOOSTER];
        assert!((deck_faction_bonus(&deck, DOCUMENT_TXT) - 0.02).abs() < 0.001);
        assert!((deck_faction_bonus(&deck, TROJAN) - 0.02).abs() < 0.001);
        let pure = [CAPS_LOCK, BANHAMMER, COPYPASTA, BAIT_POST, ACCOUNTING_DAEMON, TONER_BOOSTER];
        assert!((deck_faction_bonus(&pure, CAPS_LOCK) - 0.05).abs() < 0.001);
        assert_eq!(deck_faction_bonus(&pure, TONER_BOOSTER), 0.0);
        assert_eq!(faction_bonus(1), 0.0);
        assert_eq!(faction_bonus(3), 0.03);
    }

    #[test]
    fn specials_have_three_ranks_of_global_bonus() {
        assert_eq!(special_bonus(0), 0.0);
        assert_eq!(special_bonus(1), 0.04);
        assert_eq!(special_bonus(3), 0.10);
        assert_eq!(get_tower_def(TONER_BOOSTER, 1).gold, 0); // jen za diamant
    }
}
