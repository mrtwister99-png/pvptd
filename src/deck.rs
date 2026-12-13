// Vyber balicku: hrac si z menu (tlacitko BALICEK) vybere 4 Basic a 2 Special veze.
// Ve hre hrac vybere vez z balicku a postavi ji na vybrane policko.
use bevy::prelude::*;
use crate::constants::{ALL_TOWERS, DECK_SIZE, tower_icon_path};
use crate::menu::AppState;
use crate::resources::Deck;
use crate::tower_def::get_tower_def;

#[derive(Component)] pub struct DeckRoot;
#[derive(Component)] pub struct DeckTowerButton(pub u8);
#[derive(Component)] pub struct DeckDoneButton;
#[derive(Component)] pub struct DeckCounterText;
#[derive(Component)] pub struct DeckInfoText;
#[derive(Component)] pub struct DeckHintText;
// zalozky balicku: 0-4 = frakce, 5 = Special; ukazuje se vzdy jen jedna skupina vezi
#[derive(Component)] pub struct DeckTabButton(pub usize);
#[derive(Component)] pub struct DeckGroup(pub usize);
#[derive(Component)] pub struct DeckChosenText;
#[derive(Resource, Default)] pub struct DeckTab(pub usize);
pub const DECK_TABS: usize = 6;

// barva zalozky = barva frakce (vybrana jasnejsi, ostatni ztlumene); Special sedomodra
pub fn tab_color(tab: usize, active: bool) -> Color {
    let (r, g, b) = match tab {
        3 => (0.42, 0.42, 0.46), // Viruses: cerna by na tmavem pozadi splynula
        0..=4 => crate::tower_def::FACTION_SHADES[tab][0],
        _ => (0.35, 0.55, 0.7),
    };
    let k = if active { 0.8 } else { 0.38 };
    Color::srgb(r * k, g * k, b * k)
}

// veze jedne zalozky (frakce nebo Special); u frakce nahore 3 damage veze, pod nimi DoT, slow, power-up
pub fn tab_kinds(tab: usize) -> Vec<u8> {
    let mut kinds: Vec<u8> = ALL_TOWERS.iter().map(|t| t.0).filter(|&k| match crate::tower_def::faction_of(k) {
        Some(f) => f == tab,
        None => tab == crate::tower_def::FACTIONS.len(),
    }).collect();
    if tab < crate::tower_def::FACTIONS.len() { kinds.swap(3, 4); } // ID: slow je 4. a DoT 5. ve frakci
    kinds
}

// poradi roli ve hre: damage veze, DoT, slow, power-up, Special
fn role_order(kind: u8) -> u8 {
    if crate::constants::is_special_tower(kind) { 4 }
    else if crate::special::is_support(kind) { 3 }
    else if crate::shapes::is_slow_slot(kind) { 2 }
    else if crate::shapes::is_dot_slot(kind) { 1 }
    else { 0 }
}

// balicek serazeny podle roli, at je nabidka stavby vzdy stejna bez ohledu na poradi vyberu
pub fn sorted_by_role(deck: &[u8]) -> Vec<u8> {
    let mut kinds = deck.to_vec();
    kinds.sort_by_key(|&k| (role_order(k), k));
    kinds
}

fn tab_title(tab: usize) -> &'static str {
    crate::tower_def::FACTIONS.get(tab).copied().unwrap_or("SPECIAL")
}

// kolik Basic a kolik Special vezi je v balicku
pub fn deck_counts(deck: &[u8]) -> (usize, usize) {
    let special = deck.iter().filter(|&&kind| crate::constants::is_special_tower(kind)).count();
    (deck.len() - special, special)
}

// balicek je hotovy, jen kdyz ma presne 4 Basic a 2 Special (zadna vez dvakrat)
pub fn deck_is_complete(deck: &[u8]) -> bool {
    let mut unique = deck.to_vec();
    unique.sort_unstable();
    unique.dedup();
    unique.len() == deck.len()
        && deck_counts(deck) == (crate::constants::DECK_BASIC_SIZE, crate::constants::DECK_SPECIAL_SIZE)
}

// popis veze pro vyber balicku: co dela + cisla na R1 a R7
fn deck_info(kind: u8) -> String {
    let def = get_tower_def(kind, 1);
    let faction = crate::tower_def::faction_of(kind).map_or("SPECIAL", |f| crate::tower_def::FACTIONS[f]);
    let price = if crate::constants::is_special_tower(kind) { "1 diamant za stavbu i kazdy rank".to_string() } else { format!("{}G", def.gold) };
    let mut s = format!("{} ({} / {}, {})\n{}", def.name.to_uppercase(), faction, crate::special::role(kind), price, crate::special::describe(kind, 1));
    let max_rank = crate::constants::tower_rank_cap(kind);
    for rank in [1u32, max_rank] {
        let d = get_tower_def(kind, rank);
        if crate::special::shoots(kind) {
            let rate = 1.0 / d.interval.max(0.01);
            s.push_str(&format!("\nR{}: dmg {:.1}, {:.2} utoku/s, DPS {:.1}, dosah {:.1} pol.", rank, d.dmg_min, rate, d.dmg_min * rate, d.range / crate::constants::CELL));
        }
        if rank == max_rank {
            s.push_str(&format!("\nR{}: {}", rank, crate::special::describe(kind, rank)));
        }
    }
    s
}

