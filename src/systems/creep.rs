
use bevy::prelude::*;
use rand::Rng;
use crate::components::{Creep, CreepMainCircle, Health, MaxHealth, CreepHpText, CreepStatusText, SlowOutline, SlowDebuff, BurnDebuff, HpBarBg, HpBarFill, HpBarText, SentUnit, SendPanelItem, IncomeText, Knockback, Enrage, EnrageFlash, Resist, Heal, Tower, Aura, AuraBuff, ShootBack, TowerSlow, FrostOverlay, Shimmer, GuardianMsg, GuardianMsgText, CheatButton, TowerAura, TowerMods, DmgTarget, Shield, Regen, CopyOnDeath, SpeedAura, AuraSpeed, RandomSpeed, Boss, Selling};
use crate::resources::{CreepAssets, RoundState, RoundPhase, MatchOver, WavePaused, WaveCount, Sides, SelectedCell, GameMode, MatchStats, TEST_GOLD, TEST_DIAMONDS};
use crate::components::Side;
use crate::constants::{LANE_Y, LANE_W, LANE_H, CREEP_BASE_SPEED, FROST_OUTLINE_MAX_EXTRA, COLS, ROWS, CELL, SPAWN_ABOVE, TOTAL_LIVES, ROUND_PAUSE_SECS, ROUND_MAX_SECS};
use crate::wave_def::{self as gdd, CreepType, BossKind, wave_def, creep_def, boss_def, send_def, send_hp, Target};
use crate::utils::{world_to_grid, grid_to_world, compute_path};

// === KOLA ===
// Pauza (prvni je delsi = stavba) -> kolo: na obe lajny prijde stejna vlna z GDD (mali + velci creepove, kazda 5. vlna boss).
// Kolo skonci, az z obou lajn zmizi vsichni creepi automaticke vlny (zabiti nebo prosli), nejpozdeji po ROUND_MAX_SECS
// (vlna 30 a dal ceka, az dojdou vsichni). Pak gold za prezitou vlnu a pauza ROUND_PAUSE_SECS. Posilat jde jen behem kola.
// SOLO: vlna chodi jen na hracovu lajnu a vycistena posledni vlna = vyhra.
pub fn round_system(
    mut commands: Commands,
    time: Res<Time>,
    mut round: ResMut<RoundState>,
    mut wave: ResMut<WaveCount>,
    (paused, mode): (Res<WavePaused>, Res<GameMode>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    assets: Res<CreepAssets>,
    asset_server: Res<AssetServer>,
    wave_creeps: Query<(), (With<Creep>, Without<SentUnit>)>,
    towers: Query<&Tower>,
    mut sides: ResMut<Sides>,
    mut stats: ResMut<MatchStats>,
    mut over: ResMut<MatchOver>,
    mut msg: Query<(&mut GuardianMsg, &mut Visibility)>,
    mut msg_text: Query<&mut Text, With<GuardianMsgText>>,
) {
    if paused.0 || over.0.is_some() { return; }
    match round.phase {
        RoundPhase::Pause => {
            if !round.timer.tick(time.delta()).just_finished() { return; }
            wave.0 += 1;
            round.phase = RoundPhase::Running;
            round.elapsed = 0.0;
            stats.sends = [0; 2];
            stats.mini_bosses = [0; 2];
            spawn_round_wave(&mut commands, &mut meshes, &mut materials, &assets, &asset_server, wave.0, mode.lanes());
            if let Some((b, _)) = wave_def(wave.0).boss {
                let d = boss_def(b);
                show_msg(&mut msg, &mut msg_text, &format!("BOSS: {} - \"{}\"", d.name, d.quote));
            }
            // log ekonomiky na zacatku kola (ladeni): gold, income a hodnota vezi kazde strany
            for &side in mode.lanes() {
                let st = sides.get(side);
                let invested: i32 = towers.iter().filter(|t| t.side == side).map(|t| t.invested).sum();
                println!("EKONOMIKA kolo {} {:?}: gold {} income {:.0} veze {}G zivoty {} diamanty {}", wave.0, side, st.gold, st.income.amount, invested, st.lives, st.diamonds);
            }
        }
        RoundPhase::Running => {
            round.elapsed += time.delta_secs();
            let cleared = round.elapsed > 1.0 && wave_creeps.is_empty(); // 1 s rezerva, nez se spawnuti projevi
            let timeout = wave.0 < gdd::LAST_WAVE && round.elapsed >= ROUND_MAX_SECS;
            if !(cleared || timeout) { return; }
            round.phase = RoundPhase::Pause;
            round.timer = Timer::from_seconds(ROUND_PAUSE_SECS, TimerMode::Once);
            // gold za prezitou vlnu (GDD 10) + ekonomicke veze
            let reward = wave_def(wave.0).reward;
            for &side in mode.lanes() { sides.get_mut(side).gold += reward; }
            println!("Kolo {} skonceno, +{}G za prezitou vlnu, pauza {} s", wave.0, reward, ROUND_PAUSE_SECS);
            // konec 30. vlny: vic zivotu vyhrava, pri shode vic zpusobenych leaku, pak rychlejsi zabiti posledniho bosse,
            // jinak sudden death (dalsi leak = konec)
            if wave.0 == gdd::LAST_WAVE && !mode.has_bot() {
                over.0 = Some(Side::Player);
                println!("SOLO: posledni vlna vycistena, vyhra (zivoty {})", sides.get(Side::Player).lives);
            } else if wave.0 == gdd::LAST_WAVE {
                match decide_after_last_wave(&sides, &stats) {
                    Some(winner) => { over.0 = Some(winner); println!("KONEC PO 30. VLNE - vitez {:?}", winner); }
                    None => { stats.sudden_death = true; println!("SUDDEN DEATH: dalsi leak = konec"); }
                }
            }
        }
    }
}

// rozhodnuti po vlne 30 (GDD 2): None = uplna shoda -> sudden death
pub fn decide_after_last_wave(sides: &Sides, stats: &MatchStats) -> Option<Side> {
    let (p, b) = (Side::Player, Side::Bot);
    let lives = (sides.get(p).lives, sides.get(b).lives);
    if lives.0 != lives.1 { return Some(if lives.0 > lives.1 { p } else { b }); }
    // zpusobene leaky = kolik creepu proslo souperi
    let caused = (stats.leaks[b.idx()], stats.leaks[p.idx()]);
    if caused.0 != caused.1 { return Some(if caused.0 > caused.1 { p } else { b }); }
    match (stats.last_boss_kill[p.idx()], stats.last_boss_kill[b.idx()]) {
        (Some(x), Some(y)) if (x - y).abs() > 0.01 => Some(if x < y { p } else { b }),
        (Some(_), None) => Some(p),
        (None, Some(_)) => Some(b),
        _ => None,
    }
}

fn show_msg(msg: &mut Query<(&mut GuardianMsg, &mut Visibility)>, msg_text: &mut Query<&mut Text, With<GuardianMsgText>>, text: &str) {
    for mut t in msg_text.iter_mut() { t.0 = text.to_string(); }
    for (mut m, mut vis) in msg.iter_mut() {
        m.timer = Timer::from_seconds(4.0, TimerMode::Once);
        *vis = Visibility::Visible;
    }
}

// jak velky je creep podle role (polomer)
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreepRole { Small, Big, MiniBoss, Boss }

fn role_radius(role: CreepRole) -> f32 {
    match role { CreepRole::Small => 13.0, CreepRole::Big => 19.0, CreepRole::MiniBoss => 24.0, CreepRole::Boss => 30.0 }
}

// vse, co je potreba vedet pro vytvoreni creepa (automaticka vlna, poslana jednotka i kopie)
#[derive(Clone, Copy)]
pub struct CreepSpec {
    pub ctype: CreepType,
    pub role: CreepRole,
    pub boss: Option<BossKind>,
    pub hp: f32,
    pub leak: u32,
    pub kill_gold: i32,
    pub sent: bool,
    pub copy: bool,      // kopie Kopirovaciho Bota uz se dal nekopiruje
    pub pos: Vec2,
    pub speed_bonus: f32, // poslana jednotka: + rychlost od Express Routeru (zamcena pri odeslani)
}

// vytvori creepa podle GDD: telo (obrazek), HP bar, schopnosti podle typu / bosse
pub fn spawn_creep(commands: &mut Commands, assets: &CreepAssets, meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>, asset_server: &AssetServer, side: Side, s: CreepSpec) {
    let def = creep_def(s.ctype);
    let radius = role_radius(s.role);
    let mut target = Target::of(s.ctype);
    let (speed, image, name) = match s.boss {
        Some(b) => { let d = boss_def(b); target.armored = d.armored; target.boss = true; (d.speed, d.image, Some(d.name)) }
        None => (def.speed, def.image, None),
    };
    let mut ec = commands.spawn((
        Transform::from_xyz(s.pos.x, s.pos.y, 4.0),
        Creep { is_boss: s.boss.is_some(), is_mega: false, base_radius: radius, speed_mul: speed * (1.0 + s.speed_bonus), leak_cost: s.leak, kill_gold: s.kill_gold },
        CreepMainCircle,
        Health(s.hp),
        MaxHealth(s.hp),
        DmgTarget(target),
        Sprite { image: asset_server.load(image), custom_size: Some(Vec2::splat(radius * 2.0)), ..default() },
        side,
    ));
    if s.sent { ec.insert(SentUnit); }
    // schopnosti typu (GDD 9)
    match s.ctype {
        _ if s.boss.is_some() => {}
        CreepType::AdBlock => { ec.insert(Shield { hp: s.hp * gdd::ADBLOCK_SHIELD, prev: s.hp }); }
        CreepType::WifiUpir => { ec.insert(Regen { idle: 0.0, prev: s.hp }); }
        CreepType::KopirBot if !s.copy => { ec.insert(CopyOnDeath); }
        CreepType::Influencer => { ec.insert(SpeedAura { bonus: gdd::INFLUENCER_AURA, radius: gdd::INFLUENCER_RADIUS * CELL }); }
        CreepType::Brambora => { ec.insert(RandomSpeed { timer: Timer::from_seconds(gdd::BRAMBORA_EVERY, TimerMode::Repeating), mul: 1.0 }); }
        CreepType::Chad => { ec.insert(Enrage { hp_frac: gdd::CHAD_ENRAGE.0, speed_bonus: gdd::CHAD_ENRAGE.1, size_bonus: 0.0, flash: Color::srgba(1.0, 0.1, 0.1, 0.65) }); }
        _ => {}
    }
    // bossove (GDD 11): odolnost na push / stun, aury a debuffy na veze
    if let Some(b) = s.boss {
        let r = gdd::BOSS_AURA_RADIUS * CELL;
        let aura = |rate: f32, dmg: f32, every: f32, stun: f32, single: bool| TowerAura { radius: r, random_target: 0.0, dmg_mul: dmg, range_mul: 1.0, rate_mul: rate, stomp_every: every, stomp_stun: stun, stomp_single: single, timer: Timer::from_seconds(every.max(0.1), TimerMode::Repeating) };
        ec.insert((Resist { slow: 0.0 }, Boss { kind: b, a: Timer::from_seconds(gdd::UCITEL_GUARD.0, TimerMode::Repeating), b: Timer::from_seconds(gdd::MAMA_SUMMON_EVERY, TimerMode::Repeating), phase: 1, guard_left: 0.0 }));
        match b {
            BossKind::Ucitel => { ec.insert(aura(gdd::UCITEL_TOWER_SLOW, 1.0, 0.0, 0.0, false)); }
            BossKind::Sef => { ec.insert((Enrage { hp_frac: gdd::SEF_ENRAGE.0, speed_bonus: gdd::SEF_ENRAGE.1, size_bonus: 0.0, flash: Color::srgba(1.0, 0.1, 0.1, 0.65) }, SpeedAura { bonus: gdd::SEF_SPEED_AURA, radius: r })); }
            BossKind::Tchyne => { ec.insert(aura(1.0, gdd::TCHYNE_TOWER_DMG, 0.0, 0.0, false)); }
            BossKind::DanovyUrad => { ec.insert(aura(1.0, 1.0, gdd::URAD_DISABLE.0, gdd::URAD_DISABLE.1, true)); }
            BossKind::Babicka => { ec.insert(aura(1.0, 1.0, gdd::BABICKA_STUN.0, gdd::BABICKA_STUN.1, false)); }
            BossKind::Mama => { ec.insert(aura(1.0, 1.0, gdd::MAMA_CALL.0, gdd::MAMA_CALL.1, true)); }
        }
    }
    let unit_mesh = assets.unit_circle.clone();
    let slow_mat = assets.slow_mat.clone();
    let label = format!("{:.0}", s.hp);
    let aura_ring = if s.ctype == CreepType::Influencer && s.boss.is_none() {
        Some((meshes.add(Annulus::new(0.99, 1.0)), materials.add(ColorMaterial::from_color(Color::srgba(1.0, 0.5, 0.8, 0.35)))))
    } else { None };
    let shield_ring = if s.ctype == CreepType::AdBlock && s.boss.is_none() { Some(materials.add(ColorMaterial::from_color(Color::srgba(0.7, 0.85, 1.0, 0.9)))) } else { None };
    ec.with_children(|parent| {
        if let Some((mesh, mat)) = aura_ring {
            let rr = gdd::INFLUENCER_RADIUS * CELL;
            parent.spawn((Mesh2d(mesh), MeshMaterial2d(mat), Transform::from_xyz(0.0, 0.0, -0.3).with_scale(Vec3::new(rr, rr, 1.0))));
        }
        if let Some(mat) = shield_ring {
            parent.spawn((Mesh2d(assets.unit_circle.clone()), MeshMaterial2d(mat), Transform::from_xyz(0.0, 0.0, 0.05).with_scale(Vec3::new(radius + 3.0, radius + 3.0, 1.0)), ShieldRing));
        }
        if let Some(name) = name {
            parent.spawn((Text2d::new(name), TextFont { font_size: 11.0, ..default() }, TextColor(Color::srgb(1.0, 0.85, 0.2)), Transform::from_xyz(0.0, radius + 48.0, 0.4)));
        }
        parent.spawn((Sprite { color: Color::srgb(0.1, 0.1, 0.1), custom_size: Some(Vec2::new(34.0, 6.0)), ..default() }, Transform::from_xyz(0.0, radius + 14.0, 0.2), HpBarBg));
        parent.spawn((Sprite { color: Color::srgb(0.2, 0.9, 0.2), custom_size: Some(Vec2::new(32.0, 4.0)), ..default() }, Transform::from_xyz(0.0, radius + 14.0, 0.3), HpBarFill));
        parent.spawn((Text2d::new(label), TextFont { font_size: if s.role == CreepRole::Small { 10.0 } else { 12.0 }, ..default() }, TextColor(Color::WHITE), Transform::from_xyz(0.0, radius + 26.0, 0.4), HpBarText, CreepHpText));
        parent.spawn((Text2d::new(""), TextFont { font_size: 9.0, ..default() }, TextColor(Color::srgb(0.4, 0.8, 1.0)), Transform::from_xyz(0.0, radius + 36.0, 0.4), CreepStatusText));
        let outline_radius = radius + FROST_OUTLINE_MAX_EXTRA;
        parent.spawn((Mesh2d(unit_mesh), MeshMaterial2d(slow_mat), Transform::from_xyz(0.0, 0.0, -0.1).with_scale(Vec3::new(outline_radius, outline_radius, 1.0)), SlowOutline, Visibility::Hidden));
    });
}

// modry krouzek stitu (AdBlock); zmizi, kdyz stit dojde
#[derive(Component)] pub struct ShieldRing;

// automaticka vlna z GDD 10 na zadane lajny: mali creepove, za nimi velci, uplne vzadu boss
pub fn spawn_round_wave(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>, assets: &CreepAssets, asset_server: &AssetServer, wave: u32, lanes: &[Side]) {
    let w = wave_def(wave);
    let scale = gdd::map_hp_scale(); // mapa 9 x 16: HP z tabulky GDD x tolik
    let mut lineup: Vec<(CreepType, CreepRole, Option<BossKind>, f32, u32)> = Vec::new();
    let small_leak = if wave >= gdd::LAST_WAVE { gdd::LEAK_BIG } else { gdd::LEAK_SMALL }; // vlna 30+: "smisena elite"
    for i in 0..w.small.1 {
        let t = if w.mixed { gdd::mixed_type(i) } else { w.small.0 };
        lineup.push((t, CreepRole::Small, None, w.small.2 * scale, small_leak));
    }
    if let Some((t, n, hp)) = w.big { for _ in 0..n { lineup.push((t, CreepRole::Big, None, hp * scale, gdd::LEAK_BIG)); } }
    if let Some((b, hp)) = w.boss { lineup.push((CreepType::Wojak, CreepRole::Boss, Some(b), hp * scale, gdd::LEAK_BOSS)); }
    println!("Kolo {}: {}x {} {} HP{}{}", wave, w.small.1, creep_def(w.small.0).name, w.small.2,
        w.big.map_or(String::new(), |(t, n, hp)| format!(" + {}x {} {} HP", n, creep_def(t).name, hp)),
        w.boss.map_or(String::new(), |(b, hp)| format!(" + BOSS {} {} HP", boss_def(b).name, hp)));
    for &side in lanes {
        let mut rng = rand::thread_rng();
        for (i, &(t, role, boss, hp, leak)) in lineup.iter().enumerate() {
            let x = side.lane_x() + rng.gen_range(-LANE_W * 0.35..LANE_W * 0.35);
            let y = LANE_Y + LANE_H / 2.0 + SPAWN_ABOVE + i as f32 * 20.0 + rng.gen_range(-6.0..6.0);
            let kill_gold = if boss.is_some() { gdd::BOSS_KILL_GOLD } else { creep_def(t).kill_gold };
            spawn_creep(commands, assets, meshes, materials, asset_server, side, CreepSpec { ctype: t, role, boss, hp, leak, kill_gold, sent: false, copy: false, pos: Vec2::new(x, y), speed_bonus: 0.0 });
        }
    }
}

pub fn move_creeps_maze(
    mut commands: Commands,
    mut creeps: Query<(Entity, &mut Transform, &Creep, &Side, Option<&SlowDebuff>, Option<&crate::components::StunDebuff>, Option<&mut Knockback>, Option<&mut crate::components::Confused>, Option<&AuraSpeed>, Option<&RandomSpeed>, Has<crate::components::Frozen>, Option<&crate::components::Freeze>), (With<Creep>, Without<crate::components::Tower>)>,
    sides: Res<Sides>,
    time: Res<Time>,
    paused: Res<WavePaused>,
) {
    if paused.0 { return; }
    for (e, mut tf, creep, &side, slow_opt, stun_opt, knock_opt, confused, aura_speed, random_speed, frozen, freezing) in creeps.iter_mut() {
        // Loading: 99%: normalni creep zustava zmrzly do konce kola, boss jen po dobu Freeze
        if frozen || freezing.map_or(false, |f| !f.timer.finished()) { continue; }
        let grid = &sides.get(side).grid; // kazdy creep chodi bludistem sve lajny
        let path = &sides.get(side).path;
        // odhozeni dozadu (smerem na start): leti nahoru, dokud neurazi zadanou vzdalenost
        if let Some(mut k) = knock_opt {
            let step = (k.speed * time.delta_secs()).min(k.remaining);
            tf.translation.y += step;
            k.remaining -= step;
            if k.remaining <= 0.0 { commands.entity(e).remove::<Knockback>(); }
            continue;
        }
        if let Some(stun) = stun_opt { if !stun.timer.finished() { continue; } }
        // rychlost: typ creepa x zpomaleni (spolecny limit 50 %) x aura rychlosti x nahodna rychlost Brambory
        let slow = slow_opt.map_or(1.0, |s| s.factor.max(1.0 - gdd::SLOW_CAP));
        let speed_factor = creep.speed_mul * slow * (1.0 + aura_speed.map_or(0.0, |a| a.0)) * random_speed.map_or(1.0, |r| r.mul);
        // ILLUSION: zmateny creep jde svym nahodnym smerem, dokud neujde vzdalenost nebo nenarazi na vez / okraj lajny
        if let Some(mut c) = confused {
            let step = (CREEP_BASE_SPEED * creep.speed_mul * time.delta_secs()).min(c.remaining);
            let next = tf.translation.truncate() + c.dir * step;
            let free = world_to_grid(side, next.x, next.y).map_or(false, |(r, cc)| !grid.blocked[r][cc]);
            if free && step > 0.0 {
                tf.translation.x = next.x;
                tf.translation.y = next.y;
                c.remaining -= step;
                continue;
            }
            commands.entity(e).remove::<crate::components::Confused>();
        }
        let pos = tf.translation.truncate();
        let Some((row, col)) = world_to_grid(side, pos.x, pos.y) else {
            // nad lajnou: dojit vodorovne nad nejblizsi otevreny vstup (horni bunka s cestou), pak dolu; zadny vstup = cekat (Pepa to resi)
            let step = CREEP_BASE_SPEED * speed_factor * time.delta_secs();
            let mut target_x: Option<f32> = None;
            if pos.y > LANE_Y + LANE_H / 2.0 {
                for c in 0..COLS {
                    if grid.blocked[ROWS - 1][c] || path.dist[ROWS - 1][c].is_none() { continue; }
                    let cx = grid_to_world(side, ROWS - 1, c).x;
                    if target_x.map_or(true, |t| (cx - pos.x).abs() < (t - pos.x).abs()) { target_x = Some(cx); }
                }
            }
            match target_x {
                Some(tx) if (tx - pos.x).abs() > 3.0 => { tf.translation.x += (tx - pos.x).signum() * step.min((tx - pos.x).abs()); }
                None if pos.y > LANE_Y + LANE_H / 2.0 => { tf.translation.y = (pos.y - step).max(LANE_Y + LANE_H / 2.0 + creep.base_radius); }
                _ => { tf.translation.y -= step; }
            }
            continue;
        };
        let mut best: Option<(usize, usize, i32)> = None;
        if row == 0 { tf.translation.y -= CREEP_BASE_SPEED * speed_factor * time.delta_secs(); continue; } // posledni rada: rovne ven pod lajnu
        for (dr, dc) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let nr = row as isize + dr;
            let nc = col as isize + dc;
            if nr < 0 || nr >= ROWS as isize || nc < 0 || nc >= COLS as isize { continue; }
            let (nr, nc) = (nr as usize, nc as usize);
            if grid.blocked[nr][nc] { continue; }
            if let Some(d) = path.dist[nr][nc] {
                if best.map_or(true, |b| d < b.2) { best = Some((nr, nc, d)); }
            }
        }
        if let Some((nr, nc, _)) = best {
            let target = grid_to_world(side, nr, nc);
            let dir = (target - pos).normalize_or_zero();
            tf.translation.x += dir.x * CREEP_BASE_SPEED * speed_factor * time.delta_secs();
            tf.translation.y += dir.y * CREEP_BASE_SPEED * speed_factor * time.delta_secs();
        } else if row > 0 && !grid.blocked[row - 1][col] {
            tf.translation.y -= CREEP_BASE_SPEED * speed_factor * time.delta_secs();
        }
    }
}

