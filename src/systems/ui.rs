
use bevy::prelude::*;
use bevy::ecs::system::SystemParam;
use crate::components::{BuildSpecialButton, BuildTowerButton};
use crate::special_slots::{on_slot, special_help, SpecialSlot};
use crate::components::{GoldText, DiamondText, LivesText, WaveText, WaveTimerText, Side, GameOverRoot, GameOverMenuButton, GameOverContinueButton, PauseMenuRoot, PauseOptionsRoot, PauseConfirmRoot, PauseConfirmText, PauseMenuButton, PauseResumeButton, PauseConfirmYesButton, PauseConfirmNoButton};
use crate::resources::{Sides, WaveCount, RoundState, RoundPhase, WavePaused, MatchOver, GameMode};
use crate::wave_def::{wave_def, is_boss_wave, LAST_WAVE};
use crate::menu::{AppState, PendingPauseAction, PauseAction, PauseOutcome, resolve_pause_confirmation};

// zivoty v horni liste a na konci zapasu (bez bota jen moje)
fn lives_line(mode: GameMode, sides: &Sides) -> String {
    let mine = sides.get(Side::Player).lives;
    if mode.has_bot() { format!("Zivoty: {} | Bot: {}", mine, sides.get(Side::Bot).lives) } else { format!("Zivoty: {}", mine) }
}

// pravy horni ctverecek: vzdy zivoty soupere (bota) + kam tlacitko prepne
pub fn opponent_hp_system(
    sides: Res<Sides>,
    view: Res<crate::resources::ViewSide>,
    mut q: Query<&mut Text, With<crate::components::SwitchViewLabel>>,
) {
    let target = if view.0 == Side::Player { "SOUPER" } else { "MOJE" };
    let s = format!("{} [TAB]\nBOT\n{} HP", target, sides.get(Side::Bot).lives);
    for mut t in q.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
}

pub fn update_ui(
    sides: Res<Sides>,
    wave: Res<WaveCount>,
    mut q_esc: Query<&mut Text, (With<LivesText>, Without<GoldText>, Without<DiamondText>, Without<WaveText>, Without<WaveTimerText>)>,
    mut q_gold: Query<&mut Text, (With<GoldText>, Without<LivesText>, Without<DiamondText>, Without<WaveText>, Without<WaveTimerText>)>,
    mut q_diamond: Query<&mut Text, (With<DiamondText>, Without<GoldText>, Without<LivesText>, Without<WaveText>, Without<WaveTimerText>)>,
    mut q_wave: Query<&mut Text, (With<WaveText>, Without<GoldText>, Without<DiamondText>, Without<LivesText>, Without<WaveTimerText>)>,
    mode: Res<GameMode>,
) {
    if mode.is_test() {
        for mut t in q_gold.iter_mut() { if t.0 != "G: neomezene" { t.0 = "G: neomezene".to_string(); } }
        for mut t in q_diamond.iter_mut() { if t.0 != "Diamonds: neomezene" { t.0 = "Diamonds: neomezene".to_string(); } }
        for mut t in q_esc.iter_mut() { if t.0 != "TEST - zivoty se nepocitaji" { t.0 = "TEST - zivoty se nepocitaji".to_string(); } }
    } else {
        for mut t in q_gold.iter_mut() { t.0 = format!("G: {}", sides.get(Side::Player).gold); }
        for mut t in q_diamond.iter_mut() { t.0 = format!("Diamonds: {}", sides.get(Side::Player).diamonds); }
    }
    if sides.is_changed() && !mode.is_test() {
        let s = lives_line(*mode, &sides);
        for mut t in q_esc.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
    }
    if wave.is_changed() {
        let w = wave_def(wave.0.max(1));
        // kratke: jmeno bosse se do liste na telefon nevejde a text pak pretekal pres ostatni udaje
        let boss = w.boss.map_or(String::new(), |_| " BOSS".to_string());
        let sd = if wave.0 > LAST_WAVE { " SD" } else { "" };
        for mut t in q_wave.iter_mut() { t.0 = format!("Vlna: {}/{} {}HP{}{}", wave.0, LAST_WAVE, w.small.2 as i32, boss, sd); }
    }
}