// jedno tlacitko veze v nabidce balicku (ikona nebo barevny ctverecek + nazev)
fn deck_tower_button(p: &mut ChildBuilder, asset_server: &AssetServer, shapes: &crate::shapes::ShapeImages, kind: u8) {
    let def = get_tower_def(kind, 1);
    p.spawn((
        Button,
        Node { width: Val::Px(106.0), height: Val::Px(64.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: Val::Px(3.0), border: UiRect::all(Val::Px(2.0)), ..default() },
        BackgroundColor(Color::srgb(0.18, 0.18, 0.2)),
        BorderColor(Color::NONE),
        DeckTowerButton(kind),
    )).with_children(|b| {
        match tower_icon_path(kind) {
            Some(path) => { b.spawn((ImageNode::new(asset_server.load(path)), Node { width: Val::Px(24.0), height: Val::Px(24.0), ..default() })); }
            // tvar podle role (ctverec damage, maly ctverec v ramu DoT, trojuhelnik slow, kosoctverec power-up, hvezda Special)
            None => crate::shapes::spawn_shape_icon(b, shapes, kind, 34.0, ()),
        }
        // nazev se zalamuje do sirky dlazdice, aby se vesel i na uzky displej telefonu
        b.spawn(Node { width: Val::Px(100.0), justify_content: JustifyContent::Center, ..default() }).with_children(|n| {
            n.spawn((Text::new(def.name.to_uppercase()), TextLayout::new_with_justify(JustifyText::Center), TextFont { font_size: 10.0, ..default() }, TextColor(Color::WHITE)));
        });
    });
}

pub fn spawn_deck_screen(mut commands: Commands, asset_server: Res<AssetServer>, shapes: Res<crate::shapes::ShapeImages>, insets: Res<crate::resources::SafeInsets>) {
    commands.insert_resource(DeckTab(0));
    // calounky musime respektovat i tady: systemove listy telefonu prekryvaji spodek obrazovky a HOTOVO pod nimi neslo zmacknout
    let pad_top = insets.top + 4.0;
    let pad_bottom = insets.bottom + 4.0;
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            padding: UiRect { left: Val::Px(8.0), right: Val::Px(8.0), top: Val::Px(pad_top), bottom: Val::Px(pad_bottom) },
            ..default()
        },
        BackgroundColor(Color::srgb(0.08, 0.08, 0.1)),
        DeckRoot,
    )).with_children(|p| {
        p.spawn((Text::new("BALICEK"), TextFont { font_size: 20.0, ..default() }, TextColor(Color::srgb(1.0, 0.85, 0.2))));
        p.spawn((Text::new(format!("Vyber {} Basic + {} Special", crate::constants::DECK_BASIC_SIZE, crate::constants::DECK_SPECIAL_SIZE)), TextFont { font_size: 13.0, ..default() }, TextColor(Color::WHITE), DeckCounterText));
        // zalozky: 5 frakci + Special
        p.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), max_width: Val::Px(340.0), ..default() }).with_children(|tabs| {
            for tab in 0..DECK_TABS {
                tabs.spawn((
                    Button,
                    Node { width: Val::Px(108.0), height: Val::Px(30.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() },
                    BackgroundColor(Color::srgb(0.18, 0.18, 0.2)),
                    BorderColor(Color::NONE),
                    DeckTabButton(tab),
                )).with_children(|b| {
                    b.spawn((Text::new(tab_title(tab)), TextFont { font_size: 11.0, ..default() }, TextColor(Color::WHITE)));
                });
            }
        });
        // veze vybrane zalozky (3 sloupce); ostatni skupiny jsou skryte
        for tab in 0..DECK_TABS {
            p.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(4.0),
                    row_gap: Val::Px(4.0),
                    max_width: Val::Px(340.0),
                    display: if tab == 0 { Display::Flex } else { Display::None },
                    ..default()
                },
                DeckGroup(tab),
            )).with_children(|g| {
                for kind in tab_kinds(tab) { deck_tower_button(g, &asset_server, &shapes, kind); }
            });
        }
        // co uz je v balicku
        p.spawn((Text::new(""), TextLayout::new_with_justify(JustifyText::Center), TextFont { font_size: 10.0, ..default() }, TextColor(Color::srgb(1.0, 0.85, 0.2)), Node { max_width: Val::Px(336.0), ..default() }, DeckChosenText));
        // popis veze, na kterou ukazujes / klepnes
        p.spawn((
            Node { width: Val::Px(336.0), min_height: Val::Px(44.0), padding: UiRect::all(Val::Px(6.0)), ..default() },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        )).with_children(|b| {
            b.spawn((Text::new("Najed / klepni na vez pro popis"), TextFont { font_size: 10.0, ..default() }, TextColor(Color::srgb(0.85, 0.85, 0.85)), DeckInfoText));
        });
        // proc HOTOVO jeste nefunguje
        p.spawn((Text::new(""), TextFont { font_size: 11.0, ..default() }, TextColor(Color::srgb(1.0, 0.55, 0.35)), DeckHintText));
        p.spawn((
            Button,
            Node { width: Val::Px(190.0), height: Val::Px(46.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgb(0.15, 0.6, 0.2)),
            DeckDoneButton,
        )).with_children(|b| {
            b.spawn((Text::new("HOTOVO"), TextFont { font_size: 18.0, ..default() }, TextColor(Color::WHITE)));
        });
    });
}

