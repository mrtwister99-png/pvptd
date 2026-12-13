// SPECIAL BUDOVY: nestavi se na mapu. Za kazdy diamant (boss) hrac koupi Special budovu z balicku (R1)
// nebo ji vylepsi o rank (R2, R3). Stoji jen 1 diamant, zadny gold. Postavene budovy jsou videt jako
// symboly pod cilovou carou lajny (u hrace i u bota). Klepnuti na symbol = koupit / vylepsit.
// Od prvniho diamantu jsou navic v nabidce stavby za Basic vezemi a zustanou tam do konce zapasu.
// 6 bossu = 6 diamantu = presne obe Special budovy na R3; diamant navic se meni na 400 goldu (award_boss_diamond).
use bevy::prelude::*;
use crate::components::{BuildSpecialButton, BuildSpecialRank, BuildSpecialShape, BuildTowerPanel, GuardianMsg, GuardianMsgText, Side};
use crate::constants::{is_special_tower, tower_tag, LANE_H, LANE_Y};
use crate::resources::{InputPointer, MatchOver, Sides, ViewSide};
use crate::tower_def::get_tower_def;

pub const SPECIAL_MAX_RANK: u32 = 3;
const SLOT: f32 = 44.0; // velikost symbolu
const GAP: f32 = 10.0;
const EMPTY: Color = Color::srgb(0.3, 0.3, 0.34); // nekoupena budova
// stred symbolu pod spodnim okrajem lajny (cilova cara)
pub const SLOT_Y: f32 = LANE_Y - LANE_H / 2.0 - SLOT / 2.0 - 10.0;

#[derive(Component)] pub struct SpecialSlot { pub side: Side, pub kind: u8 }
#[derive(Component)] pub struct SpecialSlotFrame; // zluty ramecek = muzes koupit / vylepsit
#[derive(Component)] pub struct SpecialSlotRank;  // text pod zkratkou (R1-R3 / KOUPIT)

// Special budovy z balicku strany (poradi z balicku)
pub fn deck_specials(deck: &[u8]) -> Vec<u8> {
    deck.iter().copied().filter(|&k| is_special_tower(k)).collect()
}

// muze strana koupit / vylepsit tuto Special budovu? (je v balicku, neni na R3, ma diamant)
pub fn can_buy_special(sides: &Sides, side: Side, kind: u8) -> bool {
    let st = sides.get(side);
    let Some(i) = crate::special::special_index(kind) else { return false; };
    st.deck.contains(&kind) && st.special_ranks[i] < SPECIAL_MAX_RANK && st.diamonds >= crate::wave_def::SPECIAL_DIAMOND_COST
}

// koupit (rank 0 -> 1) nebo vylepsit Special budovu za 1 diamant
pub fn try_buy_special(sides: &mut Sides, side: Side, kind: u8) -> bool {
    if !can_buy_special(sides, side, kind) { return false; }
    let Some(i) = crate::special::special_index(kind) else { return false; };
    let st = sides.get_mut(side);
    st.diamonds -= crate::wave_def::SPECIAL_DIAMOND_COST;
    st.special_ranks[i] += 1;
    println!("{:?} {} {} na R{} za diamant (zbyva {})", side, if st.special_ranks[i] == 1 { "koupil" } else { "vylepsil" }, get_tower_def(kind, 1).name, st.special_ranks[i], st.diamonds);
    true
}

// pro bota (a AUTOPLAY_BOTH): kazdy diamant hned utrati - Special s nejnizsim rankem (nejdriv postavi obe, pak vylepsuje)
pub fn spend_diamonds_ai(sides: &mut Sides, side: Side) {
    loop {
        let st = sides.get(side);
        let pick = deck_specials(&st.deck).into_iter()
            .filter(|&k| can_buy_special(sides, side, k))
            .min_by_key(|&k| st.special_ranks[crate::special::special_index(k).unwrap_or(0)]);
        match pick { Some(k) if try_buy_special(sides, side, k) => {} _ => break }
    }
}

fn slot_x(side: Side, n: usize, i: usize) -> f32 {
    let total = n as f32 * SLOT + (n.saturating_sub(1)) as f32 * GAP;
    side.lane_x() - total / 2.0 + SLOT / 2.0 + i as f32 * (SLOT + GAP)
}