// === SCHOPNOSTI CREEPU (GDD 9) ===

// stit pohlti damage (AdBlock, Mama): kolik HP od minula ubylo, tolik se vrati ze stitu, dokud nedojde.
// Bez stitu (dosel / Danovy Urad ho zrusil) uz pruzarne zbrane nejsou oslabene.
pub fn shield_system(
    mut commands: Commands,
    mut q: Query<(Entity, &mut Health, Option<&mut Shield>, &mut DmgTarget, Option<&Children>)>,
    rings: Query<(), With<ShieldRing>>,
) {
    for (e, mut hp, shield, mut target, children) in q.iter_mut() {
        let Some(mut sh) = shield else { if target.0.shielded { target.0.shielded = false; } continue; };
        let lost = sh.prev - hp.0;
        if lost > 0.0 {
            let absorbed = lost.min(sh.hp);
            hp.0 += absorbed;
            sh.hp -= absorbed;
        }
        sh.prev = hp.0;
        target.0.shielded = sh.hp > 0.0;
        if sh.hp <= 0.0 {
            commands.entity(e).remove::<Shield>();
            if let Some(children) = children { for &c in children.iter() { if rings.contains(c) { commands.entity(c).despawn(); } } }
        }
    }
}

// regenerace Wi-Fi Upira: kdyz 2 s nedostal zasah, leci 1,5 % max HP za sekundu
pub fn regen_system(time: Res<Time>, paused: Res<WavePaused>, mut q: Query<(&mut Health, &MaxHealth, &mut Regen, Option<&BurnDebuff>), Without<crate::components::Cursed>>) {
    if paused.0 { return; }
    let dt = time.delta_secs();
    for (mut hp, max_hp, mut r, burn) in q.iter_mut() {
        if hp.0 < r.prev - 0.001 { r.idle = 0.0; } else { r.idle += dt; }
        if r.idle >= gdd::WIFI_REGEN_IDLE && hp.0 > 0.0 && hp.0 < max_hp.0 {
            let cut = 1.0 - burn.map_or(0.0, |b| b.regen_cut); // Quarantine snizi regeneraci
            hp.0 = (hp.0 + max_hp.0 * gdd::WIFI_REGEN * cut * dt).min(max_hp.0);
        }
        r.prev = hp.0;
    }
}

