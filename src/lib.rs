use bevy::prelude::*;
mod constants;
mod components;
mod resources;
mod tower_def;
mod wave_def;
mod utils;
mod systems;
mod menu;
mod deck;
mod special;
mod special_slots;
mod shapes;
mod fx;
mod guard;
use constants::{COLS, ROWS, CELL, LANE_W, LANE_H, LANE_Y, FINISH_EXTRA_ROWS, SAFE_TOP, SAFE_BOTTOM, CAM_BASE_Y};
use resources::*;
use components::*;
use utils::{compute_path, grid_to_world};
use systems::*;
use menu::*;
#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Line TD - mobil+PC klik only + bullet + hp bar".into(),
                resolution: Vec2::new(1280.0_f32, 800.0_f32).into(),
                // test na PC: HIDDEN_WINDOW=1 = okno se otevre mimo obrazovku (skryte okno by se neprekreslovalo a hra by stala)
                position: if std::env::var("HIDDEN_WINDOW").is_ok() { WindowPosition::At(IVec2::new(-5000, -5000)) } else { WindowPosition::Automatic },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(fx::FxPlugin)
        .init_state::<AppState>()
        .add_systems(Startup, spawn_camera)
        .add_systems(Startup, (shapes::setup_shape_meshes, shapes::setup_shape_images))
        .add_systems(Update, shapes::tower_shape_system)
        .add_systems(Startup, autoplay_system)
        .add_systems(Update, dev_screenshot_system.run_if(in_state(AppState::Playing).or(in_state(AppState::DeckSelect))))
        .add_systems(Update, autoplay_exit_system.after(despawn_dead_and_count).after(round_system).run_if(in_state(AppState::Playing)))
        .add_systems(Update, sell_confirm_ui_system.after(keyboard_cursor_system).run_if(in_state(AppState::Playing)))
        .add_systems(OnEnter(AppState::Menu), spawn_menu)
        .add_systems(OnExit(AppState::Menu), despawn_menu)
        .add_systems(Update, menu_button_system.run_if(in_state(AppState::Menu)))
        .add_systems(OnEnter(AppState::Restarting), start_restarted_game)
        .insert_resource(RoundState::default())
        .insert_resource(MatchOver::default())
        .insert_resource(WavePaused(false))
        .insert_resource(PendingPauseAction::default())
        .insert_resource(Sides::default())
        .insert_resource(ViewSide(Side::Player))
        .insert_resource(WaveCount(0))
        .insert_resource(InputPointer::default())
        .insert_resource(HoverCell(None))
        .insert_resource(SelectedCell(Some((ROWS / 2, COLS / 2)))) // vzdy je nejake policko vybrane (klavesnice)
        .insert_resource(HeldBuilding(None))
        .insert_resource(PanelsOpen::default())
        .insert_resource(Deck::default())
        .insert_resource(KeyControl::default())
        .insert_resource(MatchStats::default())
        .init_resource::<GameMode>()
        .add_plugins(utils::TouchMovesPlugin)
        .add_systems(OnEnter(AppState::DeckSelect), deck::spawn_deck_screen)
        .add_systems(OnExit(AppState::DeckSelect), deck::despawn_deck_screen)
        .add_systems(Update, (deck::deck_input_system, deck::deck_display_system).run_if(in_state(AppState::DeckSelect)))
        .insert_resource(DamageNumberPool::default())
        .insert_resource(BulletPool::default())
        .insert_resource(CreepGrid::default())
        .insert_resource(ParticlePool::default())
        .insert_resource(BoltPool::default())
        .insert_resource(HealRingPool::default())
        .insert_resource(SafeInsets::default())
        .add_systems(OnEnter(AppState::Playing), (setup, adopt_ui_system, special_slots::spawn_special_slots).chain())
        .add_systems(OnEnter(AppState::Playing), fx::setup_fx)
        .add_systems(OnExit(AppState::Playing), cleanup_game)
        .add_systems(OnEnter(AppState::Playing), (setup_damage_pool, setup_bullet_pool, setup_creep_assets, setup_particle_pool, setup_bolt_pool, setup_heal_ring_pool))
        .add_systems(Update, (
            // zadny hrac - jen mys / klik
            pointer_system.before(mouse_hover_system),
            mouse_hover_system.before(mouse_click_select_system),
            mouse_click_select_system,
            range_rings_system,
            sell_tower_input,
            build_button_input,
            keyboard_pause_system,
            pause_button_system_top_left,
            panels_input_system,
            panels_display_system,
            send_unit_system,
            income_system,
            selling_system,
            particle_spawn_system,
            particle_update_system.after(particle_spawn_system),
            bolt_update_system,
            send_panel_scroll_system,
            ignite_visual_system,
            special_slots::special_slot_input_system.after(pointer_system),
            special_slots::special_slot_display_system,
        ).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (guard::guard_launch_system.after(round_system), guard::guard_walk_system).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (special_slots::build_special_input_system, special_slots::build_special_display_system).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (freeze_system, build_choice_input_system, build_choice_display_system).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (
            tower_shoot,
            move_bullets,
            move_creeps_maze,
            build_creep_grid.after(move_creeps_maze).before(bullet_hit), // mrizka creepu pred zasahy
            bullet_hit,
            update_debuffs.after(bullet_hit),
            shield_system.after(update_debuffs).before(despawn_dead_and_count),
            regen_system.after(shield_system),
            despawn_dead_and_count.after(bullet_hit),
            round_system.run_if(not_test_mode),
            update_ui,
            update_wave_timer.after(round_system), // UI odpocet az po ticku kola
            update_hp_display,
            update_hp_bar,
            update_outline,
            enrage_system,
            enrage_flash_system,
            heal_system,
        ).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (
            update_damage_numbers,
            speed_aura_system,
            random_speed_system,
            boss_system,
        ).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (
            heal_ring_update_system,
            aura_system,
            shoot_back_system,
            tower_slow_system,
            camera_gesture_system,
            shimmer_system,
            pepa_system,
            selection_marker_system,
            safe_area_system,
            cheat_button_system,
            tower_aura_system,
            switch_view_system.run_if(in_bot_mode),
            game_over_system,
            game_over_button_system,
            bot_system.run_if(not_test_mode),
            tower_info_system,
            opponent_hp_system,
            keyboard_cursor_system,
        ).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (pause_menu_system, game_over_continue_system).run_if(in_state(AppState::Playing)))
        .add_systems(Update, test_mode_system.run_if(in_state(AppState::Playing)).run_if(in_test_mode))
        .run();
}

