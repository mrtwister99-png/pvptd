// ID vezi (kind) a popisy jejich schopnosti. Staty jsou v tower_def.rs.
// Basic 1-30: 5 frakci po 6 vezich v poradi [zaklad, boss, skupina, slow, DoT, power-up]. Special 31-35.

// Trolls
pub const CAPS_LOCK: u8 = 1;
pub const BANHAMMER: u8 = 2;
pub const COPYPASTA: u8 = 3;
pub const BAIT_POST: u8 = 4;
pub const FLAMEWAR: u8 = 5;
pub const HYPE_CHAT: u8 = 6;
// Programs
pub const DOCUMENT_TXT: u8 = 7;
pub const THIS_PC: u8 = 8;
pub const RECYCLE_BIN: u8 = 9;
pub const HOURGLASS: u8 = 10;
pub const PRINT_QUEUE: u8 = 11;
pub const SHORTCUT_LNK: u8 = 12;
// Antivirus
pub const QUICK_SCAN: u8 = 13;
pub const DEEP_SCAN: u8 = 14;
pub const DEFRAGMENTER: u8 = 15;
pub const FIREWALL: u8 = 16;
pub const QUARANTINE: u8 = 17;
pub const SECURITY_UPDATE: u8 = 18;
// Viruses
pub const POP_UP: u8 = 19;
pub const TROJAN: u8 = 20;
pub const DDOS_SWARM: u8 = 21;
pub const LAG_SPIKE: u8 = 22;
pub const WORM: u8 = 23;
pub const BACKDOOR: u8 = 24;
// Hardware
pub const GAMING_MOUSE: u8 = 25;
pub const CRT_MONITOR: u8 = 26;
pub const KEYBOARD: u8 = 27;
pub const COOLING_FAN: u8 = 28;
pub const OVERHEATED_CPU: u8 = 29;
pub const POWER_SUPPLY: u8 = 30;
// Special (globalni, nestrili, max 1 kopie od kazde)
pub const ACCOUNTING_DAEMON: u8 = 31;
pub const TONER_BOOSTER: u8 = 32;
pub const NETWORK_REPEATER: u8 = 33;
pub const CLOCK_GENERATOR: u8 = 34;
pub const EXPRESS_ROUTER: u8 = 35;

// strili vez? (Special budovy jen davaji globalni bonus)
pub fn shoots(kind: u8) -> bool {
    (1..=crate::constants::BASIC_TOWER_COUNT as u8).contains(&kind)
}

// podpurna vez (power-up) = posledni ve frakci
pub fn is_support(kind: u8) -> bool { shoots(kind) && (kind - 1) % 6 == 5 }

// poradi Special budovy 0-4 (index do SideState::special_ranks)
pub fn special_index(kind: u8) -> Option<usize> {
    (ACCOUNTING_DAEMON..=EXPRESS_ROUTER).contains(&kind).then(|| (kind - ACCOUNTING_DAEMON) as usize)
}

// role veze ve frakci (pro popis v menu)
pub fn role(kind: u8) -> &'static str {
    if crate::constants::is_special_tower(kind) { return "Special"; }
    ["Attack", "Boss killer", "Group", "Slow", "DoT", "Power-up"][((kind.max(1) - 1) % 6) as usize]
}

fn pct(v: f32) -> String { format!("{:.0}%", v * 100.0) }

