pub const BRAMBOROMET: u8 = 1;
pub const NERFKA: u8 = 2;
pub const BABICKA: u8 = 3;
pub const ROUTER: u8 = 4;
pub const KAKTUS: u8 = 5;
pub const TOUSTOVAC: u8 = 6;
pub const MUCHOMURKA: u8 = 7;
pub const MRAZAK: u8 = 8;
pub const TESLA: u8 = 9;
pub const SNIPER: u8 = 10;
pub const KATAPULT: u8 = 11;
pub const DJ: u8 = 12;
pub const PEPA: u8 = 13;
pub const DANOVY_URAD: u8 = 15;
pub const CHUCK_NORRIS: u8 = 16;
pub const TCHYNE: u8 = 17;
pub const SHREK: u8 = 18;
pub const GIGACHAD: u8 = 19;
pub const DOGE_MINER: u8 = 20;
pub const TROLLFACE: u8 = 21;
pub const HAXOR: u8 = 22;
pub const KAREN: u8 = 23;
pub const BLACK_HOLE: u8 = 24;
pub const BANHAMMER: u8 = 25;

// podle stat-sheetu maji vsechny veze vlastni utok (i ekonomicke a podpurne, jen slaby)
pub fn shoots(kind: u8) -> bool {
    (1..=25).contains(&kind)
}

pub fn special_ability_multiplier(rank: u32) -> f32 {
    [1.0, 1.20, 1.45][(rank.clamp(1, 3) - 1) as usize]
}

pub fn describe(kind: u8, rank: u32) -> String {
    match kind {
        BRAMBOROMET => if rank >= 7 { "Explosive splash; R7: 15% chance to stun for 0.5s".into() } else { "Explosive splash".into() },
        NERFKA => "+5% attack speed per adjacent Cooked".into(),
        BABICKA => "Every 6th hit deals double damage and stuns for 1s".into(),
        ROUTER => if rank >= 7 { "Slows by 12%; R7 also stuns for 1.5s".into() } else { "Slows by 12%".into() },
        KAKTUS => if rank >= 7 { "Curses for +10% damage from tower hits; R7 bleed deals 10 DPS".into() } else { "Curses for +10% damage from tower hits; applies bleed".into() },
        TOUSTOVAC => if rank >= 7 { "Burns for 8 DPS over 3s; R7 adds a death explosion".into() } else { "Burns for 8 DPS over 3s".into() },
        MUCHOMURKA => "Fast but short range; poison stacks, at 5 stacks the target moves randomly up to 2 tiles; +10% attack speed per other Glitch Injector in range (2+ also +10% range)".into(),
        MRAZAK => {
            let targets = rank.clamp(1, 7);
            if targets == 1 {
                "Area attack: slows by 25% and freezes 1 target for 1.2s (upgrades freeze one more target each rank)".into()
            } else {
                format!("Area attack: slows by 25% and freezes up to {} targets for 1.2s", targets)
            }
        }
        TESLA => if rank >= 7 {
            "Chains to 5 targets; R7: 15% chance to stun for 0.5s".into()
        } else {
            "Chains to 3 targets".into()
        },
        SNIPER => if rank >= 7 {
            "40% chance to deal 4x damage; executes non-bosses below 20% HP".into()
        } else {
            "20% chance to deal 3x damage".into()
        },
        KATAPULT => if rank >= 7 { "Heavy splash; R7: 20% chance to deal double damage".into() } else { "Heavy splash".into() },
        DJ => "Knockback on hit; every 10s, DROP deals 100 damage and knocks creeps back".into(),
        PEPA => if rank >= 7 {
            "20% chance to send the target up to 2 tiles in a random direction; R7 chains to 3 targets".into()
        } else {
            "20% chance to send the target up to 2 tiles in a random direction".into()
        },
        DANOVY_URAD => "Curses for +8% damage from tower hits for 2s; removes shields and blocks healing while cursed".into(),
        CHUCK_NORRIS => if rank >= 3 {
            "True damage; executes below 30% HP; R3 reduces each boss's max HP by 20% once".into()
        } else {
            "True damage; executes below 30% HP".into()
        },
        TCHYNE => if rank >= 3 {
            "20% chance to deal 2x damage; reduces each target's max HP by 20% once; R3 stuns bosses for 3s".into()
        } else {
            "20% chance to deal 2x damage; reduces each target's max HP by 20% once".into()
        },
        SHREK => if rank >= 3 {
            "Slows by 60%; once per wave, sends a hit target back to the start".into()
        } else {
            "Slows by 60%".into()
        },
        GIGACHAD => match rank.clamp(1, 3) {
            1 => "Aura: nearby towers deal +12% damage".into(),
            2 => "Aura: nearby towers deal +14.4% damage".into(),
            _ => "Aura: nearby towers deal +20% damage and attack 8% faster".into(),
        },
        DOGE_MINER => {
            let gold = crate::wave_def::browser_miner_payout(rank);
            if rank >= 3 {
                format!("Pays +{} gold per wave; once per match, doubles gold gains for 10s", gold)
            } else {
                format!("Pays +{} gold per wave", gold)
            }
        }
        TROLLFACE => if rank >= 3 {
            "25% chance to knock a target back 2 tiles; R3 swaps the strongest and weakest creeps once per wave".into()
        } else {
            "25% chance to knock a target back 2 tiles".into()
        },
        HAXOR => if rank >= 3 {
            "15% chance to switch a creep to the other lane; once per wave, stuns all creeps on your lane for 2s".into()
        } else {
            "15% chance to switch a creep to the other lane".into()
        },
        KAREN => if rank >= 3 {
            "Against bosses: slows by 15%, silences for 2s, and R3 reduces max HP by 10% once".into()
        } else {
            "Against bosses: slows by 15% and silences for 2s".into()
        },
        BLACK_HOLE => if rank >= 3 {
            "Pulls creeps toward your lane; R3: 10% chance to send one to the other lane with 2x HP".into()
        } else {
            "Pulls creeps toward your lane".into()
        },
        BANHAMMER => "Every 5th hit removes 12% of current HP (2% against bosses)".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tower_has_its_own_attack() {
        assert!((1..=25).all(shoots));
        assert!(!shoots(0));
    }

    #[test]
    fn descriptions_only_advertise_supported_rank_seven_effects() {
        assert!(describe(MRAZAK, 1).contains("freezes 1 target"));
        assert!(!describe(MRAZAK, 1).contains("aura"));
        let frost_rank_seven = describe(MRAZAK, 7);
        assert!(frost_rank_seven.contains("freezes up to 7 targets"));

        assert!(!describe(KAKTUS, 6).contains("10 DPS"));
        assert!(describe(KAKTUS, 7).contains("10 DPS"));
    }
}