// aura rychlosti (Influencer, Sef z Prace): creepove v radiu jdou rychleji (bere se nejvetsi bonus)
pub fn speed_aura_system(
    mut commands: Commands,
    grid: Res<crate::resources::CreepGrid>,
    mut near: Local<Vec<(Entity, Vec2)>>,
    mut bonus: Local<std::collections::HashMap<Entity, f32>>,
    auras: Query<(Entity, &Transform, &SpeedAura), Without<crate::components::Cursed>>,
    mut creeps: Query<(Entity, Option<&mut AuraSpeed>), With<Creep>>,
) {
    bonus.clear();
    for (a_ent, tf, aura) in auras.iter() {
        near.clear();
        grid.query(tf.translation.truncate(), aura.radius, &mut near);
        for &(e, _) in near.iter() {
            if e == a_ent { continue; }
            let b = bonus.entry(e).or_insert(0.0);
            *b = b.max(aura.bonus);
        }
    }
    for (e, cur) in creeps.iter_mut() {
        let want = bonus.get(&e).copied().unwrap_or(0.0);
        match cur {
            Some(mut c) => { if c.0 != want { c.0 = want; } }
            None if want > 0.0 => { commands.entity(e).try_insert(AuraSpeed(want)); }
            None => {}
        }
    }
}

// Lagujici Brambora: kazde 3 s nahodna rychlost 0,8-1,3x
pub fn random_speed_system(time: Res<Time>, paused: Res<WavePaused>, mut q: Query<&mut RandomSpeed>) {
    if paused.0 { return; }
    let mut rng = rand::thread_rng();
    for mut r in q.iter_mut() {
        if r.timer.tick(time.delta()).just_finished() { r.mul = rng.gen_range(gdd::BRAMBORA_SPEED.0..gdd::BRAMBORA_SPEED.1); }
    }
}

// bossove (GDD 11): Pan Ucitel si kazdych 8 s na 2 s zvedne fyzickou odolnost, Mama ma tri faze
pub fn boss_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    wave: Res<WaveCount>,
    assets: Res<CreepAssets>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut bosses: Query<(Entity, &Transform, &Side, &mut Boss, &mut Creep, &Health, &MaxHealth, &mut DmgTarget, Option<&mut Shield>), Without<crate::components::Cursed>>,
) {
    if paused.0 { return; }
    let dt = time.delta_secs();
    for (e, tf, &side, mut boss, mut creep, hp, max_hp, mut target, shield) in bosses.iter_mut() {
        match boss.kind {
            BossKind::Ucitel => {
                if boss.a.tick(time.delta()).just_finished() { boss.guard_left = gdd::UCITEL_GUARD.1; }
                boss.guard_left = (boss.guard_left - dt).max(0.0);
                target.0.phys_guard = if boss.guard_left > 0.0 { gdd::UCITEL_GUARD.2 } else { 0.0 };
            }
            BossKind::Mama => {
                let frac = hp.0 / max_hp.0.max(1.0);
                let phase = if frac > gdd::MAMA_PHASES.0 { 1 } else if frac > gdd::MAMA_PHASES.1 { 2 } else { 3 };
                if phase == 3 && boss.phase != 3 {
                    creep.speed_mul += gdd::MAMA_RAGE.0;
                    target.0.true_bonus = gdd::MAMA_RAGE.1;
                }
                if phase != boss.phase {
                    boss.phase = phase;
                    let every = if phase == 2 { gdd::MAMA_SHIELD.0 } else { gdd::MAMA_SUMMON_EVERY };
                    boss.b = Timer::from_seconds(every, TimerMode::Repeating);
                }
                if !boss.b.tick(time.delta()).just_finished() { continue; }
                if phase == 1 {
                    // privola maleho Kopirovaciho Bota (20 % HP maleho creepa vlny)
                    let small = wave_def(wave.0.max(1)).small.2 * gdd::map_hp_scale();
                    let pos = tf.translation.truncate() + Vec2::new(0.0, 20.0);
                    spawn_creep(&mut commands, &assets, &mut meshes, &mut materials, &asset_server, side, CreepSpec { ctype: CreepType::KopirBot, role: CreepRole::Small, boss: None, hp: small * gdd::KOPIR_COPY_HP, leak: gdd::LEAK_SMALL, kill_gold: gdd::COPY_KILL_GOLD, sent: false, copy: true, pos, speed_bonus: 0.0 });
                } else if phase == 2 {
                    let add = max_hp.0 * gdd::MAMA_SHIELD.1;
                    match shield {
                        Some(mut s) => { s.hp += add; }
                        None => { commands.entity(e).try_insert(Shield { hp: add, prev: hp.0 }); }
                    }
                }
            }
            _ => {}
        }
    }
}

const ENRAGE_FLASH_SECS: f32 = 0.6; // jak dlouho cervene probliknuti trva
const ENRAGE_BLINKS: f32 = 3.0;     // kolikrat za tu dobu probliknou

// blikani cerveneho kolecka pres telo; po dobehnuti casu se smaze (jen pri enrage, ne kazdy snimek u vsech)
pub fn enrage_flash_system(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut EnrageFlash, &mut Visibility)>,
) {
    for (e, mut f, mut vis) in q.iter_mut() {
        f.timer.tick(time.delta());
        if f.timer.finished() {
            if let Some(mut ec) = commands.get_entity(e) { ec.despawn(); } // get_entity: rodic mohl byt mezitim smazan
            continue;
        }
        let on = (f.timer.fraction() * ENRAGE_BLINKS * 2.0) as u32 % 2 == 0; // sudy = svici, lichy = zhasnuto
        let want = if on { Visibility::Visible } else { Visibility::Hidden };
        if *vis != want { *vis = want; }
    }
}

// ENRAGE: kdyz HP klesne pod hranici z tabulky (wave_def::enrage_for), jednotka jednou zrychli a zvetsi se; pak se komponenta odebere (system ji dal nehlida)
pub fn enrage_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    assets: Res<CreepAssets>,
    mut q: Query<(Entity, &Health, &MaxHealth, &Enrage, &mut Creep, Option<&mut Sprite>, Option<&mut Mesh2d>)>,
) {
    for (e, hp, max_hp, enrage, mut creep, sprite, mesh) in q.iter_mut() {
        if hp.0 <= 0.0 || hp.0 > max_hp.0 * enrage.hp_frac { continue; } // mrtva se preskoci, zdrava ceka
        creep.speed_mul += enrage.speed_bonus; // +30 % = 1.0 -> 1.3
        // zvetseni JEN tela (HP bar a text zustavaji): obrazek pres custom_size, kolecko novym meshem (jen pri enrage = zridka)
        if enrage.size_bonus > 0.0 {
            let new_r = creep.base_radius * (1.0 + enrage.size_bonus);
            creep.base_radius = new_r; // obrys slow a castice se ridi touhle hodnotou
            if let Some(mut s) = sprite { s.custom_size = Some(Vec2::splat(new_r * 2.0)); }
            else if let Some(mut m) = mesh { m.0 = meshes.add(Circle::new(new_r)); }
        }
        // cervene probliknuti: kolecko pres telo (sdileny vyplneny kruh), barva z tabulky
        let flash_r = creep.base_radius;
        let flash_mat = materials.add(ColorMaterial::from_color(enrage.flash));
        commands.entity(e).with_children(|p| {
            p.spawn((
                Mesh2d(assets.shadow_mesh.clone()),
                MeshMaterial2d(flash_mat),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::new(flash_r, flash_r, 1.0)),
                EnrageFlash { timer: Timer::from_seconds(ENRAGE_FLASH_SECS, TimerMode::Once) },
            ));
        });
        if let Some(mut ec) = commands.get_entity(e) { ec.remove::<Enrage>(); }
    }
}

pub fn update_outline(
    q_creeps: Query<(&Children, &Creep, Option<&SlowDebuff>), With<Creep>>,
    mut q_slow_outline: Query<(&mut Visibility, &mut Transform), With<SlowOutline>>,
) {
    for (children, creep, slow_opt) in q_creeps.iter() {
        let current_radius = creep.base_radius;
        for &child in children.iter() {
            if let Ok((mut vis, mut tf)) = q_slow_outline.get_mut(child) {
                if let Some(slow) = slow_opt {
                    // sdileny kruh o polomeru 1 -> scale = polomer (zadny novy mesh kazdy snimek)
                    let total_radius = (current_radius + FROST_OUTLINE_MAX_EXTRA * slow.timer.fraction_remaining()).max(0.1);
                    tf.scale = Vec3::new(total_radius, total_radius, 1.0);
                    if *vis != Visibility::Visible { *vis = Visibility::Visible; }
                } else if *vis != Visibility::Hidden { *vis = Visibility::Hidden; }
            }
        }
    }
}

pub fn update_hp_display(
    q_creeps: Query<(Ref<Health>, &Children, &Creep, Option<&SlowDebuff>, Option<&BurnDebuff>), With<Creep>>,
    mut q_hp: Query<&mut Text2d, (With<CreepHpText>, Without<CreepStatusText>, Without<SlowOutline>, Without<HpBarBg>, Without<HpBarFill>)>,
    mut q_status: Query<&mut Text2d, (With<CreepStatusText>, Without<CreepHpText>)>,
) {
    for (hp, children, creep, slow_opt, burn_opt) in q_creeps.iter() {
        let hp_changed = hp.is_changed(); // HP text prepisovat jen kdyz se zmenilo HP
        let status = match (slow_opt.is_some(), burn_opt.is_some()) { (true, true) => "SLOW BURN ", (true, false) => "SLOW ", (false, true) => "BURN ", _ => "" };
        for &child in children.iter() {
            if hp_changed {
                if let Ok(mut txt) = q_hp.get_mut(child) {
                    let s = if creep.is_mega { format!("MEGA {:.0}", hp.0.max(0.0)) } else { format!("{:.0}", hp.0.max(0.0)) };
                    if txt.0 != s { txt.0 = s; } // stejny text = zadny zapis = zadny relayout textu
                }
            }
            if let Ok(mut txt) = q_status.get_mut(child) {
                if txt.0 != status { txt.0 = status.to_string(); }
            }
        }
    }
}

pub fn update_hp_bar(
    q_creeps: Query<(Ref<Health>, &MaxHealth, &Children), With<Creep>>,
    mut q_fill: Query<(&mut Sprite, &mut Transform), (With<HpBarFill>, Without<HpBarBg>)>,
) {
    for (hp, max_hp, children) in q_creeps.iter() {
        if !hp.is_changed() { continue; } // bar prekreslit jen kdyz se zmenilo HP
        let frac = (hp.0 / max_hp.0.max(1.0)).clamp(0.0, 1.0);
        for &child in children.iter() {
            if let Ok((mut sprite, _tf)) = q_fill.get_mut(child) {
                let full_w = 32.0;
                sprite.custom_size = Some(Vec2::new(full_w * frac, 4.0));
                // barva: zelena -> zluta -> cervena
                let col = if frac > 0.6 { Color::srgb(0.2, 0.9, 0.2) } else if frac > 0.3 { Color::srgb(0.9, 0.9, 0.2) } else { Color::srgb(0.9, 0.2, 0.2) };
                sprite.color = col;
            }
        }
    }
}