// OnEnter(Playing) po setup: symboly Special budov pod cilem obou lajn (v SOLO a TESTu jen hracova)
pub fn spawn_special_slots(mut commands: Commands, sides: Res<Sides>, mode: Res<crate::resources::GameMode>, shapes: Res<crate::shapes::ShapeMeshes>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let frame_mat = materials.add(ColorMaterial::from_color(Color::srgb(1.0, 0.85, 0.2)));
    for &side in mode.lanes() {
        let kinds = deck_specials(&sides.get(side).deck);
        for (i, &kind) in kinds.iter().enumerate() {
            let x = slot_x(side, kinds.len(), i);
            // hvezda (Special) - kazdy symbol ma vlastni material, barva se meni podle ranku
            commands.spawn((
                Mesh2d(shapes.star.clone()),
                MeshMaterial2d(materials.add(ColorMaterial::from_color(EMPTY))),
                Transform::from_xyz(x, SLOT_Y, 4.0),
                SpecialSlot { side, kind },
            )).with_children(|p| {
                p.spawn((Mesh2d(shapes.star.clone()), MeshMaterial2d(frame_mat.clone()), Transform::from_xyz(0.0, 0.0, -0.1).with_scale(Vec3::splat(1.25)), Visibility::Hidden, SpecialSlotFrame));
                p.spawn((Text2d::new(tower_tag(kind)), TextFont { font_size: 11.0, ..default() }, TextColor(Color::WHITE), Transform::from_xyz(0.0, 7.0, 0.1)));
                p.spawn((Text2d::new(""), TextFont { font_size: 10.0, ..default() }, TextColor(Color::WHITE), Transform::from_xyz(0.0, -9.0, 0.1), SpecialSlotRank));
            });
        }
    }
}

// vzhled symbolu: nepostavena = tmava s "KOUPIT 1D" (nebo "1D"), postavena = barva budovy a rank; zluty ramecek = jde koupit
pub fn special_slot_display_system(
    sides: Res<Sides>,
    mode: Res<crate::resources::GameMode>,
    mut last_diamonds: Local<i32>,
    mut msg: Query<(&mut GuardianMsg, &mut Visibility), Without<SpecialSlotFrame>>,
    mut msg_text: Query<&mut Text, With<GuardianMsgText>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    q_slots: Query<(&SpecialSlot, &MeshMaterial2d<ColorMaterial>, &Children)>,
    mut q_frame: Query<&mut Visibility, With<SpecialSlotFrame>>,
    mut q_rank: Query<&mut Text2d, With<SpecialSlotRank>>,
) {
    // novy diamant (boss): rict hraci, kde ho utratit
    let diamonds = sides.get(Side::Player).diamonds;
    if diamonds > *last_diamonds && !mode.is_test() {
        for mut t in msg_text.iter_mut() { t.0 = "Mas diamant! Special budovy jsou v nabidce stavby za vezemi".to_string(); }
        for (mut m, mut vis) in msg.iter_mut() { m.timer = Timer::from_seconds(4.0, TimerMode::Once); *vis = Visibility::Visible; }
    }
    *last_diamonds = diamonds;
    for (slot, mat, children) in q_slots.iter() {
        let rank = crate::special::special_index(slot.kind).map_or(0, |i| sides.get(slot.side).special_ranks[i]);
        let col = if rank > 0 { get_tower_def(slot.kind, 1).color } else { EMPTY };
        if materials.get(&mat.0).is_some_and(|m| m.color != col) {
            if let Some(m) = materials.get_mut(&mat.0) { m.color = col; }
        }
        let buyable = slot.side == Side::Player && can_buy_special(&sides, slot.side, slot.kind);
        let label = match rank { 0 if slot.side == Side::Player => "1 dia".to_string(), 0 => "---".to_string(), r => format!("R{}", r) };
        for &c in children.iter() {
            if let Ok(mut v) = q_frame.get_mut(c) {
                let want = if buyable { Visibility::Visible } else { Visibility::Hidden };
                if *v != want { *v = want; }
            }
            if let Ok(mut t) = q_rank.get_mut(c) { if t.0 != label { t.0 = label.clone(); } }
        }
    }
}

// lezi bod sveta na symbolu se stredem `center`? (klepnuti i najeti mysi)
pub fn on_slot(world: Vec2, center: Vec2) -> bool {
    (world - center).abs().max_element() <= SLOT / 2.0 + 4.0
}

// napoveda pri najeti na Special budovu: co dava ted a co da dalsi rank
pub fn special_help(kind: u8, rank: u32) -> String {
    let mut lines = vec![get_tower_def(kind, 1).name.to_uppercase(), if rank == 0 { "SPECIAL - nepostaveno".to_string() } else { format!("SPECIAL - R{}/{}", rank, SPECIAL_MAX_RANK) }];
    if rank > 0 { lines.push(crate::special::describe(kind, rank)); }
    if rank < SPECIAL_MAX_RANK {
        lines.push(format!("R{}: {}", rank + 1, crate::special::describe(kind, rank + 1)));
        lines.push(format!("Cena: {} diamant", crate::wave_def::SPECIAL_DIAMOND_COST));
    }
    lines.join("\n")
}