pub fn despawn_deck_screen(mut commands: Commands, q: Query<Entity, With<DeckRoot>>) {
    for e in q.iter() { commands.entity(e).despawn_recursive(); }
}

// klepnuti na vez = pridat / odebrat z balicku; HOTOVO vyzaduje 4 Basic a 2 Special
pub fn deck_input_system(
    q_tabs: Query<(&Interaction, &DeckTabButton), Changed<Interaction>>,
    mut tab: ResMut<DeckTab>,
    q_towers: Query<(&Interaction, &DeckTowerButton), Changed<Interaction>>,
    q_done: Query<&Interaction, (Changed<Interaction>, With<DeckDoneButton>)>,
    mut deck: ResMut<Deck>,
    mut next: ResMut<NextState<AppState>>,
    mut q_info: Query<&mut Text, With<DeckInfoText>>,
    mut q_hint: Query<&mut Text, (With<DeckHintText>, Without<DeckInfoText>)>,
) {
    for (i, t) in q_tabs.iter() {
        if *i == Interaction::Pressed && tab.0 != t.0 { tab.0 = t.0; }
    }
    for (i, b) in q_towers.iter() {
        // najeti mysi nebo klepnuti = ukazat popis veze
        if *i != Interaction::None {
            let s = deck_info(b.0);
            for mut t in q_info.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
        }
        if *i != Interaction::Pressed { continue; }
        if let Some(pos) = deck.0.iter().position(|&k| k == b.0) { deck.0.remove(pos); }
        else if deck.0.len() < DECK_SIZE {
            let special = crate::constants::is_special_tower(b.0);
            let count = deck.0.iter().filter(|&&kind| crate::constants::is_special_tower(kind) == special).count();
            let limit = if special { crate::constants::DECK_SPECIAL_SIZE } else { crate::constants::DECK_BASIC_SIZE };
            if count < limit { deck.0.push(b.0); }
        }
    }
    if q_done.iter().any(|i| *i == Interaction::Pressed) {
        if deck_is_complete(&deck.0) {
            next.set(AppState::Menu);
        } else {
            // rekni hraci, co jeste chybi (jinak se zda, ze tlacitko nereaguje)
            let (basic, special) = deck_counts(&deck.0);
            let mut missing = Vec::new();
            if basic < crate::constants::DECK_BASIC_SIZE { missing.push(format!("{} Basic", crate::constants::DECK_BASIC_SIZE - basic)); }
            if special < crate::constants::DECK_SPECIAL_SIZE { missing.push(format!("{} Special", crate::constants::DECK_SPECIAL_SIZE - special)); }
            if missing.is_empty() { missing.push("jine veze (zadna dvakrat)".to_string()); }
            let s = format!("Chybi: {}", missing.join(" + "));
            for mut t in q_hint.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
        }
    }
}