// popis schopnosti na danem ranku (cisla odpovidaji tomu, co hra opravdu dela)
pub fn describe(kind: u8, rank: u32) -> String {
    if let Some(i) = special_index(kind) {
        let b = pct(crate::tower_def::special_bonus(rank.clamp(1, 3)));
        return match i {
            0 => format!("Global: +{} gold from every income tick", b),
            1 => format!("Global: +{} damage for all your towers (DoT too)", b),
            2 => format!("Global: +{} range for all your towers", b),
            3 => format!("Global: +{} attack speed for all your towers", b),
            _ => format!("Global: your sent units move {} faster (locked when sent)", b),
        };
    }
    let d = crate::tower_def::get_tower_def(kind, rank);
    let x = d.extra;
    let cells = |px: f32| px / crate::constants::CELL;
    let mut s = match kind {
        CAPS_LOCK => "Cheap rapid fire".to_string(),
        DOCUMENT_TXT => "No conditions, slightly longer range".to_string(),
        QUICK_SCAN => "Very short attack interval".to_string(),
        GAMING_MOUSE => "Reliable starter".to_string(),
        POP_UP => "Fast and cheap; targets the creep with the least HP".to_string(),
        _ => String::new(),
    };
    let mut add = |t: String| { if !s.is_empty() { s.push_str("; "); } s.push_str(&t); };
    if x.boss_bonus > 0.0 { add(format!("+{} damage to bosses, targets the strongest", pct(x.boss_bonus))); }
    if x.focus_after > 0 {
        if x.focus_cycle { add(format!("every {}th hit on the same target deals +{}", x.focus_after, pct(x.focus_bonus))); }
        else { add(format!("hit {} and later on the same target deal +{}", x.focus_after, pct(x.focus_bonus))); }
    }
    if x.high_hp_bonus > 0.0 { add(format!("+{} damage to targets above 50% HP", pct(x.high_hp_bonus))); }
    if x.far_bonus > 0.0 { add(format!("+{} damage when the target is in the outer half of range", pct(x.far_bonus))); }
    if d.chain > 0 { add(format!("jumps to {} more targets within {:.1} tiles ({} of the hit, then less)", d.chain, cells(d.chain_radius), pct(d.chain_falloff))); }
    if d.splash > 0.0 { add(format!("splash {:.1} tiles: up to {} more targets take {}", cells(d.splash), x.splash_max, pct(x.splash_pct))); }
    if x.multishot > 0 { add(format!("also shoots {} more targets in range for {}", x.multishot, pct(x.multishot_pct))); }
    if d.slow_per > 0.0 {
        let area = if x.slow_aoe > 0.0 { format!(" (+ up to {} creeps within {:.1} tiles)", x.slow_aoe_max, cells(x.slow_aoe)) } else { String::new() };
        add(format!("slows by {} for {:.1}s{}", pct(d.slow_per), x.slow_dur, area));
        if x.target == crate::tower_def::TargetMode::Unslowed { add("prefers unslowed targets".to_string()); }
    }
    if d.dot_dps > 0.0 {
        add(format!("DoT {:.1}/s for {:.0}s", d.dot_dps, d.dot_dur));
        if x.regen_cut > 0.0 { add(format!("cuts regeneration by {}", pct(x.regen_cut))); }
        if x.dot_spread > 0.0 { add(format!("half DoT to 1 neighbour within {:.1} tiles", cells(x.dot_spread))); }
        if x.target == crate::tower_def::TargetMode::Undotted { add("prefers targets without DoT".to_string()); }
    }
    if x.mark > 0.0 { add(format!("hit target takes +{} direct damage for 2s", pct(x.mark))); }
    if x.support != crate::tower_def::SupportStat::None {
        let stat = match x.support { crate::tower_def::SupportStat::Rate => "attack speed", crate::tower_def::SupportStat::Range => "range", _ => "damage" };
        let who = if x.support_count == 1 { "the nearest other attack tower".to_string() } else { format!("the {} nearest other attack towers", x.support_count) };
        add(format!("gives {} in range +{} {}", who, pct(x.support_pct), stat));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_towers_shoot_and_specials_do_not() {
        assert!((1..=30).all(shoots));
        assert!(!shoots(0));
        assert!(!(31..=35).any(shoots));
        assert_eq!(special_index(TONER_BOOSTER), Some(1));
        assert_eq!(special_index(CAPS_LOCK), None);
    }

    #[test]
    fn descriptions_show_the_real_numbers() {
        assert!(describe(BANHAMMER, 1).contains("+25% damage to bosses"));
        assert!(describe(BAIT_POST, 1).contains("slows by 24%"));
        assert!(describe(BAIT_POST, 7).contains("slows by 30%"));
        assert!(describe(TONER_BOOSTER, 3).contains("+10% damage"));
        assert!(describe(POWER_SUPPLY, 1).contains("+16% damage"));
        assert_eq!(role(HOURGLASS), "Slow");
    }
}