// smrt a pruchod creepu (GDD 2 a 4): kill gold podle typu, boss = diamant (nebo 400 g) + 150 g, Kopirovaci Bot se rozpadne,
// pruchod = pretahovana o zivoty (od vlny 26 bere aspon 2 a dava o 1 mene), propusteny boss da diamant souperi,
// creep, ktery prosel, jde lajnou znovu odshora se zbylym HP (a pri dalsim pruchodu zase bere zivoty);
// boss, ktery uz jednou prosel, pri zabiti diamant neda. Po vlne 30 pri sudden death konci zapas prvnim pruchodem
pub fn despawn_dead_and_count(
    mut commands: Commands,
    mut sides: ResMut<Sides>,
    mut over: ResMut<MatchOver>,
    mut stats: ResMut<MatchStats>,
    wave: Res<WaveCount>,
    time: Res<Time>,
    assets: Res<CreepAssets>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    q_creeps: Query<(Entity, &Transform, &Health, &MaxHealth, &Creep, &Side, Has<SentUnit>, Option<&crate::components::DeathExplosion>, Has<CopyOnDeath>, Option<&Boss>, Has<crate::components::Leaked>), With<Creep>>,
    mode: Res<GameMode>,
) {
    let mut blasts = Vec::new();
    let now = time.elapsed_secs();
    for (e, tf, hp, max_hp, creep, &side, sent, death_explosion, copies, boss, leaked) in q_creeps.iter() {
        let pos = tf.translation.truncate();
        if over.0.is_some() && hp.0 <= 0.0 {
            commands.entity(e).despawn_recursive();
            continue;
        }
        if hp.0 <= 0.0 {
            commands.entity(e).despawn_recursive();
            if let Some(blast) = death_explosion { blasts.push((e, side, pos, blast.damage, blast.radius)); }
            // Kopirovaci Bot: 2 kopie s 20 % max HP (kopie se uz dal nekopiruji)
            if copies {
                for i in 0..gdd::KOPIR_COPIES {
                    let off = Vec2::new(if i == 0 { -8.0 } else { 8.0 }, 4.0);
                    spawn_creep(&mut commands, &assets, &mut meshes, &mut materials, &asset_server, side, CreepSpec { ctype: CreepType::KopirBot, role: CreepRole::Small, boss: None, hp: max_hp.0 * gdd::KOPIR_COPY_HP, leak: gdd::LEAK_SMALL, kill_gold: if sent { 0 } else { gdd::COPY_KILL_GOLD }, sent, copy: true, pos: pos + off, speed_bonus: 0.0 });
                }
            }
            // gold dostane ten, na ci lajne creep padl; poslane jednotky gold nedavaji
            if sent { continue; }
            let st = sides.get_mut(side);
            let mul = if st.gold_boost_timer > 0.0 { 2 } else { 1 };
            st.gold += creep.kill_gold * mul;
            if boss.is_some() {
                if !leaked { award_boss_diamond(&mut sides, side); } // boss na druhem pruchodu diamant neda
                if wave.0 >= gdd::LAST_WAVE { stats.last_boss_kill[side.idx()] = Some(now); }
            }
        } else if tf.translation.y < LANE_Y - LANE_H / 2.0 - 10.0 {
            if over.0.is_some() || mode.is_test() { commands.entity(e).despawn_recursive(); continue; } // po konci zapasu / v testu se uz nic nepocita
            // jde znovu odshora te same lajny se zbylym HP
            let x = side.lane_x() + rand::thread_rng().gen_range(-LANE_W * 0.35..LANE_W * 0.35);
            let top = Vec3::new(x, LANE_Y + LANE_H / 2.0 + crate::constants::SPAWN_ABOVE, tf.translation.z);
            commands.entity(e).insert((Transform::from_translation(top), crate::components::Leaked)).remove::<Knockback>();
            let (loser, winner) = (side, side.other());
            if stats.first_leak.is_none() {
                stats.first_leak = Some(crate::resources::LeakRecord {
                    wave: wave.0,
                    side: loser,
                    game_seconds: time.elapsed_secs(),
                });
            }
            stats.leaks[loser.idx()] += 1;
            if stats.sudden_death {
                over.0 = Some(winner);
                println!("SUDDEN DEATH: prosel creep na lajne {:?} - vitez {:?}", loser, winner);
                continue;
            }
            let (lost, gained) = gdd::leak_lives(creep.leak_cost, wave.0);
            let lost = lost.min(sides.get(loser).lives);
            sides.get_mut(loser).lives -= lost;
            // v SOLO zadny souper neni: zivoty ani diamant nikdo neziska
            if mode.has_bot() { sides.get_mut(winner).lives = (sides.get(winner).lives + gained.min(lost)).min(TOTAL_LIVES); }
            if let Some(b) = boss.filter(|_| !leaked) {
                if mode.has_bot() { award_boss_diamond(&mut sides, winner); } // propusteny boss (poprve): diamant dostane souper
                if b.kind == BossKind::DanovyUrad { let st = sides.get_mut(loser); st.gold = (st.gold - gdd::URAD_LEAK_GOLD).max(0); }
            }
            if sides.get(loser).lives == 0 && std::env::var("SIM_ENDLESS").is_err() { // SIM_ENDLESS=1: simulace bot vs bot nekonci
                over.0 = Some(winner);
                println!("KONEC ZAPASU - vitez {:?}", winner);
            }
            println!("PROSLO na lajne {:?}! Zivoty: hrac {} / bot {}", side, sides.get(Side::Player).lives, sides.get(Side::Bot).lives);
        }
    }
    // smrtici exploze (Toustovac R7): zasahne okolni creepy te same lajny
    for (origin, side, pos, damage, radius) in blasts {
        for (target, tf, hp, _, _, &target_side, _, _, _, _, _) in q_creeps.iter() {
            if target == origin || hp.0 <= 0.0 || target_side != side { continue; }
            if tf.translation.truncate().distance_squared(pos) <= radius * radius {
                commands.entity(target).insert(Health(hp.0 - damage));
            }
        }
    }
}

// boss (zabity nebo propusteny) da diamant; kdo uz ma diamanty na obe Special veze az na R3, dostane misto nej 400 goldu
pub fn award_boss_diamond(sides: &mut Sides, side: Side) {
    let st = sides.get_mut(side);
    let ranks: Vec<u32> = crate::special_slots::deck_specials(&st.deck).iter()
        .filter_map(|&k| crate::special::special_index(k)).map(|i| st.special_ranks[i]).collect();
    if st.diamonds < gdd::diamonds_needed(&ranks) {
        st.diamonds += 1;
        println!("{:?} ziskal diamant (ma {})", side, st.diamonds);
    } else {
        st.gold += gdd::DIAMOND_GOLD;
        println!("{:?} uz diamant nepotrebuje: +{}G", side, gdd::DIAMOND_GOLD);
    }
}

// Startup: sdilene meshe/materialy creepu
pub fn setup_creep_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    commands.insert_resource(CreepAssets {
        unit_circle: meshes.add(Annulus::new(0.88, 1.0)), // tenky kruh (obrys), velikost se dela pres scale
        slow_mat: materials.add(ColorMaterial::from_color(Color::srgba(0.2, 0.6, 1.0, 0.85))),
        shadow_mesh: meshes.add(Circle::new(1.0)), // vyplneny kruh, z nej se scale dela elipsa
    });
}

// === POSILANE JEDNOTKY (GDD 4.4, panel S) ===

// muze strana poslat jednotku? (limity 12 za vlnu a 2 Mini-Bossove za vlnu; v testu bez limitu)
// === LOADING: 99% - FREEZE ===
// Normalni creep se zmrazi natrvalo (do konce kola), boss postupne kratsi dobu a pak se uz nezmrazi:
// 5 s -> 3 s -> 1,5 s -> 0,6 s -> imunita.
const BOSS_FREEZE_SECS: [f32; 4] = [5.0, 3.0, 1.5, 0.6];

pub fn freeze_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    requests: Query<(Entity, &Creep, Option<&crate::components::FreezeResist>, Has<crate::components::Frozen>, Has<crate::components::Freeze>, Has<crate::components::FreezeImmune>), Added<crate::components::FreezeRequest>>,
    mut freezing: Query<(Entity, &mut crate::components::Freeze)>,
) {
    if paused.0 { return; }
    // docasne mrazeni bossu odtika a po vyprseni se sundá
    for (e, mut f) in freezing.iter_mut() {
        f.timer.tick(time.delta());
        if f.timer.finished() { commands.entity(e).remove::<crate::components::Freeze>(); }
    }
    for (e, creep, resist, frozen, is_freezing, immune) in requests.iter() {
        commands.entity(e).remove::<crate::components::FreezeRequest>();
        if frozen || is_freezing || immune { continue; } // uz je oznaceny
        if creep.is_boss {
            // boss: 5 s -> 3 s -> 1,5 s -> 0,6 s -> imunita
            let n = resist.map_or(0, |r| r.hits);
            if let Some(&secs) = BOSS_FREEZE_SECS.get(n as usize) {
                commands.entity(e).insert((
                    crate::components::Freeze { timer: Timer::from_seconds(secs, TimerMode::Once) },
                    crate::components::FreezeResist { hits: n + 1 },
                ));
            } else {
                commands.entity(e).insert(crate::components::FreezeImmune);
            }
        } else {
            commands.entity(e).insert(crate::components::Frozen);
        }
    }
}

// zaplati, zapocita income (vyplati se az pri dalsim ticku) a posle jednotku na lajnu `target`
// (None = SOLO: souper neni, jednotka odejde mimo mapu a zustane jen cena a income, aby ekonomika byla jako proti botovi).
// Rychlost od Express Routeru se zamkne pri odeslani (pozdejsi upgrade uz jednotku nezrychli).
pub fn send_unit(commands: &mut Commands, assets: &CreepAssets, meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>, asset_server: &AssetServer, sides: &mut Sides, stats: &mut MatchStats, from: Side, target: Option<Side>, kind: u8, wave: u32) {
    let def = send_def(kind);
    let st = sides.get_mut(from);
    st.gold -= def.cost;
    st.income.amount += def.income as f32;
    let speed_bonus = crate::tower_def::special_bonus(st.special_ranks[(crate::special::EXPRESS_ROUTER - crate::special::ACCOUNTING_DAEMON) as usize]);
    stats.sends[from.idx()] += 1;
    if def.mini_boss { stats.mini_bosses[from.idx()] += 1; }
    let Some(target) = target else { return; };
    let x = target.lane_x() + rand::thread_rng().gen_range(-LANE_W * 0.35..LANE_W * 0.35);
    let pos = Vec2::new(x, LANE_Y + LANE_H / 2.0 + SPAWN_ABOVE);
    let role = if def.mini_boss { CreepRole::MiniBoss } else if def.leak >= 2 { CreepRole::Big } else { CreepRole::Small };
    spawn_creep(commands, assets, meshes, materials, asset_server, target, CreepSpec { ctype: def.creep, role, boss: None, hp: send_hp(kind, wave) * gdd::map_hp_scale(), leak: def.leak, kill_gold: 0, sent: true, copy: false, pos, speed_bonus });
}

// klepnuti na jednotku v panelu S: odesle se az PO PUSTENI prstu (a jen kdyz se prst netahl = neposouval panel)
const TAP_MOVE_MAX: f32 = 24.0; // vic pixelu pohybu prstu nez tohle = tah (posouvani), ne klepnuti (prst na skle sebou skube)
pub fn send_unit_system(
    mut commands: Commands,
    q_items: Query<(&Interaction, &SendPanelItem), Changed<Interaction>>,
    touches: Res<Touches>,
    mut pressed: Local<Option<u8>>, // ktera jednotka je prave stisknuta
    mut moved: Local<f32>,          // kolik se prst pohnul od stisku
    mut sides: ResMut<Sides>,
    mut stats: ResMut<MatchStats>,
    round: Res<RoundState>,
    wave: Res<WaveCount>,
    over: Res<MatchOver>,
    assets: Res<CreepAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
    mode: Res<GameMode>,
    // hlaska hraci (ParamSet drzi pocet systemovych parametru pod limitem Bevy)
    mut msg: ParamSet<(Query<(&mut GuardianMsg, &mut Visibility)>, Query<&mut Text, With<GuardianMsgText>>)>,
) {
    macro_rules! show {
        ($text:expr) => {{
            let text: String = $text;
            for mut t in msg.p1().iter_mut() { t.0 = text.clone(); }
            for (mut m, mut vis) in msg.p0().iter_mut() {
                m.timer = Timer::from_seconds(4.0, TimerMode::Once);
                *vis = Visibility::Visible;
            }
        }};
    }
    // jak daleko je prst od mista stisku (Touch::delta() se v Bevy 0.15 pri stojicim prstu nevynuluje,
    // takze scitani delty delalo z kazdeho klepnuti tah a jednotka se neposlala)
    for t in touches.iter().chain(touches.iter_just_released()) { *moved = moved.max(t.distance().length()); }
    for (interaction, item) in q_items.iter() {
        let kind = send_item_tap(*interaction, item.0, &mut pressed, &mut moved);
        let Some(kind) = kind else { continue; };
        if over.0.is_some() { continue; }
        // v testu kdykoli, bez limitu a na vlastni lajnu (zkouseni vezi)
        if mode.is_test() {
            let mut st = MatchStats::default();
            send_unit(&mut commands, &assets, &mut meshes, &mut materials, &asset_server, &mut sides, &mut st, Side::Player, Some(Side::Player), kind, wave.0);
            show!(format!("Odeslano: {}", send_def(kind).name));
            continue;
        }
        // duvod, proc to nejde, se hraci ukaze primo ve hre (log na telefonu nevidi)
        if round.phase != RoundPhase::Running {
            show!("Posilat jednotky jde jen behem kola".to_string());
            continue;
        }
        let def = send_def(kind);
        let gold = sides.get(Side::Player).gold;
        if gold < def.cost {
            show!(format!("Malo goldu na {}: potreba {}G, mas {}G", def.name, def.cost, gold));
            continue;
        }
        send_unit(&mut commands, &assets, &mut meshes, &mut materials, &asset_server, &mut sides, &mut stats, Side::Player, mode.has_bot().then_some(Side::Bot), kind, wave.0);
        show!(format!("Odeslano: {} za {}G (+{} income)", def.name, def.cost, def.income));
    }
}