// klepnuti na vlastni symbol: koupit / vylepsit za diamant; kdyz nejde, hlaska proc
pub fn special_slot_input_system(
    pointer: Res<InputPointer>,
    view: Res<ViewSide>,
    over: Res<MatchOver>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut sides: ResMut<Sides>,
    q_slots: Query<(&SpecialSlot, &Transform)>,
    q_ui: Query<&Interaction, With<Button>>,
    mut msg: Query<(&mut GuardianMsg, &mut Visibility)>,
    mut msg_text: Query<&mut Text, With<GuardianMsgText>>,
) {
    if !pointer.pressed || view.0 != Side::Player || over.0.is_some() { return; }
    if q_ui.iter().any(|i| *i != Interaction::None) { return; }
    let (Some(pos), Ok((camera, cam_tf))) = (pointer.pos, camera_q.get_single()) else { return; };
    let Ok(world) = camera.viewport_to_world_2d(cam_tf, pos) else { return; };
    let Some((slot, _)) = q_slots.iter().find(|(s, tf)| {
        s.side == Side::Player && on_slot(world, tf.translation.truncate())
    }) else { return; };
    buy_and_report(&mut sides, slot.kind, &mut msg, &mut msg_text);
}

// koupit / vylepsit Special budovu hrace a ukazat vysledek (nebo proc to nejde)
fn buy_and_report(sides: &mut Sides, kind: u8, msg: &mut Query<(&mut GuardianMsg, &mut Visibility)>, msg_text: &mut Query<&mut Text, With<GuardianMsgText>>) {
    let name = get_tower_def(kind, 1).name;
    let rank = crate::special::special_index(kind).map_or(0, |i| sides.get(Side::Player).special_ranks[i]);
    let text = if try_buy_special(sides, Side::Player, kind) {
        let r = rank + 1;
        format!("{} R{}: {}", name, r, crate::special::describe(kind, r))
    } else if rank >= SPECIAL_MAX_RANK {
        format!("{} je na max ranku R3", name)
    } else {
        format!("{} stoji 1 diamant (diamant je za kazdeho bosse)", name)
    };
    for mut t in msg_text.iter_mut() { t.0 = text.clone(); }
    for (mut m, mut vis) in msg.iter_mut() {
        m.timer = Timer::from_seconds(3.0, TimerMode::Once);
        *vis = Visibility::Visible;
    }
}

// sirka nabidky stavby pro dany pocet tlacitek v radku (tlacitko 44, mezera 6, okraj 6)
pub fn build_panel_width(per_row: usize) -> f32 {
    per_row as f32 * 44.0 + per_row.saturating_sub(1) as f32 * 6.0 + 12.0
}

// uz hrac nekdy dostal diamant? (bud ho porad ma, nebo za nej neco koupil)
pub fn specials_unlocked(sides: &Sides, side: Side) -> bool {
    let st = sides.get(side);
    st.diamonds > 0 || st.special_ranks.iter().any(|&r| r > 0)
}

pub fn build_special_input_system(
    q: Query<(&Interaction, &BuildSpecialButton), Changed<Interaction>>,
    view: Res<ViewSide>,
    over: Res<MatchOver>,
    mut sides: ResMut<Sides>,
    mut msg: Query<(&mut GuardianMsg, &mut Visibility)>,
    mut msg_text: Query<&mut Text, With<GuardianMsgText>>,
) {
    if view.0 != Side::Player || over.0.is_some() { return; }
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed { buy_and_report(&mut sides, button.0, &mut msg, &mut msg_text); }
    }
}

