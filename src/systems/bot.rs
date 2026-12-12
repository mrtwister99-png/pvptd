// BOT (souper v 1v1): hraje se stejnymi pravidly jako hrac.
// Kazdych BOT_THINK_SECS: 1) vylepsi vez za gold, 2) postavi vez do sveho bludiste, 3) posle jednotku.
use bevy::prelude::*;
use rand::Rng;
use crate::components::{Side, Tower, Selling};
use crate::constants::{BOT_THINK_SECS, COLS, ROWS};
use crate::resources::{CreepAssets, CreepGrid, GameMode, MatchOver, MatchStats, RoundPhase, RoundState, SideState, Sides, WavePaused};
use crate::systems::creep::send_unit;
use crate::systems::tower_build::{tower_build_cost, tower_upgrade_cost, try_build_kind, try_upgrade, TowerRef};
use crate::utils::compute_path;
use crate::wave_def::{send_def, SEND_COUNT};

// Plan bludiste bota: "had" ze zdi pres celou sirku s jednou mezerou, mezery se strida vlevo/vpravo.
// Radky 0-1 dole jsou cil, ROWS-1 nahore vstup. Poradi = poradi stavby.
fn bot_plan() -> Vec<(usize, usize)> {
    let mut cells = Vec::new();
    // prvni vrstva zdi (radek, sloupec mezery)
    let walls = [(ROWS - 3, COLS - 1), (ROWS - 6, 0), (ROWS - 9, COLS - 1), (ROWS - 12, 0)];
    for &(row, gap) in walls.iter() {
        for c in 0..COLS { if c != gap { cells.push((row, c)); } }
    }
    // druha vrstva hned pod prvni (stejna mezera -> cesta zustava otevrena), vic vezi kolem cesty
    for &(row, gap) in walls.iter().take(3) {
        for c in 0..COLS { if c != gap { cells.push((row - 1, c)); } }
    }
    cells
}

// zustane cesta z horni rady do cile otevrena, kdyz se policko zastavi? (bot si bludiste nikdy nezazdi)
fn keeps_path_open(blocked: &[[bool; COLS]; ROWS], row: usize, col: usize) -> bool {
    let mut b = *blocked;
    b[row][col] = true;
    let dist = compute_path(&b);
    (0..COLS).any(|c| !b[ROWS - 1][c] && dist[ROWS - 1][c].is_some())
}

fn next_affordable_tower(st: &SideState) -> Option<u8> {
    let len = st.deck.len();
    if len == 0 { return None; }
    let start = st.builds as usize % len;
    (0..len)
        .map(|offset| st.deck[(start + offset) % len])
        .find(|&kind| !crate::constants::is_special_tower(kind) && st.gold >= tower_build_cost(kind))
}