fn send_item_tap(interaction: Interaction, item: u8, pressed: &mut Option<u8>, moved: &mut f32) -> Option<u8> {
    if interaction == Interaction::Pressed {
        *pressed = Some(item);
        *moved = 0.0;
        return None;
    }
    if *pressed != Some(item) { return None; }
    *pressed = None;
    // pusteni nad polickem (Hovered) i tesne vedle (None) je porad klepnuti; tah = posouvani panelu
    if interaction != Interaction::Pressed && *moved <= TAP_MOVE_MAX { Some(item) } else { None }
}

// === ZELENE KOLECKO KOLEM LECENEHO CREEPA (pool, zadny spawn/despawn za behu) ===
const HEAL_RING_POOL_SIZE: usize = 60;
const HEAL_RING_SECS: f32 = 0.45;  // jak dlouho kolecko zije
const HEAL_RING_EXTRA: f32 = 14.0; // o kolik je na zacatku vetsi nez telo (pak se zmensi na telo)

#[derive(Component)]
pub struct HealRing { follow: Entity, timer: Timer, base_r: f32, active: bool }

#[derive(Resource, Default)]
pub struct HealRingPool { pub free: Vec<Entity> }

// Startup: predvytvori skryta kolecka (vlastni mesh/material, nezavisi na CreepAssets)
pub fn setup_heal_ring_pool(mut commands: Commands, mut pool: ResMut<HealRingPool>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let mesh = meshes.add(Annulus::new(0.85, 1.0));
    let mat = materials.add(ColorMaterial::from_color(Color::srgba(0.3, 1.0, 0.4, 0.85)));
    for _ in 0..HEAL_RING_POOL_SIZE {
        let e = commands.spawn((
            Mesh2d(mesh.clone()),
            MeshMaterial2d(mat.clone()),
            Transform::from_xyz(0.0, 0.0, 4.7),
            Visibility::Hidden,
            HealRing { follow: Entity::PLACEHOLDER, timer: Timer::from_seconds(HEAL_RING_SECS, TimerMode::Once), base_r: 1.0, active: false },
        )).id();
        pool.free.push(e);
    }
}

// kolecko jede s creepem a zmensuje se na jeho telo; po case (nebo kdyz creep zmizi) zpet do poolu
pub fn heal_ring_update_system(
    time: Res<Time>,
    mut pool: ResMut<HealRingPool>,
    creeps: Query<&Transform, (With<Creep>, Without<HealRing>)>,
    mut rings: Query<(Entity, &mut Transform, &mut HealRing, &mut Visibility)>,
) {
    for (e, mut tf, mut ring, mut vis) in rings.iter_mut() {
        if !ring.active { continue; } // volny slot z poolu
        ring.timer.tick(time.delta());
        let Ok(c_tf) = creeps.get(ring.follow) else { ring.active = false; *vis = Visibility::Hidden; pool.free.push(e); continue; };
        if ring.timer.finished() { ring.active = false; *vis = Visibility::Hidden; pool.free.push(e); continue; }
        let r = ring.base_r + HEAL_RING_EXTRA * ring.timer.fraction_remaining();
        tf.translation.x = c_tf.translation.x;
        tf.translation.y = c_tf.translation.y;
        tf.scale = Vec3::new(r, r, 1.0);
    }
}

// === LECENI (Priest) ===
const HEAL_TICK_SECS: f32 = 0.5; // lecit po davkach (mene zmen HP = mene prekreslovani HP baru)

pub fn heal_system(
    time: Res<Time>,
    paused: Res<WavePaused>,
    grid: Res<crate::resources::CreepGrid>,
    mut near: Local<Vec<(Entity, Vec2)>>, // znovupouzity buffer
    mut commands: Commands,
    mut ring_pool: ResMut<HealRingPool>,
    mut priests: Query<(Entity, &Transform, &mut Heal), Without<crate::components::Cursed>>, // prokleti lecitele neleci
    mut creeps: Query<(&mut Health, &MaxHealth, &Creep), With<Creep>>,
) {
    if paused.0 { return; }
    for (p_ent, p_tf, mut heal) in priests.iter_mut() {
        heal.tick.tick(time.delta());
        if !heal.tick.just_finished() { continue; }
        let amount = heal.hps * HEAL_TICK_SECS;
        near.clear();
        grid.query(p_tf.translation.truncate(), heal.radius, &mut near); // prostorova mrizka z minuleho snimku staci
        for &(c_ent, c_pos) in near.iter() {
            if c_ent == p_ent { continue; } // sebe nelecit
            if let Ok((mut hp, max_hp, creep)) = creeps.get_mut(c_ent) {
                if hp.0 > 0.0 && hp.0 < max_hp.0 {
                    hp.0 = (hp.0 + amount).min(max_hp.0); // zapis jen kdyz je co lecit
                    // zelene kolecko kolem lecene jednotky (z poolu; pozice se nastavi hned, aby neblikla na (0,0))
                    if let Some(ring) = ring_pool.free.pop() {
                        commands.entity(ring).insert((
                            Visibility::Visible,
                            Transform::from_xyz(c_pos.x, c_pos.y, 4.7).with_scale(Vec3::new(creep.base_radius, creep.base_radius, 1.0)),
                            HealRing { follow: c_ent, timer: Timer::from_seconds(HEAL_RING_SECS, TimerMode::Once), base_r: creep.base_radius, active: true },
                        ));
                    }
                }
            }
        }
    }
}

// === AURA (Captain) ===
const AURA_TICK_SECS: f32 = 0.5; // jak casto se aura prepocitava

// kazdych 0.5 s: creepi v radiu Captaina dostanou +hp_bonus max HP (jednou); kdo z aury vyjde / Captain zmizi, bonus ztrati
pub fn aura_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    grid: Res<crate::resources::CreepGrid>,
    mut acc: Local<f32>,
    mut near: Local<Vec<(Entity, Vec2)>>,   // znovupouzity buffer
    mut covered: Local<Vec<(Entity, f32)>>, // (creep v aure, bonus)
    captains: Query<(Entity, &Transform, &Aura), Without<crate::components::Cursed>>, // prokleta aura nefunguje
    mut creeps: Query<(Entity, &mut Health, &mut MaxHealth, Option<&AuraBuff>), With<Creep>>,
) {
    if paused.0 { return; }
    *acc += time.delta_secs();
    if *acc < AURA_TICK_SECS { return; }
    *acc = 0.0;
    covered.clear();
    for (c_ent, c_tf, aura) in captains.iter() {
        near.clear();
        grid.query(c_tf.translation.truncate(), aura.radius, &mut near);
        for &(e, _) in near.iter() {
            if e != c_ent && !covered.iter().any(|(ce, _)| *ce == e) { covered.push((e, aura.hp_bonus)); } // Captain sam bonus nema
        }
    }
    for (e, mut hp, mut max_hp, buff) in creeps.iter_mut() {
        let bonus = covered.iter().find(|(ce, _)| *ce == e).map(|(_, b)| *b);
        match (bonus, buff) {
            // vesel do aury a jeste bonus nema: max HP nahoru, bonus HP rovnou plne (mrtvou jednotku neoziveni)
            (Some(b), None) if hp.0 > 0.0 => {
                let delta = max_hp.0 * b;
                max_hp.0 += delta;
                hp.0 += delta;
                if let Some(mut ec) = commands.get_entity(e) { ec.try_insert(AuraBuff { delta }); }
            }
            // vysel z aury / Captain zmizel: bonus pryc, HP se oseknou na nove max
            (None, Some(buff)) => {
                max_hp.0 -= buff.delta;
                if hp.0 > max_hp.0 { hp.0 = max_hp.0; }
                if let Some(mut ec) = commands.get_entity(e) { ec.remove::<AuraBuff>(); }
            }
            _ => {}
        }
    }
}

// === ZPETNA STRELBA (Frost Archer) ===
// kazdych interval s: nejblizsi vez v dosahu dostane TowerSlow (pomalejsi strelba) + svetla car archer -> vez
pub fn shoot_back_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    mut bolt_pool: ResMut<crate::systems::effects::BoltPool>,
    mut archers: Query<(&Transform, &mut ShootBack)>,
    assets: Res<CreepAssets>,
    towers: Query<(Entity, &Transform, Has<TowerSlow>), (With<Tower>, Without<ShootBack>)>,
) {
    if paused.0 { return; }
    for (a_tf, mut sb) in archers.iter_mut() {
        sb.tick.tick(time.delta());
        if !sb.tick.just_finished() { continue; }
        let a_pos = a_tf.translation.truncate();
        let mut best: Option<(Entity, Vec2, f32, bool)> = None; // (vez, pozice, vzdalenost, uz zpomalena)
        for (t_ent, t_tf, slowed) in towers.iter() {
            let t_pos = t_tf.translation.truncate();
            let d = a_pos.distance(t_pos);
            if d <= sb.range && best.map_or(true, |b| d < b.2) { best = Some((t_ent, t_pos, d, slowed)); }
        }
        let Some((t_ent, t_pos, _, slowed)) = best else { continue; };
        if let Some(mut ec) = commands.get_entity(t_ent) {
            ec.try_insert(TowerSlow { timer: Timer::from_seconds(sb.secs, TimerMode::Once), factor: 1.0 - sb.slow });
            if !slowed {
                // znazorneni zmrazeni: ledovy ctverec + modry kruh kolem veze (jen pri prvnim zasahu; obnova jen prodlouzi cas)
                let ring = assets.unit_circle.clone();
                let ring_mat = assets.slow_mat.clone();
                ec.with_children(|p| {
                    p.spawn((Sprite { color: Color::srgba(0.6, 0.85, 1.0, 0.4), custom_size: Some(Vec2::splat(CELL - 4.0)), ..default() }, Transform::from_xyz(0.0, 0.0, 0.5), FrostOverlay));
                    p.spawn((Mesh2d(ring), MeshMaterial2d(ring_mat), Transform::from_xyz(0.0, 0.0, 0.6).with_scale(Vec3::new(CELL * 0.55, CELL * 0.55, 1.0)), FrostOverlay));
                });
            }
        }
        crate::systems::effects::spawn_bolt(&mut commands, &mut bolt_pool, a_pos, t_pos);
    }
}

// po uplynuti casu se slow veze odebere
pub fn tower_slow_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    overlays: Query<(), With<FrostOverlay>>,
    mut q: Query<(Entity, &mut TowerSlow, Option<&Children>)>,
) {
    if paused.0 { return; }
    for (e, mut s, children) in q.iter_mut() {
        s.timer.tick(time.delta());
        if s.timer.finished() {
            if let Some(mut ec) = commands.get_entity(e) { ec.remove::<TowerSlow>(); }
            // zmrazeni konci: smazat ledove znazorneni (child entity)
            if let Some(children) = children {
                for &c in children.iter() {
                    if overlays.contains(c) {
                        if let Some(mut ec) = commands.get_entity(c) { ec.despawn(); }
                    }
                }
            }
        }
    }
}