// odpocet vlevo nahore: stavba / pauza do dalsiho kola / bezici kolo
pub fn update_wave_timer(
    round: Res<RoundState>,
    paused: Res<WavePaused>,
    wave: Res<WaveCount>,
    over: Res<MatchOver>,
    mut q_timer: Query<&mut Text, (With<WaveTimerText>, Without<GoldText>, Without<DiamondText>, Without<WaveText>, Without<LivesText>)>,
    mode: Res<GameMode>,
) {
    let remaining = round.timer.remaining_secs().ceil().max(0.0);
    let s = if mode.is_test() {
        if paused.0 { "TEST - PAUZA".to_string() } else { "TEST REZIM".to_string() }
    } else if over.0.is_some() {
        "KONEC ZAPASU".to_string()
    } else if paused.0 {
        "PAUZA".to_string()
    } else {
        match round.phase {
            RoundPhase::Pause if wave.0 == 0 => format!("Stavba: {:.0}s", remaining),
            RoundPhase::Pause => {
                let boss = if is_boss_wave(wave.0 + 1) { " (BOSS!)" } else { "" };
                format!("Dalsi kolo za {:.0}s{}", remaining, boss)
            }
            RoundPhase::Running => format!("Kolo {} - posilej!", wave.0),
        }
    };
    for mut t in q_timer.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
}