pub fn bot_system(
    mut commands: Commands,
    time: Res<Time>,
    (paused, mode): (Res<WavePaused>, Res<GameMode>),
    over: Res<MatchOver>,
    round: Res<RoundState>,
    mut sides: ResMut<Sides>,
    asset_server: Res<AssetServer>,
    assets: Option<Res<CreepAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut think: Local<f32>,
    mut status: Local<u32>, // pocitadlo pro vypis stavu do logu
    wave: Res<crate::resources::WaveCount>,
    mut stats: ResMut<MatchStats>,
    creep_grid: Res<CreepGrid>,
    towers: Query<(Entity, &Tower), Without<Selling>>,
) {
    if paused.0 || over.0.is_some() { return; }
    *think += time.delta_secs();
    if *think < BOT_THINK_SECS { return; }
    *think = 0.0;
    // za koho bot hraje: vzdy za Side::Bot; s AUTOPLAY_BOTH=1 i za hrace (test bot proti botovi).
    // V SOLO bot neni, s AUTOPLAY_BOTH=1 hraje jen za hrace (test, ze se da vlny dohrat)
    let ai_sides: &[Side] = match (mode.has_bot(), std::env::var("AUTOPLAY_BOTH").is_ok()) {
        (true, true) => &[Side::Bot, Side::Player],
        (true, false) => &[Side::Bot],
        (false, true) => &[Side::Player],
        (false, false) => &[],
    };
    for &me in ai_sides {
        crate::special_slots::spend_diamonds_ai(&mut sides, me); // diamant hned na Special budovu
        let mine: Vec<TowerRef> = towers.iter().filter(|(_, t)| t.side == me).map(|(e, t)| TowerRef::of(e, t)).collect();
        // kolik vezi chce bot mit: na zacatku 4, kazde kolo o 2 vic (max cele bludiste)
        let want = (4 + 2 * wave.0 as usize).min(40);
        if me == Side::Bot { *status += 1; }
        if me == Side::Bot && *status % 12 == 0 {
            let st = sides.get(me);
            println!("BOT: gold {} income {:.0} vezi {}/{} (staveb {})", st.gold, st.income.amount, mine.len(), want, st.builds);
        }

        // 1) upgrade za gold (GDD: veze se nespojuji): az kdyz ma bot aspon 6 vezi; vylepsi vez s nejnizsim rankem,
        //    pri shode tu vys v bludisti (blize vstupu = dele strili). Dokud nema dost vezi, stavi radsi nove.
        let enough = mine.len() >= want;
        if mine.len() >= 6 && (enough || rand::thread_rng().gen_bool(0.4)) {
            let st = sides.get(me);
            let pick = mine.iter()
                .filter(|t| tower_upgrade_cost(t.kind, t.rank).map_or(false, |c| c <= st.gold))
                .min_by_key(|t| (t.rank, std::cmp::Reverse(t.row)))
                .copied();
            if let Some(t) = pick {
                if try_upgrade(&mut commands, &asset_server, &mut sides, me, t) { continue; }
            }
        }

        // 2) stavba: dalsi volne policko z planu; kdyz je plan plny, kterekoli volne policko. Nikdy nezazdi cestu.
        //    Kdyz uz ma dost vezi, obcas stavbu vynecha a posle jednotku (investice do income).
        // investice do income: od 3. kola i kdyz jeste nema dost vezi (jinak mu ekonomika zustane na zakladnim income a pozdni vlny ho rozdrti)
        let invest = round.phase == RoundPhase::Running && (enough || wave.0 >= 3) && rand::thread_rng().gen_bool(if enough { 0.3 } else { 0.2 });
        let st = sides.get(me);
        let next_kind = next_affordable_tower(st);
        let cost = next_kind.map(tower_build_cost).unwrap_or(i32::MAX);
        if st.gold >= cost && !invest {
            let free = |&(r, c): &(usize, usize)| !st.grid.blocked[r][c] && keeps_path_open(&st.grid.blocked, r, c);
            let next = bot_plan().into_iter().find(free)
                .or_else(|| (2..ROWS - 1).rev().flat_map(|r| (0..COLS).map(move |c| (r, c))).find(free));
            if let (Some((r, c)), Some(kind)) = (next, next_kind) {
                if try_build_kind(me, r, c, kind, &mut commands, &mut sides, &asset_server, Some(&creep_grid)) { continue; }
            }
        }

        // 3) posilani: jen behem kola a jen z goldu navic (aby mel na dalsi stavbu); posle nejdrazsi jednotku do tretiny goldu
        if round.phase != RoundPhase::Running { continue; }
        let Some(assets) = assets.as_ref() else { continue; };
        let st = sides.get(me);
        // dokud nema dost vezi, posila jen z velkeho prebytku (2x cena stavby); pak z goldu nad cenou dalsi stavby,
        // pri investici az do poloviny goldu
        let next_kind = next_affordable_tower(st);
        let cost = next_kind.map(tower_build_cost).unwrap_or(i32::MAX);
        // saturating: kdyz nema na zadnou vez, je cost = i32::MAX a obycejne odecitani by preteklo
        let budget = if invest { st.gold / 2 } else if enough { st.gold.saturating_sub(cost) } else { st.gold.saturating_sub(cost.saturating_mul(2)) };
        if budget <= 0 { continue; }
        // nejdrazsi jednotka, na kterou ma (limit poslani za vlnu neni)
        let pick = (1..=SEND_COUNT).filter(|&k| send_def(k).cost <= budget).max_by_key(|&k| send_def(k).cost);
        let Some(kind) = pick else { continue; };
        send_unit(&mut commands, &assets, &mut meshes, &mut materials, &asset_server, &mut sides, &mut stats, me, mode.has_bot().then_some(me.other()), kind, wave.0);
        println!("Bot poslal {} za {}G (income {:.0})", send_def(kind).name, send_def(kind).cost, sides.get(me).income.amount);
    }
}
