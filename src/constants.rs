pub const COLS: usize = 7; // uzsi lajna (o 2 policka), lip se brani
pub const ROWS: usize = 16;
pub const CELL: f32 = 52.0;
pub const LANE_W: f32 = COLS as f32 * CELL;
pub const LANE_H: f32 = ROWS as f32 * CELL;
pub const LANE_X: f32 = 0.0;
pub const LANE_Y: f32 = 0.0;
pub const FINISH_EXTRA_ROWS: usize = 2;
pub const SPAWN_ABOVE: f32 = 120.0; // o kolik nad horni okraj lajny se rodi creepy, odeslane jednotky a hlidac

// bezpecna oblast (systemove listy telefonu): nahore stav/cas/baterie, dole tlacitka zpet/home; na PC 0. Doladit podle telefonu.
pub const SAFE_TOP: f32 = 0.0;    // okraje systemovych list se ted ctou z Androidu (safe_area_system), tady zustava jen ruzna rezerva
pub const SAFE_BOTTOM: f32 = 0.0;
// zaloha pro Android, kdyz se okraje systemovych list nepodari precist (logicke px; z logu: stavova lista 128 px, navigacni 168 px pri hustote 3.75)
pub const FALLBACK_INSET_TOP: f32 = 34.0;
pub const FALLBACK_INSET_BOTTOM: f32 = 46.0;
// vychozi posun kamery, aby lajna sedela mezi horni listou hry (36 px) a spodni bezpecnou oblasti
pub const CAM_BASE_Y: f32 = (SAFE_TOP + 36.0 - SAFE_BOTTOM) / 2.0;

// 1v1: lajna bota lezi ve svete o tolik vpravo od hracovy. Je to dal nez nejvetsi dosah veze,
// takze strely, aury a leceni jedne strany nikdy nezasahnou na druhou.
pub const SIDE_OFFSET_X: f32 = 3000.0;
pub const START_GOLD: i32 = 250;  // GDD pocatecni gold neuvadi; napr. 2x Clicker Farma + Packet Bomb (140 g) a jeste zbyde
// ekonomika, zivoty, vlny a jednotky podle GDD jsou v wave_def.rs
pub const START_LIVES: u32 = 15;  // oba zacinaji s 15, dohromady 30 (pretahovana)
pub const TOTAL_LIVES: u32 = 30;

// === KOLA ===
pub const BUILD_PHASE_SECS: f32 = 15.0;  // prvni pauza na zacatku zapasu (stavba)
pub const ROUND_PAUSE_SECS: f32 = 7.0;   // pauza mezi koly
pub const ROUND_MAX_SECS: f32 = 60.0;    // kolo skonci nejpozdeji po tolika sekundach

pub const CREEP_BASE_SPEED: f32 = 85.0;
pub const MAX_TOWER_LEVEL: u32 = 7;   // max rank Basic veze (upgrade za gold)
pub const BASIC_TOWER_COUNT: usize = 30; // 5 frakci po 6 vezich (ID 1-30), Special budovy maji ID 31-35
pub const LAST_TOWER_KIND: u8 = 35;
pub const DECK_BASIC_SIZE: usize = 4;
pub const DECK_SPECIAL_SIZE: usize = 2;
pub const DECK_SIZE: usize = DECK_BASIC_SIZE + DECK_SPECIAL_SIZE;
// vsechny veze, ze kterych se sklada balicek (druh, nazev); poradi = frakce a role
pub const ALL_TOWERS: [(u8, &str); 35] = [
    (1, "CAPS LOCK"), (2, "BANHAMMER"), (3, "COPYPASTA"), (4, "BAIT POST"), (5, "FLAMEWAR"), (6, "HYPE CHAT"),
    (7, "DOCUMENT.TXT"), (8, "THIS PC"), (9, "RECYCLE BIN"), (10, "HOURGLASS"), (11, "PRINT QUEUE"), (12, "SHORTCUT.LNK"),
    (13, "QUICK SCAN"), (14, "DEEP SCAN"), (15, "DEFRAGMENTER"), (16, "FIREWALL"), (17, "QUARANTINE"), (18, "SECURITY UPDATE"),
    (19, "POP-UP"), (20, "TROJAN"), (21, "DDOS SWARM"), (22, "LAG SPIKE"), (23, "WORM"), (24, "BACKDOOR"),
    (25, "GAMING MOUSE"), (26, "CRT MONITOR"), (27, "KEYBOARD"), (28, "COOLING FAN"), (29, "OVERHEATED CPU"), (30, "POWER SUPPLY"),
    (31, "ACCOUNTING DAEMON"), (32, "TONER BOOSTER"), (33, "NETWORK REPEATER"), (34, "CLOCK GENERATOR"), (35, "EXPRESS ROUTER"),
];

pub fn is_special_tower(kind: u8) -> bool {
    kind > BASIC_TOWER_COUNT as u8 && kind <= LAST_TOWER_KIND
}

pub fn tower_rank_cap(kind: u8) -> u32 {
    if is_special_tower(kind) { 3 } else { MAX_TOWER_LEVEL }
}
// kratka zkratka na vez bez ikony (aby se barevne ctverecky daly rozeznat)
pub fn tower_tag(kind: u8) -> &'static str {
    TOWER_TAGS.get(kind as usize).copied().unwrap_or("?")
}
// zkratky vezi (index = ID), u vsech 35 ruzne
const TOWER_TAGS: [&str; 36] = [
    "?", "CAP", "BAN", "CPY", "BAI", "FLA", "HYP", "DOC", "PC", "BIN", "HRG", "PRQ", "LNK",
    "QSC", "DSC", "DEF", "FW", "QUA", "SEC", "POP", "TRJ", "DOS", "LAG", "WRM", "BKD",
    "MOU", "CRT", "KEY", "FAN", "CPU", "PSU", "ACC", "TON", "NET", "CLK", "EXP",
];
// bot
pub const BOT_THINK_SECS: f32 = 0.8;  // jak casto bot premysli (mensi = rychlejsi = tezsi)
pub const SELL_SECONDS: f32 = 3.0;   // jak dlouho trva prodej veze (behem toho jeste strili)
pub const TOWER_RANGE_SCALE: f32 = 0.85; // navrh pocita s vetsi mapou (dosahy 3-4 policka); na lajne 7x16 se dosah zmensi (simulace 2026-12-06: 0,65 propoustelo moc, 0,85 ~ 1,0)
// pro ladeni jde dosah prepsat promennou prostredi MAP_RANGE_SCALE
pub fn tower_range_scale() -> f32 {
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); // promenna prostredi se cte jen jednou
    *SCALE.get_or_init(|| std::env::var("MAP_RANGE_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(TOWER_RANGE_SCALE))
}



pub const FROST_OUTLINE_MAX_EXTRA: f32 = 36.0;

// None = veze zatim nema ikonu (poison, sniper) -> kresli se barevny ctverecek
pub fn tower_icon_path(kind: u8) -> Option<&'static str> {
    let _ = kind;
    None
}
