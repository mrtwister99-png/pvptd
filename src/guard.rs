// HLIDAC PEPA NA OBCHUZCE: GUARD_LEAD_SECS pred vlnou vybehne na kazde lajne od vstupu bludistem az do cile
// a zkontroluje, jestli neni nekde blok. Kdyz je cesta zazdena, dobehne k vezi, ktera ji blokuje, a tam zustane stat;
// hlasku, odpocet a prodej blokujici veze resi pepa_system (systems/creep.rs). V TEST rezimu kola nejsou, takze nebezi.
use bevy::prelude::*;
use crate::components::Side;
use crate::constants::{COLS, LANE_H, LANE_Y, ROWS};
use crate::resources::{GameMode, Grid, MatchOver, PathMap, RoundPhase, RoundState, Sides, WavePaused};
use crate::systems::creep::{blocking_cells, lane_blocked};
use crate::utils::grid_to_world;

pub const GUARD_LEAD_SECS: f32 = 2.0; // o kolik drive nez vlna vybehne a zaroven za kolik lajnu probehne
const BLOCKED_STAY_SECS: f32 = 2.0;   // jak dlouho jeste stoji u bloku

#[derive(Component)]
pub struct Guard {
    path: Vec<Vec2>,
    elapsed: f32,
    blocked: bool,
}

// trasa hlidace: od vstupu nad lajnou po nejkratsi ceste do cile (bool = cesta je zazdena a trasa konci u bloku)
pub fn guard_route(side: Side, grid: &Grid, path: &PathMap) -> (Vec<Vec2>, bool) {
    let above = |x: f32| Vec2::new(x, LANE_Y + LANE_H / 2.0 + 30.0);
    if lane_blocked(grid, path) {
        // blokujici vez nejblize vstupu
        let Some((r, c)) = blocking_cells(&grid.blocked).into_iter().filter(|&(r, c)| grid.blocked[r][c]).max_by_key(|&(r, _)| r) else {
            return (Vec::new(), true);
        };
        let p = grid_to_world(side, r, c);
        return (vec![above(p.x), p], true);
    }
    let Some(mut col) = (0..COLS).filter(|&c| !grid.blocked[ROWS - 1][c] && path.dist[ROWS - 1][c].is_some()).min_by_key(|&c| path.dist[ROWS - 1][c]) else {
        return (Vec::new(), true);
    };
    let mut row = ROWS - 1;
    let start = grid_to_world(side, row, col);
    let mut route = vec![above(start.x), start];
    while let Some(d) = path.dist[row][col].filter(|&d| d > 0) {
        let next = [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)].iter().find_map(|&(dr, dc)| {
            let (r, c) = (row as isize + dr, col as isize + dc);
            if r < 0 || r >= ROWS as isize || c < 0 || c >= COLS as isize { return None; }
            let (r, c) = (r as usize, c as usize);
            (path.dist[r][c] == Some(d - 1)).then_some((r, c))
        });
        let Some((r, c)) = next else { break; };
        (row, col) = (r, c);
        route.push(grid_to_world(side, row, col));
    }
    (route, false)
}

// bod na lomene care v podilu `t` (0..1) jeji delky
fn point_along(path: &[Vec2], t: f32) -> Vec2 {
    let total: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut left = total * t.clamp(0.0, 1.0);
    for w in path.windows(2) {
        let len = w[0].distance(w[1]);
        if left <= len && len > 0.0 { return w[0].lerp(w[1], left / len); }
        left -= len;
    }
    path.last().copied().unwrap_or_default()
}

