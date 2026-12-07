// SPECIAL BUDOVY: nestavi se na mapu. Za kazdy diamant (boss) hrac koupi Special budovu z balicku (R1)
// nebo ji vylepsi o rank (R2, R3). Stoji jen 1 diamant, zadny gold. Postavene budovy jsou videt jako
// symboly pod cilovou carou lajny (u hrace i u bota). Klepnuti na symbol = koupit / vylepsit.
// 6 bossu = 6 diamantu = presne obe Special budovy na R3; diamant navic se meni na 400 goldu (award_boss_diamond).
use bevy::prelude::*;
use crate::components::{GuardianMsg, GuardianMsgText, Side};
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

// OnEnter(Playing) po setup: symboly Special budov pod cilem obou lajn (v TESTu jen hracova)
pub fn spawn_special_slots(mut commands: Commands, sides: Res<Sides>, mode: Res<crate::resources::GameMode>, shapes: Res<crate::shapes::ShapeMeshes>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let frame_mat = materials.add(ColorMaterial::from_color(Color::srgb(1.0, 0.85, 0.2)));
    let lanes: &[Side] = if mode.is_test() { &[Side::Player] } else { &Side::ALL };
    for &side in lanes {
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
        for mut t in msg_text.iter_mut() { t.0 = "Mas diamant! Klepni na Special budovu pod cilem (sjed dolu)".to_string(); }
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
        s.side == Side::Player && (world - tf.translation.truncate()).abs().max_element() <= SLOT / 2.0 + 4.0
    }) else { return; };
    let kind = slot.kind;
    let name = get_tower_def(kind, 1).name;
    let rank = crate::special::special_index(kind).map_or(0, |i| sides.get(Side::Player).special_ranks[i]);
    let text = if try_buy_special(&mut sides, Side::Player, kind) {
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