// odchod ze zapasu (do menu): smazat vsechno herni (krome kamery) a vratit stav na zacatek,
// aby dalsi HRAT zacal novy zapas
fn cleanup_game(
    mut commands: Commands,
    q: Query<Entity, (Or<(With<Transform>, With<Node>)>, Without<Camera>, Without<Parent>, Without<Window>)>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
) {
    for e in q.iter() { commands.entity(e).despawn_recursive(); }
    if let Ok(mut tf) = cam.get_single_mut() { *tf = Transform::from_xyz(0.0, CAM_BASE_Y, 0.0); }
    commands.insert_resource(Sides::default());
    commands.insert_resource(ViewSide(Side::Player));
    commands.insert_resource(RoundState::default());
    commands.insert_resource(MatchOver::default());
    commands.insert_resource(WavePaused(false));
    commands.insert_resource(PendingPauseAction::default());
    commands.insert_resource(WaveCount(0));
    commands.insert_resource(SelectedCell(Some((ROWS / 2, COLS / 2))));
    commands.insert_resource(HoverCell(None));
    commands.insert_resource(HeldBuilding(None));
    commands.insert_resource(PanelsOpen::default());
    commands.insert_resource(KeyControl::default());
    commands.insert_resource(MatchStats::default());
    // pooly: jejich entity byly smazany, setup je vytvori znovu
    commands.insert_resource(DamageNumberPool::default());
    commands.insert_resource(BulletPool::default());
    commands.insert_resource(CreepGrid::default());
    commands.insert_resource(ParticlePool::default());
    commands.insert_resource(BoltPool::default());
    commands.insert_resource(HealRingPool::default());
}

// test na PC: SCREENSHOT_AT="20,40" + SCREENSHOT_DIR=slozka ulozi screenshoty v danych sekundach zapasu
// (SCREENSHOT_VIEW=bot = kamera na lajne bota; SCREENSHOT_CAM_Y=-90 = kamera posunuta dolu, napr. na Special budovy pod cilem;
//  0,5 s pred snimkem se vybere vlastni vez, at je videt kruh dosahu)
fn dev_screenshot_system(
    mut commands: Commands,
    time: Res<Time>,
    mut start: Local<Option<f32>>,
    mut done: Local<usize>,
    mut view: ResMut<ViewSide>,
    mut cam: Query<&mut Transform, With<Camera2d>>,
    mut selected: ResMut<SelectedCell>,
    towers: Query<&Tower>,
) {
    let Ok(at) = std::env::var("SCREENSHOT_AT") else { return; };
    let times: Vec<f32> = at.split(',').filter_map(|t| t.trim().parse().ok()).collect();
    let t0 = *start.get_or_insert(time.elapsed_secs());
    let t = time.elapsed_secs() - t0;
    if std::env::var("SCREENSHOT_VIEW").map_or(false, |v| v == "bot") && view.0 != Side::Bot {
        view.0 = Side::Bot;
        if let Ok(mut tf) = cam.get_single_mut() { tf.translation.x = Side::Bot.lane_x(); }
    }
    if let Some(y) = std::env::var("SCREENSHOT_CAM_Y").ok().and_then(|v| v.parse::<f32>().ok()) {
        if let Ok(mut tf) = cam.get_single_mut() { tf.translation.y = y; }
    }
    let Some(&next) = times.get(*done) else { return; };
    if t >= next - 0.5 {
        if let Some(tw) = towers.iter().find(|tw| tw.side == view.0 && tw.range > 0.0) { if view.0 == Side::Player { selected.0 = Some((tw.row, tw.col)); } }
    }
    if t >= next {
        let dir = std::env::var("SCREENSHOT_DIR").unwrap_or_else(|_| ".".into());
        let path = format!("{}/shot_{}.png", dir, *done);
        println!("SCREENSHOT {}", path);
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(path));
        *done += 1;
    }
}

// test na PC: s promennou prostredi AUTOPLAY=1 se preskoci menu a rovnou zacne zapas
// (AUTOPLAY=test = rovnou TEST rezim, AUTOPLAY=solo = rovnou SOLO; SOLO s AUTOPLAY_BOTH=1 hraje za hrace bot)
// GAME_SPEED=4 = hra bezi 4x rychleji (testy ekonomiky bot proti botovi)
#[derive(Resource)]
struct AutoplayRun {
    started_real: std::time::Instant,
    started_game_seconds: f32,
    timeout: std::time::Duration,
    exit_on_game_over: bool,
}

pub(crate) fn dev_cheat_enabled() -> bool {
    cfg!(debug_assertions) && std::env::var("DEV_CHEAT").as_deref() == Ok("1")
}

fn should_show_cheat(mode: GameMode, dev_cheat: bool) -> bool {
    !mode.is_test() && dev_cheat
}