// === SHIMMER: pulzovani kruhu okolo tela (jen scale, zadny nowy mesh) ===
pub fn shimmer_system(time: Res<Time>, mut q: Query<(&Shimmer, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (s, mut tf) in q.iter_mut() {
        let k = 1.15 + 0.15 * (t * std::f32::consts::TAU / s.period.max(0.1)).sin(); // pulzuje 1.0 .. 1.3 nasobek polomeru
        let r = s.base_r * k;
        tf.scale = Vec3::new(r, r, 1.0);
    }
}
// === HLIDAC PEPA (GDD 3) ===
// Pepa kontroluje (BFS), ze z horni rady vede cesta do cile. Kdyz to nekdo zazdi, ozve se a ma 10 s na opravu.
// Kdyz to neopravi, hra mu sama proda nejdrazsi vez, ktera cestu blokuje (za normalni vykupni cenu).
pub const PEPA_FIX_SECS: f32 = 10.0;
const PEPA_QUOTES: [&str; 4] = ["HELE, TADY TO NEJDE!", "Tady by neprosla ani babicka s nakupem.", "Kdo to tady zastavel, to je fakt troll.", "Tudy fakt ne, sefe."];

// je lajna zazdena? (zadna volna horni bunka nema cestu do cile)
pub fn lane_blocked(grid: &crate::resources::Grid, path: &crate::resources::PathMap) -> bool {
    !(0..COLS).any(|c| !grid.blocked[ROWS - 1][c] && path.dist[ROWS - 1][c].is_some())
}

// veze na nejlevnejsi ceste z horni rady do cile, kde pruchod vezi stoji 1 (volna bunka 0): tyhle cestu blokuji
pub fn blocking_cells(blocked: &[[bool; COLS]; ROWS]) -> Vec<(usize, usize)> {
    use std::collections::VecDeque;
    let mut cost = [[i32::MAX; COLS]; ROWS];
    let mut parent: [[Option<(usize, usize)>; COLS]; ROWS] = [[None; COLS]; ROWS];
    let mut dq: VecDeque<(usize, usize)> = VecDeque::new();
    for c in 0..COLS {
        let w = if blocked[0][c] { 1 } else { 0 };
        cost[0][c] = w;
        if w == 0 { dq.push_front((0, c)); } else { dq.push_back((0, c)); }
    }
    while let Some((r, c)) = dq.pop_front() {
        for (dr, dc) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if nr < 0 || nr >= ROWS as isize || nc < 0 || nc >= COLS as isize { continue; }
            let (nr, nc) = (nr as usize, nc as usize);
            let w = if blocked[nr][nc] { 1 } else { 0 };
            let nd = cost[r][c] + w;
            if nd < cost[nr][nc] {
                cost[nr][nc] = nd;
                parent[nr][nc] = Some((r, c));
                if w == 0 { dq.push_front((nr, nc)); } else { dq.push_back((nr, nc)); }
            }
        }
    }
    let Some(best_c) = (0..COLS).min_by_key(|&c| cost[ROWS - 1][c]) else { return Vec::new(); };
    let mut out = Vec::new();
    let mut cur = Some((ROWS - 1, best_c));
    while let Some((r, c)) = cur {
        if blocked[r][c] { out.push((r, c)); }
        cur = parent[r][c];
    }
    out
}

pub fn pepa_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    round: Res<RoundState>,
    mut sides: ResMut<Sides>,
    mut selected: ResMut<SelectedCell>,
    mut timers: Local<[Option<f32>; 2]>, // od kdy je lajna zazdena (sekundy do prodeje)
    towers: Query<(Entity, &Tower), Without<Selling>>,
    mut msg: Query<(&mut GuardianMsg, &mut Visibility)>,
    mut msg_text: Query<&mut Text, With<GuardianMsgText>>,
) {
    // hlaska po case zmizi
    for (mut m, mut vis) in msg.iter_mut() {
        if *vis == Visibility::Visible {
            m.timer.tick(time.delta());
            if m.timer.finished() { *vis = Visibility::Hidden; }
        }
    }
    if paused.0 { return; }
    for side in Side::ALL {
        let st = sides.get(side);
        if !lane_blocked(&st.grid, &st.path) { timers[side.idx()] = None; continue; }
        let left = timers[side.idx()].get_or_insert_with(|| {
            if side == Side::Player {
                let q = PEPA_QUOTES[rand::thread_rng().gen_range(0..PEPA_QUOTES.len())];
                show_msg(&mut msg, &mut msg_text, &format!("Hlidac Pepa: {} Mas {:.0} s na opravu.", q, PEPA_FIX_SECS));
            }
            PEPA_FIX_SECS
        });
        *left -= time.delta_secs();
        if *left > 0.0 { continue; }
        // cas vyprsel: prodat nejdrazsi blokujici vez
        let cells = blocking_cells(&st.grid.blocked);
        let pick = towers.iter().filter(|(_, t)| t.side == side && cells.contains(&(t.row, t.col))).max_by_key(|(_, t)| t.invested);
        let Some((e, t)) = pick else { timers[side.idx()] = None; continue; };
        let price = crate::systems::tower_build::sell_price(t.invested, round.phase);
        let st = sides.get_mut(side);
        st.grid.blocked[t.row][t.col] = false;
        st.path.dist = compute_path(&st.grid.blocked);
        st.gold += price;
        commands.entity(e).despawn_recursive();
        if side == Side::Player && selected.0 == Some((t.row, t.col)) { selected.0 = None; }
        if side == Side::Player { show_msg(&mut msg, &mut msg_text, &format!("Hlidac Pepa prodal blokujici vez za {}G. Tudy fakt ne, sefe.", price)); }
        println!("Pepa prodal blokujici vez {:?} na [{},{}] za {}G", side, t.col, t.row, price);
        timers[side.idx()] = Some(0.0); // kdyby cesta byla zazdena vic vezemi, dalsi se proda hned
    }
}


// power-upy (Hype Chat, Shortcut.lnk, Security Update, Power Supply): kazdy da svym nejblizsim utocnym vezim v dosahu bonus.
// Stejny druh power-upu se na jedne vezi nescita (bere se nejsilnejsi), ruzne druhy se sectou, ale nejvys +30 % na stat.
pub const SUPPORT_CAP: f32 = 0.30;

// vstup: (entita, pozice, strana, druh, dosah, rank); vystup: entita -> [+damage, +dosah, +attack speed]
pub fn support_bonuses(towers: &[(Entity, Vec2, Side, u8, f32, u32)]) -> std::collections::HashMap<Entity, [f32; 3]> {
    use crate::tower_def::SupportStat;
    // (cil, stat, druh power-upu, procenta)
    let mut grants: Vec<(Entity, usize, u8, f32)> = Vec::new();
    let mut near: Vec<(Entity, f32)> = Vec::new();
    for &(s_ent, s_pos, s_side, s_kind, s_range, s_level) in towers {
        if !crate::special::is_support(s_kind) { continue; }
        let x = crate::tower_def::get_tower_def(s_kind, s_level).extra;
        let stat = match x.support { SupportStat::Dmg => 0, SupportStat::Range => 1, SupportStat::Rate => 2, SupportStat::None => continue };
        near.clear();
        for &(e, pos, side, kind, _, _) in towers {
            // jen jine utocne veze stejne strany (power-up neposiluje jiny power-up ani Special)
            if e == s_ent || side != s_side || !crate::special::shoots(kind) || crate::special::is_support(kind) { continue; }
            let d = pos.distance(s_pos);
            if d <= s_range { near.push((e, d)); }
        }
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for &(e, _) in near.iter().take(x.support_count as usize) { grants.push((e, stat, s_kind, x.support_pct)); }
    }
    let mut best: std::collections::HashMap<(Entity, usize, u8), f32> = std::collections::HashMap::new();
    for (e, stat, kind, pct) in grants {
        let v = best.entry((e, stat, kind)).or_insert(0.0);
        *v = v.max(pct);
    }
    let mut out: std::collections::HashMap<Entity, [f32; 3]> = std::collections::HashMap::new();
    for ((e, stat, _), pct) in best {
        let b = out.entry(e).or_insert([0.0; 3]);
        b[stat] = (b[stat] + pct).min(SUPPORT_CAP);
    }
    out
}

// Bossove (aury, omraceni), frakcni bonus, power-upy a globalni Special budovy meni staty vezi pres TowerMods.
pub fn tower_aura_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<WavePaused>,
    sides: Res<Sides>,
    mut stomps: Local<Vec<(Vec2, f32, f32, bool)>>, // (stred, radius, sekundy omraceni, jen 1 nahodna vez) pro tento snimek
    mut auras: Query<(&Transform, &mut TowerAura), Without<crate::components::Cursed>>,
    mut towers: Query<(Entity, &Transform, &Tower, Option<&mut TowerMods>)>,
) {
    // ranky Special budov (globalni bonusy) jsou v SideState::special_ranks, kupuji se za diamant (special_slots.rs)
    let mut list: Vec<(Entity, Vec2, Side, u8, f32, u32)> = Vec::new();
    for (e, tf, t, _) in towers.iter() {
        list.push((e, tf.translation.truncate(), t.side, t.kind, t.range, t.level));
    }
    if paused.0 { return; }
    let dt = time.delta_secs();
    stomps.clear();
    for (tf, mut a) in auras.iter_mut() {
        if a.stomp_every > 0.0 {
            a.timer.tick(time.delta());
            if a.timer.just_finished() { stomps.push((tf.translation.truncate(), a.radius, a.stomp_stun, a.stomp_single)); }
        }
    }
    // stomp na 1 nahodnou vez (License Audit, Mom): predem vybrat, kterou
    let mut single_hits: Vec<(Entity, f32)> = Vec::new();
    for &(c, r, s, single) in stomps.iter() {
        if !single { continue; }
        let candidates: Vec<Entity> = list.iter().filter(|t| t.1.distance(c) <= r).map(|t| t.0).collect();
        if !candidates.is_empty() { single_hits.push((candidates[rand::thread_rng().gen_range(0..candidates.len())], s)); }
    }
    // power-upy (procenta podle ranku podpurne veze)
    let bonuses = support_bonuses(&list);
    for (t_ent, t_tf, tower, mods) in towers.iter_mut() {
        let Some(mut mods) = mods else {
            if let Some(mut ec) = commands.get_entity(t_ent) { ec.try_insert(TowerMods::default()); } // vez dostane komponentu, pocita se od pristiho snimku
            continue;
        };
        let t_pos = t_tf.translation.truncate();
        let (mut dmg, mut range, mut rate, mut random) = (1.0_f32, 1.0_f32, 1.0_f32, 0.0_f32);
        for (a_tf, a) in auras.iter() {
            if a_tf.translation.truncate().distance(t_pos) <= a.radius {
                dmg *= a.dmg_mul;
                range *= a.range_mul;
                rate *= a.rate_mul;
                random = random.max(a.random_target);
            }
        }
        if crate::special::shoots(tower.kind) {
            let st = sides.get(tower.side);
            let global = |i: usize| crate::tower_def::special_bonus(st.special_ranks[i]);
            let support = bonuses.get(&t_ent).copied().unwrap_or([0.0; 3]);
            dmg *= (1.0 + crate::tower_def::deck_faction_bonus(&st.deck, tower.kind)) * (1.0 + global(1)) * (1.0 + support[0]);
            range *= (1.0 + global(2)) * (1.0 + support[1]);
            rate *= (1.0 + global(3)) * (1.0 + support[2]);
        }
        if mods.dmg_mul != dmg { mods.dmg_mul = dmg; }
        if mods.range_mul != range { mods.range_mul = range; }
        if mods.rate_mul != rate { mods.rate_mul = rate; }
        mods.random_target = random;
        mods.stun_left = (mods.stun_left - dt).max(0.0);
        for &(c, r, s, single) in stomps.iter() {
            if !single && c.distance(t_pos) <= r { mods.stun_left = mods.stun_left.max(s); }
        }
        for &(e, s) in single_hits.iter() { if e == t_ent { mods.stun_left = mods.stun_left.max(s); } }
    }
}

// CHEAT (jen pro testovani): stisknuti pricte +50 do income (gold za tik 7 s)
const CHEAT_INCOME: f32 = 50.0;
pub fn cheat_button_system(mut sides: ResMut<Sides>, q: Query<&Interaction, (Changed<Interaction>, With<CheatButton>)>) {
    if !crate::dev_cheat_enabled() { return; }
    for i in q.iter() {
        if *i == Interaction::Pressed { sides.get_mut(Side::Player).income.amount += CHEAT_INCOME; }
    }
}

// income: kazdych 7s pripise gold, text nahore
pub fn income_system(
    time: Res<Time>,
    paused: Res<WavePaused>,
    mut sides: ResMut<Sides>,
    mut q_text: Query<&mut Text, With<IncomeText>>,
) {
    // income dostavaji obe strany, kazda podle sveho
    for st in sides.0.iter_mut() {
        if paused.0 { continue; }
        if st.income.timer.tick(time.delta()).just_finished() {
            // base + sendy, bez capu; Accounting Daemon prida procenta (zlomky goldu se schovaji na dalsi tick)
            let bonus = crate::tower_def::special_bonus(st.special_ranks[0]);
            let base = gdd::tick_income(st.income.amount as i32);
            let total = base as f32 * (1.0 + bonus) + st.income_frac;
            let whole = total.floor();
            st.income_frac = total - whole;
            st.gold += whole as i32;
        }
    }
    let income = &sides.get(Side::Player).income;
    let s = format!("Income za {:.0}s: +{}", income.timer.remaining_secs().ceil(), gdd::tick_income(income.amount as i32)); // za kolik s prijde a kolik
    for mut t in q_text.iter_mut() { if t.0 != s { t.0 = s.clone(); } }
}