// zvyrazneni vybranych vezi, pocitadlo a ztmaveni HOTOVO, dokud neni balicek plny
#[allow(clippy::type_complexity)]
pub fn deck_display_system(
    deck: Res<Deck>,
    tab: Res<DeckTab>,
    mut q_groups: Query<(&DeckGroup, &mut Node)>,
    mut q_tabs: Query<(&DeckTabButton, &mut BorderColor, &mut BackgroundColor), (Without<DeckTowerButton>, Without<DeckDoneButton>)>,
    mut q_chosen: Query<&mut Text, (With<DeckChosenText>, Without<DeckCounterText>, Without<DeckHintText>)>,
    mut q_towers: Query<(&DeckTowerButton, &mut BorderColor, &mut BackgroundColor), Without<DeckDoneButton>>,
    mut q_done: Query<&mut BackgroundColor, With<DeckDoneButton>>,
    mut q_text: Query<&mut Text, With<DeckCounterText>>,
    mut q_hint: Query<&mut Text, (With<DeckHintText>, Without<DeckCounterText>)>,
) {
    for (b, mut border, mut bg) in q_towers.iter_mut() {
        let on = deck.0.contains(&b.0);
        border.0 = if on { Color::srgb(1.0, 0.85, 0.2) } else { Color::NONE };
        bg.0 = if on { Color::srgb(0.28, 0.26, 0.15) } else { Color::srgb(0.18, 0.18, 0.2) };
    }
    for (g, mut node) in q_groups.iter_mut() {
        let d = if g.0 == tab.0 { Display::Flex } else { Display::None };
        if node.display != d { node.display = d; }
    }
    // zalozka: zvyraznena ta otevrena, zluty okraj = mas z ni neco v balicku
    for (t, mut border, mut bg) in q_tabs.iter_mut() {
        let has = deck.0.iter().any(|k| tab_kinds(t.0).contains(k));
        border.0 = if has { Color::WHITE } else { Color::NONE };
        bg.0 = tab_color(t.0, t.0 == tab.0);
    }
    let names: Vec<String> = sorted_by_role(&deck.0).iter().map(|&k| get_tower_def(k, 1).name.to_uppercase()).collect();
    let chosen = if names.is_empty() { "Balicek je prazdny".to_string() } else { format!("V balicku: {}", names.join(", ")) };
    for mut t in q_chosen.iter_mut() { if t.0 != chosen { t.0 = chosen.clone(); } }
    let (basic, special) = deck_counts(&deck.0);
    let full = deck_is_complete(&deck.0);
    for mut bg in q_done.iter_mut() { bg.0 = if full { Color::srgb(0.15, 0.6, 0.2) } else { Color::srgb(0.1, 0.2, 0.12) }; }
    let s = format!("Vybrano {}/{} Basic, {}/{} Special", basic, crate::constants::DECK_BASIC_SIZE, special, crate::constants::DECK_SPECIAL_SIZE);
    for mut t in q_text.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
    // kdyz je balicek plny, hlaska o chybejicich vezech zmizi
    if full { for mut t in q_hint.iter_mut() { if !t.0.is_empty() { t.0.clear(); } } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_must_have_exactly_four_basic_and_two_special() {
        assert!(deck_is_complete(&[1, 2, 3, 4, 31, 32]));
        assert!(deck_is_complete(&[1, 8, 20, 30, 33, 35]));     // frakce jdou michat
        assert!(!deck_is_complete(&[1, 2, 3, 31, 32]));        // jen 3 Basic
        assert!(!deck_is_complete(&[1, 2, 3, 4, 5, 31]));      // 5 Basic + 1 Special
        assert!(!deck_is_complete(&[1, 2, 3, 31, 32, 33]));    // 3 Basic + 3 Special
        assert!(!deck_is_complete(&[1, 1, 3, 4, 31, 32]));     // stejna vez dvakrat
    }

    #[test]
    fn tabs_cover_every_tower_once() {
        let mut all: Vec<u8> = (0..DECK_TABS).flat_map(tab_kinds).collect();
        assert_eq!(tab_kinds(0), vec![1, 2, 3, 5, 4, 6]); // damage nahore, pod nimi DoT, slow, power-up
        assert_eq!(tab_kinds(4), vec![25, 26, 27, 29, 28, 30]);
        assert_eq!(tab_kinds(5).len(), 5);
        all.sort_unstable();
        assert_eq!(all, (1..=35).collect::<Vec<u8>>());
    }

    #[test]
    fn the_deck_is_ordered_damage_then_dot_then_slow_whatever_the_pick_order() {
        // Hourglass (slow), Toner Booster, Print Queue (DoT), This PC (damage), Accounting Daemon, Document.txt (damage)
        assert_eq!(sorted_by_role(&[10, 32, 11, 8, 31, 7]), vec![7, 8, 11, 10, 31, 32]);
        assert_eq!(sorted_by_role(&[6, 4, 5, 3]), vec![3, 5, 4, 6]);
    }

    #[test]
    fn default_deck_is_valid() {
        assert!(deck_is_complete(&crate::resources::Deck::default().0));
    }

    #[test]
    fn special_tower_info_shows_its_actual_top_rank_and_ability() {
        let info = deck_info(crate::special::ACCOUNTING_DAEMON);
        assert!(info.contains("R3:"));
        assert!(!info.contains("R7:"));
        assert!(info.contains("+10% gold"));
    }
}