fn autoplay_system(
    mut commands: Commands,
    mut next: ResMut<NextState<AppState>>,
    mut mode: ResMut<GameMode>,
    mut time: ResMut<Time<Virtual>>,
) {
    if let Some(speed) = std::env::var("GAME_SPEED").ok().and_then(|v| v.parse::<f32>().ok()) {
        time.set_relative_speed(speed);
        time.set_max_delta(std::time::Duration::from_millis(1000));
    }
    let Ok(v) = std::env::var("AUTOPLAY") else { return; };
    if v == "deck" { next.set(AppState::DeckSelect); return; } // rovnou obrazovka BALICEK (kontrola vzhledu)
    if v == "test" { *mode = GameMode::Test; }
    if v == "solo" { *mode = GameMode::Solo; }
    let exit_on_game_over = std::env::var("AUTOPLAY_EXIT_ON_GAME_OVER")
        .map_or(false, |value| value == "1");
    let timeout = match std::env::var("AUTOPLAY_TIMEOUT_SECS") {
        Ok(value) => match value.parse::<u64>() {
            Ok(seconds) if seconds > 0 => std::time::Duration::from_secs(seconds),
            _ => {
                eprintln!("Neplatne AUTOPLAY_TIMEOUT_SECS={value}; pouzivam 600 s.");
                std::time::Duration::from_secs(600)
            }
        },
        Err(_) => std::time::Duration::from_secs(600),
    };
    commands.insert_resource(AutoplayRun {
        started_real: std::time::Instant::now(),
        started_game_seconds: time.elapsed_secs(),
        timeout,
        exit_on_game_over,
    });
    next.set(AppState::Playing);
}

fn smoke_end_reason(mode: GameMode, winner: Side, wave: &WaveCount, stats: &MatchStats) -> &'static str {
    if mode == GameMode::Solo && winner == Side::Player {
        "solo_cleared"
    } else if stats.sudden_death {
        "sudden_death_leak"
    } else if wave.0 >= wave_def::LAST_WAVE {
        "last_wave_tiebreak"
    } else {
        "lives_exhausted"
    }
}

fn autoplay_exit_system(
    run: Option<Res<AutoplayRun>>,
    over: Res<MatchOver>,
    mode: Res<GameMode>,
    wave: Res<WaveCount>,
    stats: Res<MatchStats>,
    time: Res<Time>,
    mut app_exit: EventWriter<AppExit>,
) {
    let Some(run) = run else { return; };
    if !run.exit_on_game_over { return; }

    let real_seconds = run.started_real.elapsed().as_secs_f32();
    let game_seconds = (time.elapsed_secs() - run.started_game_seconds).max(0.0);
    if let Some(winner) = over.0 {
        let first_leak = stats.first_leak.map_or_else(
            || "none".to_string(),
            |leak| format!(
                "wave{}:{:?}@game{:.2}s",
                leak.wave,
                leak.side,
                (leak.game_seconds - run.started_game_seconds).max(0.0)
            ),
        );
        println!(
            "SMOKE_RESULT mode={:?} wave={} winner={:?} reason={} game_seconds={:.2} real_seconds={:.2} first_leak={}",
            *mode,
            wave.0,
            winner,
            smoke_end_reason(*mode, winner, &wave, &stats),
            game_seconds,
            real_seconds,
            first_leak
        );
        app_exit.send(AppExit::Success);
    } else if real_seconds >= run.timeout.as_secs_f32() {
        eprintln!(
            "SMOKE_TIMEOUT mode={:?} wave={} game_seconds={:.2} real_seconds={:.2} timeout_real_seconds={}",
            *mode,
            wave.0,
            game_seconds,
            real_seconds,
            run.timeout.as_secs()
        );
        app_exit.send(AppExit::error());
    }
}

fn start_restarted_game(mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Playing);
}