// Special tlacitka v nabidce stavby: po prvnim diamantu viditelna, zluta = jde koupit, pod hvezdou rank
pub fn build_special_display_system(
    sides: Res<Sides>,
    mode: Res<crate::resources::GameMode>,
    mut buttons: Query<(&BuildSpecialButton, &mut Node, &mut BackgroundColor), Without<BuildTowerPanel>>,
    mut icons: Query<(&BuildSpecialShape, &mut ImageNode)>,
    mut ranks: Query<(&BuildSpecialRank, &mut Text)>,
    mut panel: Query<&mut Node, With<BuildTowerPanel>>,
) {
    let unlocked = specials_unlocked(&sides, Side::Player);
    let rank_of = |kind: u8| crate::special::special_index(kind).map_or(0, |i| sides.get(Side::Player).special_ranks[i]);
    let mut count = 0;
    for (button, mut node, mut bg) in &mut buttons {
        count += 1;
        let display = if unlocked { Display::Flex } else { Display::None };
        if node.display != display { node.display = display; }
        let color = if can_buy_special(&sides, Side::Player, button.0) { Color::srgb(0.55, 0.43, 0.12) } else { Color::srgb(0.14, 0.14, 0.16) };
        if bg.0 != color { bg.0 = color; }
    }
    for (icon, mut img) in &mut icons {
        let lit = rank_of(icon.0) > 0 || can_buy_special(&sides, Side::Player, icon.0);
        let color = if lit { get_tower_def(icon.0, 1).color } else { EMPTY };
        if img.color != color { img.color = color; }
    }
    for (label, mut text) in &mut ranks {
        let s = match rank_of(label.0) { 0 => "1 dia".to_string(), r => format!("R{}", r) };
        if text.0 != s { text.0 = s; }
    }
    // jeden radek: rozsirit o Special tlacitka (v TESTu je sirka pevna a Special jsou na vlastnim radku)
    if mode.is_test() { return; }
    let basic = sides.get(Side::Player).deck.len().saturating_sub(count);
    let width = build_panel_width(basic.max(1) + if unlocked { count } else { 0 });
    for mut node in &mut panel {
        if node.width != Val::Px(width) {
            node.width = Val::Px(width);
            node.margin.left = Val::Px(-width / 2.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::special::{ACCOUNTING_DAEMON, TONER_BOOSTER, CLOCK_GENERATOR};

    fn sides_with(deck: Vec<u8>, diamonds: i32) -> Sides {
        let mut sides = Sides::default();
        let st = sides.get_mut(Side::Player);
        st.deck = deck;
        st.diamonds = diamonds;
        sides
    }

    #[test]
    fn a_diamond_buys_or_upgrades_a_special_and_gold_is_not_needed() {
        let mut sides = sides_with(vec![7, 8, 9, 10, ACCOUNTING_DAEMON, TONER_BOOSTER], 3);
        sides.get_mut(Side::Player).gold = 0;
        assert!(try_buy_special(&mut sides, Side::Player, TONER_BOOSTER));
        assert!(try_buy_special(&mut sides, Side::Player, TONER_BOOSTER));
        assert!(try_buy_special(&mut sides, Side::Player, TONER_BOOSTER));
        let st = sides.get(Side::Player);
        assert_eq!((st.special_ranks[1], st.diamonds, st.gold), (3, 0, 0));
        sides.get_mut(Side::Player).diamonds = 1;
        assert!(!try_buy_special(&mut sides, Side::Player, TONER_BOOSTER), "R3 je max");
        assert!(!try_buy_special(&mut sides, Side::Player, CLOCK_GENERATOR), "neni v balicku");
        assert!(try_buy_special(&mut sides, Side::Player, ACCOUNTING_DAEMON));
        assert!(!try_buy_special(&mut sides, Side::Player, ACCOUNTING_DAEMON), "bez diamantu nic");
    }

    #[test]
    fn special_help_shows_the_current_and_the_next_rank() {
        let new = special_help(TONER_BOOSTER, 0);
        assert!(new.contains("nepostaveno") && new.contains("R1: ") && new.contains("diamant"));
        let mid = special_help(TONER_BOOSTER, 2);
        assert!(mid.contains("R2/3") && mid.contains(&crate::special::describe(TONER_BOOSTER, 2)) && mid.contains("R3: "));
        assert!(!special_help(TONER_BOOSTER, 3).contains("Cena"));
    }

    #[test]
    fn specials_stay_in_the_build_menu_after_the_diamond_is_spent() {
        let mut sides = sides_with(vec![7, 8, 9, 10, ACCOUNTING_DAEMON, TONER_BOOSTER], 0);
        assert!(!specials_unlocked(&sides, Side::Player));
        sides.get_mut(Side::Player).diamonds = 1;
        assert!(specials_unlocked(&sides, Side::Player));
        assert!(try_buy_special(&mut sides, Side::Player, TONER_BOOSTER));
        assert_eq!(sides.get(Side::Player).diamonds, 0);
        assert!(specials_unlocked(&sides, Side::Player));
    }

    #[test]
    fn ai_builds_both_specials_first_then_upgrades_and_six_diamonds_max_them() {
        let mut sides = sides_with(vec![7, 8, 9, 10, ACCOUNTING_DAEMON, TONER_BOOSTER], 1);
        spend_diamonds_ai(&mut sides, Side::Player);
        sides.get_mut(Side::Player).diamonds += 1;
        spend_diamonds_ai(&mut sides, Side::Player);
        assert_eq!(&sides.get(Side::Player).special_ranks[..2], &[1, 1]);
        sides.get_mut(Side::Player).diamonds += 4;
        spend_diamonds_ai(&mut sides, Side::Player);
        let st = sides.get(Side::Player);
        assert_eq!((&st.special_ranks[..2], st.diamonds), (&[3, 3][..], 0));
        assert_eq!(crate::wave_def::diamonds_needed(&[3, 3]), 0);
    }
}