// TEST rezim: neomezene penize (gold i diamanty se porad doplnuji) a tlacitko VLNA,
// ktere na vlastni lajnu posle dalsi automatickou vlnu (kolo +1)
pub fn test_mode_system(
    mut commands: Commands,
    mut sides: ResMut<Sides>,
    mut wave: ResMut<WaveCount>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    assets: Res<CreepAssets>,
    asset_server: Res<AssetServer>,
    q_wave: Query<&Interaction, (Changed<Interaction>, With<crate::components::TestWaveButton>)>,
    mut demo_done: Local<bool>,
) {
    // vyvoj: SHADER_DEMO=1 postavi vsech 5 shaderovych vezi a pusti vlnu (kontrola vzhledu bez klikani)
    if !*demo_done && std::env::var("SHADER_DEMO").is_ok() {
        *demo_done = true;
        let kinds = [crate::special::DDOS_SWARM, crate::special::POP_UP, crate::special::COPYPASTA, crate::special::CRT_MONITOR, crate::special::HOURGLASS];
        for (i, kind) in kinds.into_iter().enumerate() {
            let (row, col) = (ROWS / 2, i + 1);
            sides.get_mut(Side::Player).grid.blocked[row][col] = true;
            crate::systems::tower_build::spawn_tower(&mut commands, &asset_server, Side::Player, kind, 1, row, col, 0);
        }
        let st = sides.get_mut(Side::Player);
        st.path.dist = crate::utils::compute_path(&st.grid.blocked);
        wave.0 += 3;
        spawn_round_wave(&mut commands, &mut meshes, &mut materials, &assets, &asset_server, wave.0, &[Side::Player]);
    }
    let st = sides.get_mut(Side::Player);
    if st.gold != TEST_GOLD { st.gold = TEST_GOLD; }
    if st.diamonds != TEST_DIAMONDS { st.diamonds = TEST_DIAMONDS; }
    if q_wave.iter().any(|i| *i == Interaction::Pressed) {
        wave.0 += 1;
        spawn_round_wave(&mut commands, &mut meshes, &mut materials, &assets, &asset_server, wave.0, &[Side::Player]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_test_app(wave: u32, elapsed: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .insert_resource(RoundState {
                phase: RoundPhase::Running,
                timer: Timer::from_seconds(1.0, TimerMode::Once),
                elapsed,
            })
            .insert_resource(WaveCount(wave))
            .insert_resource(WavePaused(false))
            .insert_resource(Sides::default())
            .insert_resource(MatchStats::default())
            .insert_resource(MatchOver::default())
            .insert_resource(GameMode::VsBot)
            .insert_resource(CreepAssets {
                unit_circle: Handle::default(),
                slow_mat: Handle::default(),
                shadow_mesh: Handle::default(),
            })
            .add_systems(Update, (round_system, despawn_dead_and_count).chain());
        app
    }

    fn outcome_test_app(wave: u32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .insert_resource(WaveCount(wave))
            .insert_resource(Sides::default())
            .insert_resource(MatchStats::default())
            .insert_resource(MatchOver::default())
            .insert_resource(GameMode::VsBot)
            .insert_resource(CreepAssets {
                unit_circle: Handle::default(),
                slow_mat: Handle::default(),
                shadow_mesh: Handle::default(),
            })
            .add_systems(Update, despawn_dead_and_count);
        app
    }

    fn test_creep() -> Creep {
        Creep {
            is_boss: false,
            is_mega: false,
            base_radius: 10.0,
            speed_mul: 1.0,
            leak_cost: 1,
            kill_gold: 1,
        }
    }

    #[test]
    fn round_waits_for_both_lanes_but_not_sent_units_and_rewards_once() {
        let mut app = round_test_app(1, 2.0);
        let player_creep = app
            .world_mut()
            .spawn((test_creep(), Side::Player))
            .id();
        let bot_creep = app.world_mut().spawn((test_creep(), Side::Bot)).id();
        app.world_mut()
            .spawn((test_creep(), Side::Player, SentUnit));

        app.update();
        assert_eq!(
            app.world().resource::<RoundState>().phase,
            RoundPhase::Running
        );
        app.world_mut().despawn(player_creep);
        app.update();
        assert_eq!(
            app.world().resource::<RoundState>().phase,
            RoundPhase::Running
        );
        app.world_mut().despawn(bot_creep);
        app.update();

        assert_eq!(
            app.world().resource::<RoundState>().phase,
            RoundPhase::Pause
        );
        let reward = wave_def(1).reward;
        assert_eq!(
            app.world().resource::<Sides>().get(Side::Player).gold,
            crate::constants::START_GOLD + reward
        );
        assert_eq!(
            app.world().resource::<Sides>().get(Side::Bot).gold,
            crate::constants::START_GOLD + reward
        );
        app.update();
        assert_eq!(
            app.world().resource::<Sides>().get(Side::Player).gold,
            crate::constants::START_GOLD + reward
        );
    }

    #[test]
    fn solo_round_rewards_only_the_player_and_the_last_wave_wins() {
        let mut app = round_test_app(gdd::LAST_WAVE, 2.0);
        app.insert_resource(GameMode::Solo);
        app.update();

        assert_eq!(app.world().resource::<MatchOver>().0, Some(Side::Player));
        assert!(!app.world().resource::<MatchStats>().sudden_death);
        let sides = app.world().resource::<Sides>();
        assert_eq!(sides.get(Side::Player).gold, crate::constants::START_GOLD + wave_def(gdd::LAST_WAVE).reward);
        assert_eq!(sides.get(Side::Bot).gold, crate::constants::START_GOLD);
    }

    #[test]
    fn solo_leak_of_the_last_life_loses_and_nobody_gains_anything() {
        let mut app = outcome_test_app(10);
        app.insert_resource(GameMode::Solo);
        app.world_mut().resource_mut::<Sides>().get_mut(Side::Player).lives = 1;
        app.world_mut().resource_mut::<Sides>().get_mut(Side::Bot).lives = 5;
        app.world_mut().spawn((
            Transform::from_xyz(0.0, LANE_Y - LANE_H / 2.0 - 20.0, 0.0),
            Health(100.0),
            MaxHealth(100.0),
            test_creep(),
            Side::Player,
        ));

        app.update();

        assert_eq!(app.world().resource::<MatchOver>().0, Some(Side::Bot));
        let sides = app.world().resource::<Sides>();
        assert_eq!(sides.get(Side::Player).lives, 0);
        assert_eq!(sides.get(Side::Bot).lives, 5);
    }

    #[test]
    fn a_send_without_an_opponent_costs_gold_adds_income_and_spawns_nothing() {
        let mut app = outcome_test_app(1);
        app.add_systems(Update, |mut commands: Commands, assets: Res<CreepAssets>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>, asset_server: Res<AssetServer>, mut sides: ResMut<Sides>, mut stats: ResMut<MatchStats>| {
            send_unit(&mut commands, &assets, &mut meshes, &mut materials, &asset_server, &mut sides, &mut stats, Side::Player, None, 1, 1);
        });

        app.update();

        let def = send_def(1);
        let player = app.world().resource::<Sides>().get(Side::Player);
        assert_eq!(player.gold, crate::constants::START_GOLD - def.cost);
        assert_eq!(player.income.amount, gdd::BASE_INCOME as f32 + def.income as f32);
        assert_eq!(app.world_mut().query::<&Creep>().iter(app.world()).count(), 0);
    }

    #[test]
    fn round_clocks_do_not_advance_during_game_pause() {
        let mut app = round_test_app(1, 0.0);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs(2),
        ));
        app.world_mut().resource_mut::<WavePaused>().0 = true;
        {
            let mut round = app.world_mut().resource_mut::<RoundState>();
            round.phase = RoundPhase::Pause;
            round.timer = Timer::from_seconds(5.0, TimerMode::Once);
        }

        app.update();
        app.world_mut().resource_mut::<RoundState>().timer =
            Timer::from_seconds(5.0, TimerMode::Once);
        app.update();

        let round = app.world().resource::<RoundState>();
        assert_eq!(round.phase, RoundPhase::Pause);
        assert_eq!(round.timer.remaining_secs(), 5.0);

        {
            let mut round = app.world_mut().resource_mut::<RoundState>();
            round.phase = RoundPhase::Running;
            round.elapsed = 3.0;
        }

        app.update();

        let round = app.world().resource::<RoundState>();
        assert_eq!(round.phase, RoundPhase::Running);
        assert_eq!(round.elapsed, 3.0);
    }

    #[test]
    fn timed_out_survivor_holds_next_wave_and_leaks_using_current_wave_rules() {
        let mut app = round_test_app(25, ROUND_MAX_SECS);
        let survivor = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, LANE_Y + LANE_H / 2.0 + SPAWN_ABOVE, 0.0),
                Health(100.0),
                MaxHealth(100.0),
                test_creep(),
                Side::Player,
            ))
            .id();

        app.update();

        assert_eq!(
            app.world().resource::<RoundState>().phase,
            RoundPhase::Pause
        );
        assert!(app.world().get_entity(survivor).is_ok());

        app.world_mut().resource_mut::<WaveCount>().0 = 26;
        let mut round = app.world_mut().resource_mut::<RoundState>();
        round.phase = RoundPhase::Running;
        round.elapsed = 2.0;
        drop(round);
        app.world_mut().get_mut::<Transform>(survivor).unwrap().translation.y =
            LANE_Y - LANE_H / 2.0 - 20.0;

        app.update();

        assert_eq!(
            app.world().resource::<RoundState>().phase,
            RoundPhase::Running
        );
        let (lost, gained) = gdd::leak_lives(1, 26);
        let sides = app.world().resource::<Sides>();
        assert_eq!(
            sides.get(Side::Player).lives,
            crate::constants::START_LIVES - lost
        );
        assert_eq!(
            sides.get(Side::Bot).lives,
            (crate::constants::START_LIVES + gained).min(crate::constants::TOTAL_LIVES)
        );
        let first = app.world().resource::<MatchStats>().first_leak.unwrap();
        assert_eq!(first.wave, 26);
        assert_eq!(first.side, Side::Player);

        // creep, ktery prosel, jde znovu odshora se zbylym HP, takze kolo dal bezi
        app.update();
        let tf = app.world().get::<Transform>(survivor).unwrap();
        assert!(tf.translation.y > LANE_Y + LANE_H / 2.0);
        assert_eq!(app.world().get::<Health>(survivor).unwrap().0, 100.0);
        assert!(app.world().get::<crate::components::Leaked>(survivor).is_some());
        assert_eq!(app.world().resource::<RoundState>().phase, RoundPhase::Running);

        // az kdyz ho nekdo zabije, kolo skonci
        app.world_mut().get_mut::<Health>(survivor).unwrap().0 = 0.0;
        app.update();
        app.update();
        assert_eq!(app.world().resource::<RoundState>().phase, RoundPhase::Pause);
    }

    #[test]
    fn killing_a_wave_boss_rewards_its_lane_once_not_a_sent_miniboss() {
        let mut app = outcome_test_app(5);
        let mut boss = test_creep();
        boss.is_boss = true;
        boss.kill_gold = gdd::BOSS_KILL_GOLD;
        app.world_mut().spawn((
            Transform::default(),
            Health(0.0),
            MaxHealth(100.0),
            boss,
            Side::Player,
            Boss {
                kind: BossKind::Ucitel,
                a: Timer::from_seconds(1.0, TimerMode::Repeating),
                b: Timer::from_seconds(1.0, TimerMode::Repeating),
                phase: 1,
                guard_left: 0.0,
            },
        ));
        app.world_mut().spawn((
            Transform::default(),
            Health(0.0),
            MaxHealth(100.0),
            test_creep(),
            Side::Player,
            SentUnit,
        ));

        app.update();
        let sides = app.world().resource::<Sides>();
        assert_eq!(
            sides.get(Side::Player).gold,
            crate::constants::START_GOLD + gdd::BOSS_KILL_GOLD
        );
        assert_eq!(sides.get(Side::Player).diamonds, 1);
        assert_eq!(sides.get(Side::Bot).diamonds, 0);

        app.update();
        assert_eq!(app.world().resource::<Sides>().get(Side::Player).diamonds, 1);
    }

    #[test]
    fn leaking_a_wave_boss_rewards_the_opponent() {
        let mut app = outcome_test_app(5);
        let mut boss = test_creep();
        boss.is_boss = true;
        app.world_mut().spawn((
            Transform::from_xyz(0.0, LANE_Y - LANE_H / 2.0 - 20.0, 0.0),
            Health(100.0),
            MaxHealth(100.0),
            boss,
            Side::Player,
            Boss {
                kind: BossKind::Ucitel,
                a: Timer::from_seconds(1.0, TimerMode::Repeating),
                b: Timer::from_seconds(1.0, TimerMode::Repeating),
                phase: 1,
                guard_left: 0.0,
            },
        ));

        app.update();

        let sides = app.world().resource::<Sides>();
        assert_eq!(sides.get(Side::Player).diamonds, 0);
        assert_eq!(sides.get(Side::Bot).diamonds, 1);

        // boss jde znovu; kdyz projde podruhe, souper uz diamant nedostane
        let mut q = app.world_mut().query_filtered::<(Entity, &Transform), With<Boss>>();
        let (e, tf) = q.single(app.world());
        assert!(tf.translation.y > LANE_Y + LANE_H / 2.0);
        app.world_mut().get_mut::<Transform>(e).unwrap().translation.y = LANE_Y - LANE_H / 2.0 - 20.0;
        app.update();
        assert_eq!(app.world().resource::<Sides>().get(Side::Bot).diamonds, 1);

        // a kdyz ho hrac na dalsim pruchodu zabije, diamant taky nedostane (gold za zabiti ano)
        app.world_mut().get_mut::<Health>(e).unwrap().0 = 0.0;
        app.update();
        let sides = app.world().resource::<Sides>();
        assert_eq!((sides.get(Side::Player).diamonds, sides.get(Side::Bot).diamonds), (0, 1));
        assert!(app.world().get_entity(e).is_err());
    }

    #[test]
    fn first_leak_records_its_wave_and_lane() {
        let mut app = outcome_test_app(26);
        app.world_mut().spawn((
            Transform::from_xyz(0.0, LANE_Y - LANE_H / 2.0 - 20.0, 0.0),
            Health(100.0),
            MaxHealth(100.0),
            test_creep(),
            Side::Player,
        ));

        app.update();

        let first = app.world().resource::<MatchStats>().first_leak.unwrap();
        assert_eq!(first.wave, 26);
        assert_eq!(first.side, Side::Player);
    }

    #[test]
    fn tied_last_wave_enters_sudden_death_and_a_leak_ends_it() {
        let mut app = round_test_app(gdd::LAST_WAVE, 2.0);
        app.update();
        assert!(app.world().resource::<MatchStats>().sudden_death);
        assert_eq!(app.world().resource::<MatchOver>().0, None);

        app.world_mut().spawn((
            Transform::from_xyz(0.0, LANE_Y - LANE_H / 2.0 - 20.0, 0.0),
            Health(100.0),
            MaxHealth(100.0),
            test_creep(),
            Side::Player,
        ));
        app.update();

        assert_eq!(app.world().resource::<MatchOver>().0, Some(Side::Bot));
    }

    #[test]
    fn simultaneous_leaks_only_process_one_event_and_later_leaks_cannot_change_winner() {
        let mut app = outcome_test_app(10);
        app.world_mut().resource_mut::<Sides>().get_mut(Side::Player).lives = 1;
        app.world_mut().resource_mut::<Sides>().get_mut(Side::Bot).lives = 1;
        for side in Side::ALL {
            app.world_mut().spawn((
                Transform::from_xyz(0.0, LANE_Y - LANE_H / 2.0 - 20.0, 0.0),
                Health(100.0),
                MaxHealth(100.0),
                test_creep(),
                side,
            ));
        }

        app.update();

        let winner = app.world().resource::<MatchOver>().0.unwrap();
        assert_eq!(app.world().resource::<MatchStats>().leaks.iter().sum::<u32>(), 1);
        assert_eq!(app.world().resource::<Sides>().get(winner.other()).lives, 0);

        app.world_mut().spawn((
            Transform::from_xyz(0.0, LANE_Y - LANE_H / 2.0 - 20.0, 0.0),
            Health(100.0),
            MaxHealth(100.0),
            test_creep(),
            winner,
        ));
        app.update();

        assert_eq!(app.world().resource::<MatchOver>().0, Some(winner));
        assert_eq!(app.world().resource::<MatchStats>().leaks.iter().sum::<u32>(), 1);
    }

    #[test]
    fn a_delayed_boss_death_after_match_over_gives_no_reward() {
        let mut app = outcome_test_app(5);
        app.world_mut().resource_mut::<MatchOver>().0 = Some(Side::Bot);
        let mut boss = test_creep();
        boss.is_boss = true;
        app.world_mut().spawn((
            Transform::default(),
            Health(0.0),
            MaxHealth(100.0),
            boss,
            Side::Player,
            Boss {
                kind: BossKind::Ucitel,
                a: Timer::from_seconds(1.0, TimerMode::Repeating),
                b: Timer::from_seconds(1.0, TimerMode::Repeating),
                phase: 1,
                guard_left: 0.0,
            },
        ));

        app.update();

        let sides = app.world().resource::<Sides>();
        assert_eq!(sides.get(Side::Player).gold, crate::constants::START_GOLD);
        assert_eq!(sides.get(Side::Player).diamonds, 0);
        assert_eq!(app.world().resource::<MatchOver>().0, Some(Side::Bot));
    }

    #[test]
    fn release_just_outside_the_item_still_sends_when_finger_did_not_drag() {
        let mut pressed = None;
        let mut moved = 0.0;
        assert_eq!(
            send_item_tap(Interaction::Pressed, 4, &mut pressed, &mut moved),
            None
        );
        // prst se pri pusteni posunul tesne mimo policko, ale nebyl to tah = porad klepnuti
        assert_eq!(
            send_item_tap(Interaction::None, 4, &mut pressed, &mut moved),
            Some(4)
        );
        assert_eq!(pressed, None);
    }

    #[test]
    fn send_item_tap_activates_once_only_when_released_over_item() {
        let mut pressed = None;
        let mut moved = 0.0;
        assert_eq!(
            send_item_tap(Interaction::Pressed, 4, &mut pressed, &mut moved),
            None
        );
        assert_eq!(
            send_item_tap(Interaction::Hovered, 4, &mut pressed, &mut moved),
            Some(4)
        );
        assert_eq!(
            send_item_tap(Interaction::Hovered, 4, &mut pressed, &mut moved),
            None
        );
    }

    #[test]
    fn dragging_send_item_beyond_tap_threshold_does_not_activate() {
        let mut pressed = None;
        let mut moved = 0.0;
        send_item_tap(Interaction::Pressed, 4, &mut pressed, &mut moved);
        moved = TAP_MOVE_MAX + 1.0;
        assert_eq!(
            send_item_tap(Interaction::Hovered, 4, &mut pressed, &mut moved),
            None
        );
    }

    #[test]
    fn income_pauses_during_game_pause() {
        let mut sides = Sides::default();
        let player = sides.get_mut(Side::Player);
        player.gold = 123;
        player.income.timer = Timer::from_seconds(1.0, TimerMode::Repeating);

        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(WavePaused(true))
            .insert_resource(sides)
            .add_systems(Update, income_system);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));

        app.update();

        let player = app.world().resource::<Sides>().get(Side::Player);
        assert_eq!(player.gold, 123);
        assert_eq!(player.income.timer.remaining_secs(), 1.0);
    }

    #[test]
    fn stun_duration_does_not_decrease_during_game_pause() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(WavePaused(true))
            .insert_resource(crate::resources::DamageNumberPool::default())
            .add_systems(Update, crate::systems::debuff::update_debuffs);
        let entity = app
            .world_mut()
            .spawn(crate::components::StunDebuff {
                timer: Timer::from_seconds(5.0, TimerMode::Once),
            })
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));

        app.update();

        let stun = app.world().get::<crate::components::StunDebuff>(entity).unwrap();
        assert_eq!(stun.timer.remaining_secs(), 5.0);
    }

    #[test]
    fn pepa_finds_the_towers_that_wall_off_the_lane() {
        let mut blocked = [[false; COLS]; ROWS];
        assert!(blocking_cells(&blocked).is_empty() || blocking_cells(&blocked).iter().all(|&(r, c)| blocked[r][c]));
        for c in 0..COLS { blocked[5][c] = true; } // cela rada zazdena
        let cells = blocking_cells(&blocked);
        assert_eq!(cells.len(), 1);
        assert_eq!(cells[0].0, 5);
    }

    #[test]
    fn after_wave_30_more_lives_win_then_leaks_then_boss_time() {
        let mut sides = Sides::default();
        let mut stats = MatchStats::default();
        sides.get_mut(Side::Player).lives = 16;
        sides.get_mut(Side::Bot).lives = 14;
        assert_eq!(decide_after_last_wave(&sides, &stats), Some(Side::Player));
        sides.get_mut(Side::Player).lives = 15;
        sides.get_mut(Side::Bot).lives = 15;
        stats.leaks = [3, 5]; // hraci proslo 3, botovi 5 -> hrac zpusobil vic leaku
        assert_eq!(decide_after_last_wave(&sides, &stats), Some(Side::Player));
        stats.leaks = [4, 4];
        stats.last_boss_kill = [Some(100.0), Some(90.0)];
        assert_eq!(decide_after_last_wave(&sides, &stats), Some(Side::Bot));
        stats.last_boss_kill = [None, None];
        assert_eq!(decide_after_last_wave(&sides, &stats), None); // uplna shoda -> sudden death
    }

    #[test]
    fn power_supply_buffs_only_the_nearest_attack_tower_in_range() {
        use crate::special::*;
        let e = |i| Entity::from_raw(i);
        let c = crate::constants::CELL;
        let towers = [
            (e(1), Vec2::ZERO, Side::Player, POWER_SUPPLY, 2.0 * c, 1),
            (e(2), Vec2::new(c, 0.0), Side::Player, CAPS_LOCK, 2.0 * c, 1),
            (e(3), Vec2::new(1.5 * c, 0.0), Side::Player, BANHAMMER, 2.0 * c, 1),
            (e(4), Vec2::new(0.5 * c, 0.0), Side::Player, HYPE_CHAT, 2.0 * c, 1), // power-up se neposiluje
            (e(5), Vec2::new(0.2 * c, 0.0), Side::Bot, CAPS_LOCK, 2.0 * c, 1),    // cizi strana
        ];
        let b = support_bonuses(&towers);
        assert!((b[&e(2)][0] - 0.16).abs() < 0.001);
        assert!(b.get(&e(3)).map_or(0.0, |v| v[0]) == 0.0);
        assert!(!b.contains_key(&e(5)));
        // Hype Chat zrychli nejblizsi utocnou vez (Caps Lock), ne Power Supply
        assert!((b[&e(2)][2] - 0.18).abs() < 0.001);
    }

    #[test]
    fn same_power_up_does_not_stack_and_different_ones_cap_at_thirty_percent() {
        use crate::special::*;
        let e = |i| Entity::from_raw(i);
        let c = crate::constants::CELL;
        let towers = [
            (e(1), Vec2::ZERO, Side::Player, CAPS_LOCK, 2.0 * c, 1),
            (e(2), Vec2::new(c, 0.0), Side::Player, POWER_SUPPLY, 2.0 * c, 7),
            (e(3), Vec2::new(-c, 0.0), Side::Player, POWER_SUPPLY, 2.0 * c, 1),
            (e(4), Vec2::new(0.0, c), Side::Player, SECURITY_UPDATE, 2.0 * c, 7),
        ];
        let b = support_bonuses(&towers);
        // Power Supply R7 (20 %) a R1 (16 %) se nesectou; + Security Update R7 (10 %) = 30 % strop
        assert!((b[&e(1)][0] - 0.30).abs() < 0.001);
    }

    #[test]
    fn accounting_daemon_adds_percent_and_keeps_fractions() {
        let mut sides = Sides::default();
        let player = sides.get_mut(Side::Player);
        player.gold = 0;
        player.income.amount = 10.0;
        player.special_ranks[0] = 1; // +4 %
        player.income.timer = Timer::from_seconds(1.0, TimerMode::Repeating);
        let mut app = App::new();
        app.insert_resource(Time::<()>::default()).insert_resource(WavePaused(false)).insert_resource(sides).add_systems(Update, income_system);
        for _ in 0..3 {
            app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs(1));
            app.update();
        }
        let player = app.world().resource::<Sides>().get(Side::Player);
        assert_eq!(player.gold, 31); // 3 x 10,4 = 31,2
        assert!((player.income_frac - 0.2).abs() < 0.01);
    }
}