fn setup(
    mut commands: Commands,
    mut sides: ResMut<Sides>,
    mut held: ResMut<HeldBuilding>,
    deck: Res<Deck>,
    mode: Res<GameMode>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut range_mats: ResMut<Assets<fx::RangeMaterial>>,
    shape_images: Res<shapes::ShapeImages>,
) {
    // kamera se spousti uz v menu (menu::spawn_camera)
    for st in sides.0.iter_mut() { st.path.dist = compute_path(&st.grid.blocked); }
    // balicky: hrac ma svuj z menu, bot si nahodne vybere 5 ze vsech vezi
    // TEST: k dispozici vsechny veze a neomezene penize
    let test = mode.is_test();
    // poradi v nabidce stavby: damage, DoT, slow; v TESTu navic po frakcich (kazda frakce = jeden radek), Special na konci
    let player_deck: Vec<u8> = if test {
        let all: Vec<u8> = constants::ALL_TOWERS.iter().map(|t| t.0).collect();
        let mut by_role = deck::sorted_by_role(&all);
        by_role.sort_by_key(|&k| tower_def::faction_of(k).unwrap_or(usize::MAX)); // stabilni: uvnitr frakce zustane poradi roli
        by_role
    } else {
        deck::sorted_by_role(&deck.0)
    };
    {
        let st = sides.get_mut(Side::Player);
        st.deck = player_deck.clone();
        if test { st.gold = TEST_GOLD; st.diamonds = TEST_DIAMONDS; }
    }
    held.0 = player_deck.first().copied();
    println!("Rezim zapasu: {:?}", *mode);
    {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        let mut basic: Vec<u8> = constants::ALL_TOWERS.iter().map(|t| t.0).filter(|kind| !constants::is_special_tower(*kind)).collect();
        let mut special: Vec<u8> = constants::ALL_TOWERS.iter().map(|t| t.0).filter(|kind| constants::is_special_tower(*kind)).collect();
        basic.shuffle(&mut rng);
        special.shuffle(&mut rng);
        basic.truncate(constants::DECK_BASIC_SIZE);
        special.truncate(constants::DECK_SPECIAL_SIZE);
        let mut all = basic;
        all.extend(special);
        all.shuffle(&mut rng);
        if mode.has_bot() { println!("Balicek hrace {:?}, bota {:?}", deck.0, all); }
        sides.get_mut(Side::Bot).deck = all;
    }

    // dve lajny: hracova a bota (posunuta o SIDE_OFFSET_X); bot ma lehce cervenejsi pozadi
    // SOLO a TEST: jen vlastni hraci pole (bot neni)
    for &side in mode.lanes() {
        let lane_x = side.lane_x();
        let bg = if side == Side::Player { Color::srgb(0.16, 0.16, 0.18) } else { Color::srgb(0.2, 0.15, 0.16) };
        commands.spawn((
            Sprite { color: bg, custom_size: Some(Vec2::new(LANE_W, LANE_H)), ..default() },
            Transform::from_xyz(lane_x, LANE_Y, -10.0),
        ));

        for r in 0..ROWS {
            for c in 0..COLS {
                let pos = grid_to_world(side, r, c);
                let is_extra = r < FINISH_EXTRA_ROWS;
                commands.spawn((
                    Sprite {
                        color: if is_extra { Color::srgba(0.18, 0.18, 0.2, 0.5) } else { Color::srgba(0.22, 0.22, 0.24, 0.6) },
                        custom_size: Some(Vec2::new(CELL - 3.0, CELL - 3.0)),
                        ..default()
                    },
                    Transform::from_xyz(pos.x, pos.y, -9.0),
                ));
            }
        }

        let left = lane_x - LANE_W / 2.0;
        let bottom = LANE_Y - LANE_H / 2.0;
        for c in 0..=COLS {
            let x = left + c as f32 * CELL;
            commands.spawn((Sprite { color: Color::srgba(0.35, 0.35, 0.38, 0.6), custom_size: Some(Vec2::new(2.0, LANE_H)), ..default() }, Transform::from_xyz(x, LANE_Y, -8.5), GridLine));
        }
        for r in 0..=ROWS {
            let y = bottom + r as f32 * CELL;
            commands.spawn((Sprite { color: Color::srgba(0.35, 0.35, 0.38, 0.6), custom_size: Some(Vec2::new(LANE_W, 2.0)), ..default() }, Transform::from_xyz(lane_x, y, -8.5), GridLine));
        }

        commands.spawn((Sprite { color: Color::srgb(0.4, 0.4, 0.45), custom_size: Some(Vec2::new(4.0, LANE_H)), ..default() }, Transform::from_xyz(lane_x - LANE_W / 2.0, LANE_Y, -8.0)));
        commands.spawn((Sprite { color: Color::srgb(0.4, 0.4, 0.45), custom_size: Some(Vec2::new(4.0, LANE_H)), ..default() }, Transform::from_xyz(lane_x + LANE_W / 2.0, LANE_Y, -8.0)));
        commands.spawn((Sprite { color: Color::srgb(0.4, 0.4, 0.45), custom_size: Some(Vec2::new(LANE_W, 4.0)), ..default() }, Transform::from_xyz(lane_x, LANE_Y + LANE_H / 2.0, -8.0)));
        commands.spawn((Sprite { color: Color::srgb(0.3, 0.3, 0.35), custom_size: Some(Vec2::new(LANE_W, 4.0)), ..default() }, Transform::from_xyz(lane_x, LANE_Y - LANE_H / 2.0, -8.0)));

        // nadpis nad lajnou, at je jasne, ci je
        let title = match *mode {
            GameMode::Test => "TEST",
            GameMode::Solo => "SOLO",
            GameMode::VsBot => if side == Side::Player { "TY" } else { "BOT" },
        };
        commands.spawn((Text2d::new(title), TextFont { font_size: 22.0, ..default() }, TextColor(Color::srgba(1.0, 1.0, 1.0, 0.5)), Transform::from_xyz(lane_x, LANE_Y + LANE_H / 2.0 + 24.0, -7.0)));
    }

    // zelena cilova cara (2 radky nad spodkem) odstranena - cilem je spodni okraj lajny

    // hover highlight
    commands.spawn((Sprite { color: Color::srgba(0.9, 0.9, 0.9, 0.18), custom_size: Some(Vec2::new(CELL - 2.0, CELL - 2.0)), ..default() }, Transform::from_xyz(0.0, 0.0, 7.0), HoverHighlight, Visibility::Hidden));
    // vybrane policko (po kliknuti/klepnuti zustane zvyraznene): zluta vypln + ramecek; pozici nastavuje selection_marker_system
    commands.spawn((
        Sprite { color: Color::srgba(1.0, 0.9, 0.2, 0.22), custom_size: Some(Vec2::new(CELL - 2.0, CELL - 2.0)), ..default() },
        Transform::from_xyz(0.0, 0.0, 7.1),
        Visibility::Hidden,
        SelectionMarker,
    )).with_children(|p| {
        let half = (CELL - 2.0) / 2.0;
        let t = 3.0;
        let c = Color::srgb(1.0, 0.9, 0.2);
        for (x, y, w, h) in [(0.0, half, CELL - 2.0, t), (0.0, -half, CELL - 2.0, t), (-half, 0.0, t, CELL - 2.0), (half, 0.0, t, CELL - 2.0)] {
            p.spawn((Sprite { color: c, custom_size: Some(Vec2::new(w, h)), ..default() }, Transform::from_xyz(x, y, 0.1)));
        }
    });

    // kruh dosahu veze (bily) a kruh dosahu po upgradu (zeleny, ukaze se pri najeti na UPGRADE)
    let ring_mesh = meshes.add(Annulus::new(0.994, 1.0));
    // kruh dosahu = shader (assets/shaders/range.wgsl) na ctverci 1x1, velikost pres scale (2 x polomer)
    let range_mat = range_mats.add(fx::RangeMaterial { params: fx::range_params(Color::srgba(1.0, 1.0, 1.0, 0.9), 100.0) });
    commands.spawn((Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))), MeshMaterial2d(range_mat), Transform::from_xyz(0.0, 0.0, 3.0), Visibility::Hidden, RangeRing));
    commands.spawn((Mesh2d(ring_mesh), MeshMaterial2d(materials.add(ColorMaterial::from_color(Color::srgba(0.3, 1.0, 0.3, 0.8)))), Transform::from_xyz(0.0, 0.0, 3.1), Visibility::Hidden, RangeRingNext));

    // === TOP UI ===
    // na uzke obrazovce telefonu se ctyri texty do jednoho radku nevejdou (text pretekal pres sebe i pres radek s kolem),
    // proto jsou dve radky: nahore gold + diamanty, dole zivoty + vlna; vyska listy je na ne dimenzovana
    commands.spawn((Node { width: Val::Percent(100.0), height: Val::Px(60.0), position_type: PositionType::Absolute, top: Val::Px(SAFE_TOP), left: Val::Px(0.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), padding: UiRect::all(Val::Px(6.0)), align_items: AlignItems::Start, ..default() }, BackgroundColor(Color::srgba(0.1, 0.1, 0.12, 0.95)))).with_children(|p| {
        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
            // pocet goldu velky a zluty, at je porad videt, kolik G mam
            row.spawn((Text::new("G: 150"), TextFont { font_size: 22.0, ..default() }, TextColor(Color::srgb(1.0, 0.85, 0.2)), GoldText));
            row.spawn((Text::new("Diamonds: 0"), TextFont { font_size: 12.0, ..default() }, TextColor(Color::WHITE), DiamondText));
        });
        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
            row.spawn((Text::new(if mode.has_bot() { "Zivoty: 15 | Bot: 15" } else { "Zivoty: 15" }), TextFont { font_size: 12.0, ..default() }, TextColor(Color::WHITE), LivesText));
            row.spawn((Text::new("Vlna: 0"), TextFont { font_size: 12.0, ..default() }, TextColor(Color::WHITE), WaveText));
        });
    });

    // === LEFT TOP pod tim co uz tam je - odpocet + pause ===
    commands.spawn((Node {
        position_type: PositionType::Absolute,
        top: Val::Px(66.0 + SAFE_TOP),
        left: Val::Px(8.0),
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(10.0),
        align_items: AlignItems::Center,
        padding: UiRect::all(Val::Px(6.0)),
        ..default()
    }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)))).with_children(|p| {
        p.spawn((Text::new("Next: 8s"), TextFont { font_size: 16.0, ..default() }, TextColor(Color::srgb(0.9,0.9,0.3)), WaveTimerText));
        p.spawn((
            Button,
            Node { width: Val::Px(70.0), height: Val::Px(30.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgb(0.3, 0.3, 0.35)),
            PauseButtonUI,
        )).with_children(|pp| {
            pp.spawn((Text::new("PAUSE"), TextFont { font_size: 12.0, ..default() }, TextColor(Color::WHITE)));
        });
    });

    // === vpravo nahore - prepnout pohled na lajnu soupere a zpet (nebo klavesa Tab); v SOLO a testu souper neni ===
    if mode.has_bot() { commands.spawn((
        Button,
        Node { position_type: PositionType::Absolute, top: Val::Px(68.0 + SAFE_TOP), right: Val::Px(8.0), width: Val::Px(64.0), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        BackgroundColor(Color::srgb(0.55, 0.2, 0.2)),
        SwitchViewButton,
    )).with_children(|p| {
        p.spawn((Text::new("SOUPER"), TextFont { font_size: 12.0, ..default() }, TextColor(Color::WHITE), TextLayout::new_with_justify(JustifyText::Center), SwitchViewLabel));
    }); }

    // === LEFT TOP pod odpoctem vlny - za kolik s prijde income (v zavorce celkovy income); v testu nema smysl ===
    if !test { commands.spawn((Node {
        position_type: PositionType::Absolute,
        	top: Val::Px(114.0 + SAFE_TOP),
        left: Val::Px(8.0),
        padding: UiRect::all(Val::Px(6.0)),
        ..default()
    }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)))).with_children(|p| {
        p.spawn((Text::new("Income za 7s: +3"), TextFont { font_size: 14.0, ..default() }, TextColor(Color::srgb(0.5, 0.9, 0.5)), IncomeText));
    }); }

    // === CHEAT (vlevo nahore pod income): kazde stisknuti prida +50 do income (gold za tik); jen pro testovani ===
    // v TEST rezimu je na jeho miste VLNA: posle dalsi automatickou vlnu na vlastni lajnu
    let cheat_node = Node { position_type: PositionType::Absolute, left: Val::Px(8.0), top: Val::Px(if test { 114.0 + SAFE_TOP } else { 154.0 }), width: Val::Px(64.0), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
    if test {
        commands.spawn((Button, cheat_node, BackgroundColor(Color::srgb(0.55, 0.25, 0.6)), TestWaveButton)).with_children(|p| {
            p.spawn((Text::new("VLNA\n+1"), TextFont { font_size: 12.0, ..default() }, TextColor(Color::WHITE), TextLayout::new_with_justify(JustifyText::Center)));
        });
    } else if should_show_cheat(*mode, dev_cheat_enabled()) {
        commands.spawn((Button, cheat_node, BackgroundColor(Color::srgb(0.6, 0.15, 0.6)), CheatButton)).with_children(|p| {
            p.spawn((Text::new("CHEAT\n+50"), TextFont { font_size: 11.0, ..default() }, TextColor(Color::WHITE)));
        });
    }

    // === S (vpravo dole) - otevre panel jednotek ===
    commands.spawn((
        Button,
        Node { position_type: PositionType::Absolute, right: Val::Px(16.0), bottom: Val::Px(24.0 + SAFE_BOTTOM), width: Val::Px(64.0), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        BackgroundColor(Color::srgb(0.7, 0.3, 0.1)),
        SendToggleButton,
    )).with_children(|p| {
        p.spawn((Text::new("S"), TextFont { font_size: 22.0, ..default() }, TextColor(Color::WHITE)));
    });

    // panel jednotek - nad S, dva sloupce po 5 viditelnych radcich, posouva se koleckem / tahem prstu (send_panel_scroll_system)
    commands.spawn((Node {
        position_type: PositionType::Absolute,
        right: Val::Px(16.0),
        bottom: Val::Px(96.0 + SAFE_BOTTOM),
        width: Val::Px(134.0),
        height: Val::Px(344.0),
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        align_content: AlignContent::FlexStart,
        column_gap: Val::Px(6.0),
        row_gap: Val::Px(6.0),
        overflow: Overflow::scroll_y(),
        display: Display::None,
        ..default()
    }, SendPanel)).with_children(|p| {
        for kind in 1..=wave_def::SEND_COUNT { // GDD 4.4: 10 jednotek od nejlevnejsi
            let def = wave_def::send_def(kind);
            let image = wave_def::creep_def(def.creep).image;
            let (display_name, font_size) = match kind {
                6 => ("Forward This\nto Two People", 7.0),
                9 => ("Attachment_\nFINAL_final.zip", 7.0),
                _ => (def.name, 8.0),
            };
            p.spawn((
                Button,
                Node { width: Val::Px(64.0), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() },
                BackgroundColor(Color::srgb(0.2, 0.2, 0.22)),
                SendPanelItem(kind),
            )).with_children(|pp| {
                pp.spawn((ImageNode::new(asset_server.load(image)), Node { width: Val::Px(30.0), height: Val::Px(30.0), ..default() }));
                pp.spawn((Node { width: Val::Percent(100.0), ..default() }, Text::new(format!("{}\n{}g +{}", display_name, def.cost, def.income)), TextFont { font_size, ..default() }, TextColor(Color::WHITE), TextLayout::new_with_justify(JustifyText::Center)));
            });
        }
    });

    // === hlaska hlidace (dole nad tlacitky), na zacatku skryta; ukazuje ji guardian_dispatch_system ===
    commands.spawn((
        Node { position_type: PositionType::Absolute, bottom: Val::Px(100.0 + SAFE_BOTTOM), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() },
        Visibility::Hidden,
        GuardianMsg { timer: Timer::from_seconds(4.0, TimerMode::Once) },
    )).with_children(|p| {
        p.spawn((Node { padding: UiRect::all(Val::Px(10.0)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)))).with_children(|pp| {
            pp.spawn((Text::new(""), TextFont { font_size: 18.0, ..default() }, TextColor(Color::srgb(1.0, 0.85, 0.2)), GuardianMsgText));
        });
    });

    // === okno potvrzeni prodeje (uprostred obrazovky), na zacatku skryte ===
    commands.spawn((Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        top: Val::Percent(40.0),
        width: Val::Px(260.0),
        margin: UiRect { left: Val::Px(-130.0), ..default() },
        padding: UiRect::all(Val::Px(14.0)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(12.0),
        display: Display::None,
        ..default()
    }, BackgroundColor(Color::srgba(0.05, 0.05, 0.07, 0.95)), BorderColor(Color::srgb(0.8, 0.3, 0.2)), GlobalZIndex(50), SellConfirmRoot)).with_children(|p| {
        p.spawn((Text::new(""), TextFont { font_size: 15.0, ..default() }, TextColor(Color::WHITE), SellConfirmText));
        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), ..default() }).with_children(|row| {
            for (label, col, yes) in [("ANO (Enter)", Color::srgb(0.75, 0.2, 0.15), true), ("NE (Esc)", Color::srgb(0.3, 0.3, 0.35), false)] {
                let mut b = row.spawn((
                    Button,
                    Node { width: Val::Px(110.0), height: Val::Px(44.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    BackgroundColor(col),
                ));
                if yes { b.insert(SellYesButton); } else { b.insert(SellNoButton); }
                b.with_children(|bb| { bb.spawn((Text::new(label), TextFont { font_size: 13.0, ..default() }, TextColor(Color::WHITE))); });
            }
        });
    });

    // === pause menu ===
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(14.0),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.78)),
        GlobalZIndex(100),
        PauseMenuRoot,
    )).with_children(|p| {
        p.spawn((Text::new("PAUZA"), TextFont { font_size: 38.0, ..default() }, TextColor(Color::WHITE)));
        p.spawn((Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(10.0),
            ..default()
        }, PauseOptionsRoot)).with_children(|options| {
            for (label, action, color) in [
                ("POKRACOVAT", None, Color::srgb(0.15, 0.55, 0.25)),
                ("RESTART", Some(PauseAction::Restart), Color::srgb(0.55, 0.35, 0.12)),
                ("MENU", Some(PauseAction::Menu), Color::srgb(0.25, 0.35, 0.55)),
                ("KONEC", Some(PauseAction::Exit), Color::srgb(0.6, 0.2, 0.15)),
            ] {
                let mut button = options.spawn((
                    Button,
                    Node { width: Val::Px(220.0), height: Val::Px(52.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    BackgroundColor(color),
                ));
                if let Some(action) = action {
                    button.insert(PauseMenuButton(action));
                } else {
                    button.insert(PauseResumeButton);
                }
                button.with_children(|label_parent| {
                    label_parent.spawn((Text::new(label), TextFont { font_size: 18.0, ..default() }, TextColor(Color::WHITE)));
                });
            }
        });
        p.spawn((Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(12.0),
            display: Display::None,
            ..default()
        }, PauseConfirmRoot)).with_children(|confirm| {
            confirm.spawn((Text::new("Opravdu?"), TextFont { font_size: 20.0, ..default() }, TextColor(Color::WHITE), PauseConfirmText));
            confirm.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), ..default() }).with_children(|row| {
                for (label, color, yes) in [
                    ("ANO", Color::srgb(0.65, 0.2, 0.15), true),
                    ("NE", Color::srgb(0.3, 0.3, 0.35), false),
                ] {
                    let mut button = row.spawn((
                        Button,
                        Node { width: Val::Px(100.0), height: Val::Px(44.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                        BackgroundColor(color),
                    ));
                    if yes { button.insert(PauseConfirmYesButton); } else { button.insert(PauseConfirmNoButton); }
                    button.with_children(|label_parent| {
                        label_parent.spawn((Text::new(label), TextFont { font_size: 16.0, ..default() }, TextColor(Color::WHITE)));
                    });
                }
            });
        });
    });

    // === nad tlacitky dole uprostred - staty vybrane veze / co postavi POSTAVIT ===
    commands.spawn((Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        bottom: Val::Px(96.0 + SAFE_BOTTOM),
        width: Val::Px(240.0),
        margin: UiRect { left: Val::Px(-120.0), ..default() },
        padding: UiRect::all(Val::Px(8.0)),
        display: Display::None,
        ..default()
    }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)), TowerInfoPanel)).with_children(|p| {
        p.spawn((Text::new(""), TextFont { font_size: 11.0, ..default() }, TextColor(Color::WHITE), TowerInfoText));
    });

    // nabidka vezi k postaveni: Basic veze z balicku hrace a za nimi jeho Special budovy (skryte do prvniho
    // diamantu, pak uz zustanou; viz special_slots.rs). V TEST rezimu radky po 6 (jedna frakce na radek).
    let basic_kinds: Vec<u8> = player_deck.iter().copied().filter(|k| !constants::is_special_tower(*k)).collect();
    let special_kinds = special_slots::deck_specials(&player_deck);
    let per_row = if test { 6 } else { basic_kinds.len().max(1) };
    let panel_w = special_slots::build_panel_width(per_row);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            bottom: Val::Px(98.0 + SAFE_BOTTOM),
            width: Val::Px(panel_w),
            margin: UiRect { left: Val::Px(-panel_w / 2.0), ..default() },
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            padding: UiRect::all(Val::Px(6.0)),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
        GlobalZIndex(20),
        BuildTowerPanel,
    )).with_children(|panel| {
        for kinds in [&basic_kinds] {
            if kinds.is_empty() { continue; }
            panel.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                column_gap: Val::Px(6.0),
                ..default()
            }).with_children(|row| {
                for &kind in kinds.iter() {
                    // tlacitko = tvar veze (barvu tvaru a pozadi nastavuje build_menu_display podle goldu)
                    row.spawn((
                        Button,
                        Node { width: Val::Px(44.0), height: Val::Px(40.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                        BackgroundColor(Color::srgb(0.14, 0.14, 0.16)),
                        BuildTowerButton(kind),
                    )).with_children(|button| {
                        shapes::spawn_shape_icon(button, &shape_images, kind, 38.0, components::BuildTowerShape(kind));
                    });
                }
                for &kind in special_kinds.iter() {
                    row.spawn((
                        Button,
                        Node { width: Val::Px(44.0), height: Val::Px(40.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: Display::None, ..default() },
                        BackgroundColor(Color::srgb(0.14, 0.14, 0.16)),
                        components::BuildSpecialButton(kind),
                    )).with_children(|button| {
                        shapes::spawn_shape_icon(button, &shape_images, kind, 28.0, components::BuildSpecialShape(kind));
                        button.spawn((Text::new(""), TextFont { font_size: 9.0, ..default() }, TextColor(Color::WHITE), components::BuildSpecialRank(kind)));
                    });
                }
            });
        }
    });

    // === dole uprostred - POSTAVIT (zelena, prazdne policko) / PRODAT (cervena, vez); jen kdyz je vybrane policko ===
    commands.spawn((Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        bottom: Val::Px(24.0 + SAFE_BOTTOM),
        margin: UiRect { left: Val::Px(-68.0), ..default() },
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(8.0),
        display: Display::None,
        ..default()
    }, TowerActionPanel)).with_children(|p| {
        p.spawn((
            Button,
            Node { width: Val::Px(64.0), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgb(0.15, 0.6, 0.2)),
            UpgradeButton,
        )).with_children(|pp| {
            pp.spawn((Text::new("POSTAVIT"), TextFont { font_size: 10.0, ..default() }, TextColor(Color::WHITE), UpgradeLabel));
        });
        p.spawn((
            Button,
            Node { width: Val::Px(64.0), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgb(0.75, 0.2, 0.15)),
            SellButton,
        )).with_children(|pp| {
            pp.spawn((Text::new("PRODAT"), TextFont { font_size: 10.0, ..default() }, TextColor(Color::WHITE), SellLabel));
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct CapturedExit(Option<AppExit>);

    fn capture_app_exit(mut events: EventReader<AppExit>, mut captured: ResMut<CapturedExit>) {
        for event in events.read() {
            captured.0 = Some(event.clone());
        }
    }

    #[test]
    fn smoke_end_reason_distinguishes_lives_tiebreak_and_sudden_death() {
        let stats = MatchStats::default();
        assert_eq!(smoke_end_reason(GameMode::VsBot, Side::Bot, &WaveCount(1), &stats), "lives_exhausted");
        assert_eq!(smoke_end_reason(GameMode::Solo, Side::Player, &WaveCount(wave_def::LAST_WAVE), &stats), "solo_cleared");
        assert_eq!(
            smoke_end_reason(GameMode::VsBot, Side::Player, &WaveCount(wave_def::LAST_WAVE), &stats),
            "last_wave_tiebreak"
        );
        let mut sudden = MatchStats::default();
        sudden.sudden_death = true;
        assert_eq!(
            smoke_end_reason(GameMode::VsBot, Side::Bot, &WaveCount(wave_def::LAST_WAVE), &sudden),
            "sudden_death_leak"
        );
    }

    #[test]
    fn normal_match_does_not_expose_the_debug_cheat() {
        assert!(!should_show_cheat(GameMode::VsBot, false));
        assert!(!should_show_cheat(GameMode::Test, true));
        assert!(should_show_cheat(GameMode::VsBot, true));
    }

    #[test]
    fn test_to_menu_to_vs_bot_resets_match_state_and_keeps_deck() {
        let mut sides = Sides::default();
        let player = sides.get_mut(Side::Player);
        player.gold = 1_000_000;
        player.diamonds = 999;
        player.lives = 0;
        player.income.amount = 500.0;
        player.grid.blocked[0][0] = true;
        player.builds = 12;

        let mut stats = MatchStats::default();
        stats.leaks = [9, 8];
        stats.sudden_death = true;

        let mut app = App::new();
        app.insert_resource(sides)
            .insert_resource(ViewSide(Side::Bot))
            .insert_resource(RoundState {
                phase: RoundPhase::Running,
                timer: Timer::from_seconds(0.0, TimerMode::Once),
                elapsed: 40.0,
            })
            .insert_resource(MatchOver(Some(Side::Bot)))
            .insert_resource(WavePaused(true))
            .insert_resource(PendingPauseAction(Some(PauseAction::Restart)))
            .insert_resource(WaveCount(wave_def::LAST_WAVE))
            .insert_resource(SelectedCell(None))
            .insert_resource(HoverCell(Some((0, 0))))
            .insert_resource(HeldBuilding(Some(4)))
            .insert_resource(PanelsOpen { build: true, send: true, build_target: Some((0, 0)) })
            .insert_resource(KeyControl { sell_confirm: Some((0, 0)) })
            .insert_resource(stats)
            .insert_resource(GameMode::Test)
            .insert_resource(Deck(vec![2, 3, 4, 5, 16, 17]))
            .insert_resource(NextState::<AppState>::default())
            .add_systems(Update, (cleanup_game, menu_button_system).chain());
        let stale_entity = app.world_mut().spawn((Transform::default(), Creep {
            is_boss: false,
            is_mega: false,
            base_radius: 10.0,
            speed_mul: 1.0,
            leak_cost: 1,
            kill_gold: 1,
        })).id();
        app.world_mut().spawn((
            Interaction::Pressed,
            MenuButton(MenuAction::PlayBot),
        ));

        app.update();

        let sides = app.world().resource::<Sides>();
        assert_eq!(sides.get(Side::Player).gold, constants::START_GOLD);
        assert_eq!(sides.get(Side::Player).diamonds, 0);
        assert_eq!(sides.get(Side::Player).lives, constants::START_LIVES);
        assert_eq!(sides.get(Side::Player).income.amount, wave_def::BASE_INCOME as f32);
        assert!(!sides.get(Side::Player).grid.blocked[0][0]);
        assert_eq!(sides.get(Side::Player).builds, 0);
        assert_eq!(sides.get(Side::Bot).gold, constants::START_GOLD);
        assert_eq!(app.world().resource::<MatchOver>().0, None);
        assert!(!app.world().resource::<WavePaused>().0);
        assert_eq!(app.world().resource::<WaveCount>().0, 0);
        assert_eq!(app.world().resource::<MatchStats>().leaks, [0, 0]);
        assert!(!app.world().resource::<MatchStats>().sudden_death);
        assert_eq!(app.world().resource::<ViewSide>().0, Side::Player);
        assert_eq!(app.world().resource::<GameMode>(), &GameMode::VsBot);
        assert_eq!(app.world().resource::<Deck>().0, vec![2, 3, 4, 5, 16, 17]);
        assert!(app.world().get_entity(stale_entity).is_err());
    }

    #[test]
    fn menu_solo_button_starts_a_solo_match_with_only_the_players_lane() {
        let mut app = App::new();
        app.insert_resource(GameMode::VsBot)
            .insert_resource(NextState::<AppState>::default())
            .add_systems(Update, menu_button_system);
        app.world_mut().spawn((Interaction::Pressed, MenuButton(MenuAction::PlaySolo)));

        app.update();

        let mode = *app.world().resource::<GameMode>();
        assert_eq!(mode, GameMode::Solo);
        assert_eq!(mode.lanes(), &[Side::Player]);
        assert!(matches!(app.world().resource::<NextState<AppState>>(), NextState::Pending(AppState::Playing)));
    }

    #[test]
    fn autoplay_smoke_exits_successfully_after_match_result() {
        let mut app = App::new();
        app.add_event::<AppExit>()
            .insert_resource(AutoplayRun {
                started_real: std::time::Instant::now(),
                started_game_seconds: 0.0,
                timeout: std::time::Duration::from_secs(60),
                exit_on_game_over: true,
            })
            .insert_resource(MatchOver(Some(Side::Bot)))
            .insert_resource(GameMode::VsBot)
            .insert_resource(WaveCount(1))
            .insert_resource(MatchStats::default())
            .insert_resource(Sides::default())
            .insert_resource(Time::<()>::default())
            .insert_resource(CapturedExit::default())
            .add_systems(Update, (autoplay_exit_system, capture_app_exit).chain());

        app.update();

        assert_eq!(
            app.world().resource::<CapturedExit>().0,
            Some(AppExit::Success)
        );
    }

    #[test]
    fn autoplay_smoke_reports_timeout_as_an_error() {
        let mut app = App::new();
        app.add_event::<AppExit>()
            .insert_resource(AutoplayRun {
                started_real: std::time::Instant::now() - std::time::Duration::from_secs(2),
                started_game_seconds: 0.0,
                timeout: std::time::Duration::from_secs(1),
                exit_on_game_over: true,
            })
            .insert_resource(MatchOver::default())
            .insert_resource(GameMode::VsBot)
            .insert_resource(WaveCount(1))
            .insert_resource(MatchStats::default())
            .insert_resource(Sides::default())
            .insert_resource(Time::<()>::default())
            .insert_resource(CapturedExit::default())
            .add_systems(Update, (autoplay_exit_system, capture_app_exit).chain());

        app.update();

        assert!(matches!(
            app.world().resource::<CapturedExit>().0,
            Some(AppExit::Error(_))
        ));
    }
}