// vybehne prave ve snimku, kdy do konce pauzy zbyva GUARD_LEAD_SECS
pub fn guard_launch_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    over: Res<MatchOver>,
    round: Res<RoundState>,
    mode: Res<GameMode>,
    sides: Res<Sides>,
) {
    if paused.0 || over.0.is_some() || mode.is_test() || round.phase != RoundPhase::Pause { return; }
    let lead = std::time::Duration::from_secs_f32(GUARD_LEAD_SECS);
    let left = round.timer.duration().saturating_sub(round.timer.elapsed());
    if left > lead || left + time.delta() <= lead { return; }
    for &side in mode.lanes() {
        let st = sides.get(side);
        let (path, blocked) = guard_route(side, &st.grid, &st.path);
        let Some(&start) = path.first() else { continue; };
        // postavicka: modre telo, hlava, cepice se stitkem a jmenovka
        let part = |color, w, h| Sprite { color, custom_size: Some(Vec2::new(w, h)), ..default() };
        let dark = Color::srgb(0.08, 0.12, 0.3);
        commands.spawn((
            part(Color::srgb(0.2, 0.4, 0.95), 22.0, 22.0),
            Transform::from_xyz(start.x, start.y, 8.0),
            Guard { path, elapsed: 0.0, blocked },
        )).with_children(|p| {
            p.spawn((part(Color::srgb(0.95, 0.78, 0.6), 14.0, 12.0), Transform::from_xyz(0.0, 17.0, 0.1)));
            p.spawn((part(dark, 18.0, 6.0), Transform::from_xyz(0.0, 25.0, 0.2)));
            p.spawn((part(dark, 24.0, 2.0), Transform::from_xyz(0.0, 22.0, 0.3)));
            p.spawn((part(Color::srgb(1.0, 0.85, 0.2), 6.0, 6.0), Transform::from_xyz(5.0, 3.0, 0.1)));
            p.spawn((Text2d::new("PEPA"), TextFont { font_size: 11.0, ..default() }, TextColor(Color::WHITE), Transform::from_xyz(0.0, -19.0, 0.4)));
        });
    }
}

pub fn guard_walk_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    mut guards: Query<(Entity, &mut Guard, &mut Transform)>,
) {
    if paused.0 { return; }
    for (e, mut guard, mut tf) in &mut guards {
        guard.elapsed += time.delta_secs();
        let p = point_along(&guard.path, guard.elapsed / GUARD_LEAD_SECS);
        tf.translation.x = p.x;
        tf.translation.y = p.y;
        let stay = if guard.blocked { BLOCKED_STAY_SECS } else { 0.0 };
        if guard.elapsed >= GUARD_LEAD_SECS + stay { commands.entity(e).despawn_recursive(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::compute_path;

    fn lane(blocked: &[(usize, usize)]) -> (Grid, PathMap) {
        let mut grid = Grid { blocked: [[false; COLS]; ROWS] };
        for &(r, c) in blocked { grid.blocked[r][c] = true; }
        let dist = compute_path(&grid.blocked);
        (grid, PathMap { dist })
    }

    #[test]
    fn the_route_goes_through_the_gap_down_to_the_goal() {
        let wall: Vec<(usize, usize)> = (0..COLS - 1).map(|c| (8, c)).collect();
        let (grid, path) = lane(&wall);
        let (route, blocked) = guard_route(Side::Player, &grid, &path);
        assert!(!blocked);
        assert!(route.contains(&grid_to_world(Side::Player, 8, COLS - 1)));
        assert_eq!(route.last().unwrap().y, grid_to_world(Side::Player, 0, 0).y);
    }

    #[test]
    fn a_walled_off_lane_sends_the_guard_to_the_blocking_tower() {
        let wall: Vec<(usize, usize)> = (0..COLS).map(|c| (8, c)).collect();
        let (grid, path) = lane(&wall);
        let (route, blocked) = guard_route(Side::Player, &grid, &path);
        assert!(blocked);
        assert_eq!(route.last().unwrap().y, grid_to_world(Side::Player, 8, 0).y);
    }

    #[test]
    fn the_guard_runs_out_once_two_seconds_before_the_wave() {
        let mut app = App::new();
        let mut sides = Sides::default();
        for st in sides.0.iter_mut() { st.path.dist = compute_path(&st.grid.blocked); }
        app.insert_resource(sides)
            .insert_resource(Time::<()>::default())
            .insert_resource(WavePaused(false))
            .insert_resource(MatchOver::default())
            .insert_resource(GameMode::VsBot)
            .insert_resource(RoundState { phase: RoundPhase::Pause, timer: Timer::from_seconds(5.0, TimerMode::Once), elapsed: 0.0 })
            .add_systems(Update, guard_launch_system);
        let count = |app: &mut App| app.world_mut().query::<&Guard>().iter(app.world()).count();
        let tick = |app: &mut App| {
            let d = std::time::Duration::from_secs(1);
            app.world_mut().resource_mut::<Time>().advance_by(d);
            app.world_mut().resource_mut::<RoundState>().timer.tick(d);
            app.update();
        };

        tick(&mut app);
        tick(&mut app); // zbyvaji 3 s
        assert_eq!(count(&mut app), 0);
        tick(&mut app); // zbyvaji 2 s
        assert_eq!(count(&mut app), 2); // kazda lajna svuj
        tick(&mut app);
        assert_eq!(count(&mut app), 2);
    }
}