// konec zapasu: zastavit hru a ukazat VYHRA / PROHRA s tlacitkem zpet do menu
pub fn game_over_system(
    mut commands: Commands,
    over: Res<MatchOver>,
    mut paused: ResMut<WavePaused>,
    sides: Res<Sides>,
    q_root: Query<(), With<GameOverRoot>>,
    mode: Res<GameMode>,
) {
    let Some(winner) = over.0 else { return; };
    if !q_root.is_empty() { return; }
    paused.0 = true;
    let (title, color) = if winner == Side::Player { ("VYHRA!", Color::srgb(0.3, 0.9, 0.35)) } else { ("PROHRA", Color::srgb(0.95, 0.3, 0.3)) };
    let score = lives_line(*mode, &sides);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(18.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        GlobalZIndex(100),
        GameOverRoot,
    )).with_children(|p| {
        p.spawn((Text::new(title), TextFont { font_size: 48.0, ..default() }, TextColor(color)));
        p.spawn((Text::new(score), TextFont { font_size: 18.0, ..default() }, TextColor(Color::WHITE)));
        // SOLO po prohre: hrat dal s plnymi zivoty
        if *mode == GameMode::Solo && winner != Side::Player {
            p.spawn((
                Button,
                Node { width: Val::Px(180.0), height: Val::Px(56.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgb(0.15, 0.55, 0.25)),
                GameOverContinueButton,
            )).with_children(|pp| {
                pp.spawn((Text::new("POKRACOVAT"), TextFont { font_size: 20.0, ..default() }, TextColor(Color::WHITE)));
            });
        }
        p.spawn((
            Button,
            Node { width: Val::Px(180.0), height: Val::Px(56.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgb(0.25, 0.35, 0.55)),
            GameOverMenuButton,
        )).with_children(|pp| {
            pp.spawn((Text::new("MENU"), TextFont { font_size: 20.0, ..default() }, TextColor(Color::WHITE)));
        });
    });
}

// POKRACOVAT (SOLO): zapas bezi dal tam, kde skoncil (vlna, veze, gold i creepove zustavaji), zivoty se doplni
pub fn game_over_continue_system(
    mut commands: Commands,
    q: Query<&Interaction, (Changed<Interaction>, With<GameOverContinueButton>)>,
    mut over: ResMut<MatchOver>,
    mut paused: ResMut<WavePaused>,
    mut sides: ResMut<Sides>,
    q_root: Query<Entity, With<GameOverRoot>>,
) {
    if !q.iter().any(|i| *i == Interaction::Pressed) { return; }
    over.0 = None;
    paused.0 = false;
    sides.get_mut(Side::Player).lives = crate::constants::START_LIVES;
    for e in q_root.iter() { commands.entity(e).despawn_recursive(); }
    println!("SOLO: pokracovani po prohre, zivoty {}", crate::constants::START_LIVES);
}

pub fn game_over_button_system(
    q: Query<&Interaction, (Changed<Interaction>, With<GameOverMenuButton>)>,
    mut next: ResMut<NextState<AppState>>,
) {
    if q.iter().any(|i| *i == Interaction::Pressed) { next.set(AppState::Menu); }
}

pub fn pause_menu_system(
    mut paused: ResMut<WavePaused>,
    over: Res<MatchOver>,
    mut pending: ResMut<PendingPauseAction>,
    mut next: ResMut<NextState<AppState>>,
    mut app_exit: EventWriter<AppExit>,
    mut q_root: Query<&mut Node, (With<PauseMenuRoot>, Without<PauseOptionsRoot>, Without<PauseConfirmRoot>)>,
    mut q_options: Query<&mut Node, (With<PauseOptionsRoot>, Without<PauseConfirmRoot>)>,
    mut q_confirm: Query<&mut Node, (With<PauseConfirmRoot>, Without<PauseOptionsRoot>)>,
    mut q_text: Query<&mut Text, With<PauseConfirmText>>,
    q_actions: Query<(&Interaction, &PauseMenuButton), Changed<Interaction>>,
    q_resume: Query<&Interaction, (Changed<Interaction>, With<PauseResumeButton>)>,
    q_yes: Query<&Interaction, (Changed<Interaction>, With<PauseConfirmYesButton>)>,
    q_no: Query<&Interaction, (Changed<Interaction>, With<PauseConfirmNoButton>)>,
) {
    if over.0.is_some() {
        pending.0 = None;
    } else {
        for (interaction, button) in q_actions.iter() {
            if *interaction == Interaction::Pressed { pending.0 = Some(button.0); }
        }
        if q_no.iter().any(|interaction| *interaction == Interaction::Pressed) {
            pending.0 = None;
        }
        if q_resume.iter().any(|interaction| *interaction == Interaction::Pressed) {
            paused.0 = false;
            pending.0 = None;
        }
        if q_yes.iter().any(|interaction| *interaction == Interaction::Pressed) {
            if let Some(action) = pending.0 {
                match resolve_pause_confirmation(action, true) {
                    Some(PauseOutcome::Restart) => next.set(AppState::Restarting),
                    Some(PauseOutcome::Menu) => next.set(AppState::Menu),
                    Some(PauseOutcome::Exit) => { app_exit.send(AppExit::Success); }
                    None => {}
                }
                pending.0 = None;
            }
        }
    }

    let visible = paused.0 && over.0.is_none();
    if !visible { pending.0 = None; }
    for mut node in q_root.iter_mut() {
        node.display = if visible { Display::Flex } else { Display::None };
    }
    for mut node in q_options.iter_mut() {
        node.display = if visible && pending.0.is_none() { Display::Flex } else { Display::None };
    }
    for mut node in q_confirm.iter_mut() {
        node.display = if visible && pending.0.is_some() { Display::Flex } else { Display::None };
    }
    if let Some(action) = pending.0 {
        let text = match action {
            PauseAction::Restart => "Opravdu restartovat zapas?",
            PauseAction::Menu => "Opravdu odejit do menu?",
            PauseAction::Exit => "Opravdu ukoncit hru?",
        };
        for mut label in q_text.iter_mut() {
            if label.0 != text { label.0 = text.to_string(); }
        }
    }
}

// co ukazuje napoveda k vezim
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Help { Special(u8, Side), Choice(u8), Tower }

// napoveda je videt jen kdyz hrac na neco ukazuje, ma vybranou vlastni vez, nebo prave vybira vez ke stavbe
pub fn pick_help(hovered_special: Option<(u8, Side)>, hovered_choice: Option<u8>, selected_tower: bool, picked: Option<u8>) -> Option<Help> {
    if let Some((kind, side)) = hovered_special { Some(Help::Special(kind, side)) }
    else if let Some(kind) = hovered_choice { Some(Help::Choice(kind)) }
    else if selected_tower { Some(Help::Tower) }
    else { picked.map(Help::Choice) }
}

// na co hrac ukazuje: symbol Special budovy pod cilem, nebo tlacitko v nabidce stavby
#[derive(SystemParam)]
pub struct HelpPointer<'w, 's> {
    pointer: Res<'w, crate::resources::InputPointer>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform)>,
    slots: Query<'w, 's, (&'static SpecialSlot, &'static Transform)>,
    ui: Query<'w, 's, &'static Interaction, With<Button>>,
    build: Query<'w, 's, (&'static Interaction, &'static BuildTowerButton)>,
    special: Query<'w, 's, (&'static Interaction, &'static BuildSpecialButton)>,
}

impl HelpPointer<'_, '_> {
    fn special(&self) -> Option<(u8, Side)> {
        if let Some((_, b)) = self.special.iter().find(|(i, _)| **i != Interaction::None) { return Some((b.0, Side::Player)); }
        if self.ui.iter().any(|i| *i != Interaction::None) { return None; }
        let (Some(pos), Ok((camera, cam_tf))) = (self.pointer.pos, self.camera.get_single()) else { return None; };
        let world = camera.viewport_to_world_2d(cam_tf, pos).ok()?;
        self.slots.iter().find(|(_, tf)| on_slot(world, tf.translation.truncate())).map(|(s, _)| (s.kind, s.side))
    }

    fn choice(&self) -> Option<u8> {
        self.build.iter().find(|(i, _)| **i != Interaction::None).map(|(_, b)| b.0)
    }

    fn choice_pressed(&self) -> bool {
        self.build.iter().any(|(i, _)| *i == Interaction::Pressed)
    }
}

// napoveda: staty vybrane veze, vybirana vez ze stavebni nabidky, nebo Special budova pod ukazatelem
pub fn tower_info_system(
    selected: Res<crate::resources::SelectedCell>,
    panels: Res<crate::resources::PanelsOpen>,
    held: Res<crate::resources::HeldBuilding>,
    towers: Query<(&crate::components::Tower, Option<&crate::components::TowerMods>)>,
    sides: Res<Sides>,
    round: Res<RoundState>,
    mode: Res<GameMode>,
    at: HelpPointer,
    mut picked_cell: Local<Option<(usize, usize)>>, // policko, pro ktere hrac v nabidce klepl na vez
    mut q_panel: Query<&mut Node, With<crate::components::TowerInfoPanel>>,
    mut q_text: Query<&mut Text, With<crate::components::TowerInfoText>>,
) {
    let selected_tower = selected.0.map_or(false, |(r, c)| {
        towers.iter().any(|(t, _)| t.side == Side::Player && t.row == r && t.col == c)
    });
    // vyber veze ke stavbe plati jen pro policko, na kterem hrac v nabidce klepl
    if at.choice_pressed() { *picked_cell = selected.0; }
    if *picked_cell != selected.0 || selected_tower { *picked_cell = None; }
    let picked = held.0.filter(|_| picked_cell.is_some());
    let help = pick_help(at.special(), at.choice(), selected_tower, picked).filter(|_| !panels.send);
    for mut n in q_panel.iter_mut() {
        let d = if help.is_some() { Display::Flex } else { Display::None };
        if n.display != d { n.display = d; }
        // mimo vybranou vez sedi popisek nad nabidkou stavby, aby se s ni neprekryval
        let bottom = if help == Some(Help::Tower) { 96.0 } else if mode.is_test() { 390.0 } else { 250.0 };
        let bottom = Val::Px(bottom + crate::constants::SAFE_BOTTOM);
        if n.bottom != bottom { n.bottom = bottom; }
    }
    let text = match help {
        None => return,
        Some(Help::Tower) => None,
        Some(Help::Special(kind, side)) => {
            let rank = crate::special::special_index(kind).map_or(0, |i| sides.get(side).special_ranks[i]);
            Some(special_help(kind, rank))
        }
        Some(Help::Choice(kind)) => {
            let def = crate::tower_def::get_tower_def(kind, 1);
            let faction = crate::tower_def::faction_of(kind).map_or("SPECIAL", |f| crate::tower_def::FACTIONS[f]);
            let mut lines = vec![def.name.to_uppercase(), format!("{} / {}", faction, crate::special::role(kind)), format!("Cena: {}G", def.gold)];
            if crate::special::shoots(kind) { lines.push(format!("Poskozeni: {:.0}   Utoku: {:.2}/s", def.dmg_min, 1.0 / def.interval.max(0.1))); }
            if def.range > 0.0 { lines.push(format!("Dosah: {:.1} pol.", def.range / crate::constants::CELL)); }
            let special = crate::special::describe(kind, 1);
            if !special.is_empty() { lines.push(special); }
            if crate::special::shoots(kind) { lines.push(format!("Typ: {:?}", crate::wave_def::tower_dmg_type(kind))); }
            Some(lines.join("\n"))
        }
    };
    if let Some(s) = text {
        for mut t in q_text.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
        return;
    }
    let Some((r, c)) = selected.0 else { return; };
    let s = match towers.iter().find(|(t, _)| t.side == Side::Player && t.row == r && t.col == c) {
        Some((t, mods)) => {
            let def = crate::tower_def::get_tower_def(t.kind, t.level);
            let title = if t.level > 5 { format!("{}+", def.name) } else { def.name.to_string() };
            let mut lines = vec![format!("{} (R{})", title.to_uppercase(), t.level)];
            let rate_mul = mods.map_or(1.0, |m| m.rate_mul);
            let dmg_mul = mods.map_or(1.0, |m| m.dmg_mul);
            let range_mul = mods.map_or(1.0, |m| m.range_mul);
            if crate::special::shoots(t.kind) {
                let dmg = (t.damage_min + t.damage_max) * 0.5 * dmg_mul;
                lines.push(format!("Poskozeni: {:.1}   Utoku: {:.2}/s   DPS: {:.1}", dmg, t.fire_rate * rate_mul, dmg * t.fire_rate * rate_mul));
                lines.push(format!("Dosah: {:.1} pol.", t.range * range_mul / crate::constants::CELL));
            }
            let special = crate::special::describe(t.kind, t.level);
            if !special.is_empty() { lines.push(special); }
            if rate_mul > 1.0 || dmg_mul > 1.0 || range_mul > 1.0 {
                lines.push(format!("Bonusy: dmg +{:.0}%, rychlost +{:.0}%, dosah +{:.0}%", (dmg_mul - 1.0) * 100.0, (rate_mul - 1.0) * 100.0, (range_mul - 1.0) * 100.0));
            }
            let kind_line = if crate::special::shoots(t.kind) { format!("Typ: {:?}  ", crate::wave_def::tower_dmg_type(t.kind)) } else { String::new() };
            lines.push(format!("{}Prodej: +{}G", kind_line, crate::systems::tower_build::sell_price(t.invested, round.phase)));
            lines.join("
")
        }
        None => return,
    };
    // napoveda pro klavesnici
    let s = format!("{}\n\nEnter = vylepsit, S = prodat", s);
    for mut t in q_text.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
}

#[cfg(test)]
mod tests {
    #[test]
    fn help_shows_only_while_pointing_at_or_choosing_a_tower() {
        use super::{pick_help, Help};
        use crate::components::Side;
        assert_eq!(pick_help(None, None, false, None), None);
        assert_eq!(pick_help(None, None, true, None), Some(Help::Tower));
        assert_eq!(pick_help(None, None, false, Some(7)), Some(Help::Choice(7)));
        assert_eq!(pick_help(None, Some(8), false, Some(7)), Some(Help::Choice(8)));
        assert_eq!(pick_help(Some((31, Side::Player)), None, true, None), Some(Help::Special(31, Side::Player)));
    }

    use super::*;

    #[test]
    fn continue_after_a_solo_loss_refills_lives_and_resumes_the_match() {
        let mut app = App::new();
        app.insert_resource(MatchOver(Some(Side::Bot)))
            .insert_resource(WavePaused(true))
            .insert_resource(Sides::default())
            .add_systems(Update, game_over_continue_system);
        app.world_mut().resource_mut::<Sides>().get_mut(Side::Player).lives = 0;
        app.world_mut().resource_mut::<Sides>().get_mut(Side::Player).gold = 7;
        let overlay = app.world_mut().spawn(GameOverRoot).id();
        app.world_mut().spawn((Interaction::Pressed, GameOverContinueButton));

        app.update();

        assert_eq!(app.world().resource::<MatchOver>().0, None);
        assert!(!app.world().resource::<WavePaused>().0);
        let player = app.world().resource::<Sides>().get(Side::Player);
        assert_eq!((player.lives, player.gold), (crate::constants::START_LIVES, 7));
        assert!(app.world().get_entity(overlay).is_err());
    }
}
