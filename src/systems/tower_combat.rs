
use bevy::prelude::*;
use std::collections::HashMap;
use rand::Rng;
use crate::components::{Tower, Creep, Bullet};
use crate::constants::{CELL, COLS, LANE_H, LANE_Y, ROWS};
use crate::utils::{grid_to_world, world_to_grid};

// =====================================================================
// TABULKA UTOKU - jak vypada a leti strela kazde veze (kind viz tower_def.rs)
// =====================================================================

struct AttackDef {
    speed: f32,           // rychlost strely (jednotek/s); zivot strely se pocita z dosahu veze
    size: Vec2,           // velikost strely na levelu 1
    size_per_level: f32,  // o kolik (podil) strela naroste za kazdy dalsi level
    color: Color,         // barva strely
    hit_radius: f32,      // jak blizko creepa musi strela byt, aby zasahla
}

// damage typ veze proti cili (GDD 5): silny zasah 125 %, slaby 75 %
fn resist_mul(q: &Query<(Option<&crate::components::Resist>, Option<&crate::components::DmgTarget>)>, e: Entity, kind: u8) -> f32 {
    q.get(e).ok().and_then(|(_, t)| t.copied()).map_or(1.0, |t| crate::wave_def::damage_mul(kind, &t.0))
}
fn slow_resist(q: &Query<(Option<&crate::components::Resist>, Option<&crate::components::DmgTarget>)>, e: Entity) -> f32 {
    q.get(e).ok().and_then(|(r, _)| r.copied()).map_or(0.0, |r| r.slow)
}

fn attack_def(kind: u8) -> AttackDef {
    use crate::special::*;
    let color = crate::tower_def::tower_color(kind);
    match kind {
        // shaderove strely (assets/shaders/*_bullet.wgsl)
        POP_UP => AttackDef { speed: 520.0, size: Vec2::new(52.0, 28.0), size_per_level: 0.04, color, hit_radius: 30.0 },
        DDOS_SWARM => AttackDef { speed: 1100.0, size: Vec2::new(54.0, 30.0), size_per_level: 0.06, color, hit_radius: 26.0 },
        HOURGLASS => AttackDef { speed: 700.0, size: Vec2::new(48.0, 26.0), size_per_level: 0.05, color, hit_radius: 26.0 },
        CRT_MONITOR => AttackDef { speed: 600.0, size: Vec2::new(62.0, 26.0), size_per_level: 0.05, color, hit_radius: 26.0 },
        COPYPASTA => AttackDef { speed: 420.0, size: Vec2::new(50.0, 34.0), size_per_level: 0.05, color, hit_radius: 26.0 },
        _ => AttackDef { speed: 520.0, size: Vec2::new(9.0, 9.0), size_per_level: 0.08, color, hit_radius: 26.0 },
    }
}

// boss nebo mini-boss (L + ratio bere 3 zivoty jako boss)
fn is_big_target(c: &Creep) -> bool { c.is_boss || c.leak_cost >= 3 }

// kandidat na cil v dosahu veze
#[derive(Clone, Copy)]
pub struct Cand { e: Entity, pos: Vec2, dist: f32, left: f32, hp: f32, max_hp: f32, slowed: bool, dotted: bool, big: bool }

// vyber cile podle rezimu veze; veze s bonusem za stejny cil drzi posledni cil, dokud je v dosahu a nazivu
fn pick_target(cands: &[Cand], tower: &Tower) -> Option<Cand> {
    use crate::tower_def::TargetMode::*;
    if tower.extra.focus_after > 0 {
        if let Some(c) = cands.iter().find(|c| Some(c.e) == tower.focus) { return Some(*c); }
    }
    let nearest = |it: &mut dyn Iterator<Item = &Cand>| it.min_by(|a, b| a.dist.total_cmp(&b.dist)).copied();
    match tower.extra.target {
        Nearest => nearest(&mut cands.iter()),
        Strongest => cands.iter().max_by(|a, b| a.hp.total_cmp(&b.hp)).copied(),
        Weakest => cands.iter().min_by(|a, b| a.hp.total_cmp(&b.hp)).copied(),
        Unslowed | Undotted => cands.iter().min_by(|a, b| first_unmarked(tower.extra.target, a, b)).copied(),
    }
}

// poradi cilu slow / DoT veze: nejdriv ti bez efektu, mezi nimi ten nejdal na ceste (prvni)
fn first_unmarked(mode: crate::tower_def::TargetMode, a: &Cand, b: &Cand) -> std::cmp::Ordering {
    let marked = |c: &Cand| if mode == crate::tower_def::TargetMode::Unslowed { c.slowed } else { c.dotted };
    marked(a).cmp(&marked(b)).then(a.left.total_cmp(&b.left))
}

// kolik cesty (px) creepovi zbyva k cili; mensi = je vic vepredu
fn path_left(side: crate::components::Side, pos: Vec2, grid: &crate::resources::Grid, path: &[[Option<i32>; COLS]; ROWS]) -> f32 {
    let Some((row, col)) = world_to_grid(side, pos.x, pos.y) else {
        let top = LANE_Y + LANE_H / 2.0;
        return if pos.y > top { (ROWS * COLS) as f32 * CELL + pos.y - top } else { pos.y - (LANE_Y - LANE_H / 2.0) };
    };
    let d = path[row][col].unwrap_or((ROWS * COLS) as i32);
    let next = [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|&(dr, dc)| {
        let (r, c) = (row as isize + dr, col as isize + dc);
        if r < 0 || r >= ROWS as isize || c < 0 || c >= COLS as isize { return None; }
        let (r, c) = (r as usize, c as usize);
        (!grid.blocked[r][c] && path[r][c].is_some_and(|n| n < d)).then(|| grid_to_world(side, r, c))
    }).next();
    match next {
        Some(n) => (d - 1) as f32 * CELL + pos.distance(n),
        None => d as f32 * CELL + pos.y - grid_to_world(side, row, col).y,
    }
}

// damage vystrelu na cil: zakladni rana x mody (frakce, power-upy, Special) x bonusy schopnosti
fn shot_damage(tower: &Tower, base: f32, target: &Cand, range: f32) -> f32 {
    let x = &tower.extra;
    let mut dmg = base;
    if x.focus_after > 0 {
        let on = if x.focus_cycle { tower.focus_hits % x.focus_after == 0 } else { tower.focus_hits >= x.focus_after };
        if on { dmg *= 1.0 + x.focus_bonus; }
    }
    if x.boss_bonus > 0.0 && target.big { dmg *= 1.0 + x.boss_bonus; }
    if x.high_hp_bonus > 0.0 && target.hp > target.max_hp * 0.5 { dmg *= 1.0 + x.high_hp_bonus; }
    if x.far_bonus > 0.0 && target.dist > range * 0.5 { dmg *= 1.0 + x.far_bonus; }
    dmg
}

// vezme strelu z poolu a vystreli ji smerem `dir`; false = pool je prazdny
#[allow(clippy::too_many_arguments)]
fn fire(
    commands: &mut Commands,
    bullet_pool: &mut crate::resources::BulletPool,
    fx: &mut crate::fx::FxAssets,
    glow_mats: &mut Assets<crate::fx::GlowMaterial>,
    shader_mats: &crate::fx::ShaderMats,
    tower: &Tower,
    from: Vec3,
    dir: Vec2,
    range: f32,
    damage: f32,
    dot_dps: f32,
    lock: Option<Entity>,
) -> bool {
    let Some(b_ent) = bullet_pool.free.pop() else { return false; };
    let atk = attack_def(tower.kind);
    let size = atk.size * (1.0 + atk.size_per_level * (tower.level as f32 - 1.0));
    let shader_bullet = crate::fx::shader_bullet(tower.kind);
    let angle = if shader_bullet { dir.y.atan2(dir.x) } else { 0.0 };
    let mut tf = Transform::from_xyz(from.x, from.y, 6.0).with_rotation(Quat::from_rotation_z(angle));
    crate::fx::clear_bullet_visual(commands, b_ent); // po puljcene entite nesmi zustat stary material
    if shader_bullet {
        tf.scale = Vec3::new(size.x, size.y, 1.0); // shader kresli hrot i chvost do celeho ctverce
        use crate::special::*;
        match tower.kind {
            DDOS_SWARM => { commands.entity(b_ent).insert(MeshMaterial2d(shader_mats.glitch_bullet.clone())); }
            HOURGLASS => { commands.entity(b_ent).insert(MeshMaterial2d(shader_mats.frost_bullet.clone())); }
            POP_UP => { commands.entity(b_ent).insert(MeshMaterial2d(shader_mats.cooked_bullet.clone())); }
            COPYPASTA => { commands.entity(b_ent).insert(MeshMaterial2d(shader_mats.ctrlz_bullet.clone())); }
            _ => { commands.entity(b_ent).insert(MeshMaterial2d(shader_mats.aimbot_bullet.clone())); }
        }
        commands.entity(b_ent).insert(Mesh2d(shader_mats.quad.clone()));
    } else {
        let s = (size.x.max(size.y) * 5.0).max(30.0); // zare je vetsi nez samotna strela
        tf.scale = Vec3::new(s, s, 1.0);
        let mat = fx.glow_for(tower.kind, atk.color, glow_mats);
        commands.entity(b_ent).insert((Mesh2d(fx.quad.clone()), MeshMaterial2d(mat)));
    }
    commands.entity(b_ent).insert((
        Visibility::Visible,
        tf,
        Bullet {
            damage,
            vel: dir * atk.speed,
            life: Timer::from_seconds(range / atk.speed + 0.2, TimerMode::Once),
            aoe: tower.splash,
            kind: tower.kind,
            level: tower.level,
            slow: tower.slow_per_hit,
            lock,
            chain_left: tower.chain_targets,
            dot_dps,
            dot_dur: tower.dot_duration,
            hit_radius: atk.hit_radius,
            chain_radius: tower.chain_radius,
            chain_falloff: tower.chain_falloff,
            extra: tower.extra,
            active: true,
        },
    ));
    true
}

#[allow(clippy::too_many_arguments)]
pub fn tower_shoot(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<crate::resources::WavePaused>,
    mut bullet_pool: ResMut<crate::resources::BulletPool>,
    mut towers: Query<(&Transform, &mut Tower, Option<&crate::components::TowerSlow>, Option<&crate::components::TowerMods>), (With<Tower>, Without<Creep>)>,
    creeps: Query<(Entity, &Transform, &Creep, &crate::components::Health, &crate::components::MaxHealth, Has<crate::components::SlowDebuff>, Has<crate::components::BurnDebuff>), Without<Tower>>,
    mut fx: ResMut<crate::fx::FxAssets>,
    mut glow_mats: ResMut<Assets<crate::fx::GlowMaterial>>,
    shader_mats: Res<crate::fx::ShaderMats>,
    sides: Res<crate::resources::Sides>,
    mut cands: Local<Vec<Cand>>,
) {
    if paused.0 { return; }
    let mut rng = rand::thread_rng();
    for (t_tf, mut tower, t_slow, mods) in towers.iter_mut() {
        tower.cooldown -= time.delta_secs();
        if tower.cooldown > 0.0 { continue; }
        if mods.map_or(false, |m| m.stun_left > 0.0) { continue; } // omracena vez (schopnost bosse) nestrili
        if !crate::special::shoots(tower.kind) { continue; } // Special budovy jen davaji globalni bonus
        let t_pos = t_tf.translation.truncate();
        let range = tower.range * mods.map_or(1.0, |m| m.range_mul); // power-upy, Special a aury bossu meni dosah
        cands.clear();
        for (e, c_tf, creep, hp, max_hp, slowed, dotted) in creeps.iter() {
            let pos = c_tf.translation.truncate();
            let dist = t_pos.distance(pos);
            if dist < range && hp.0 > 0.0 {
                let st = sides.get(tower.side);
                let left = path_left(tower.side, pos, &st.grid, &st.path.dist);
                cands.push(Cand { e, pos, dist, left, hp: hp.0, max_hp: max_hp.0, slowed, dotted, big: is_big_target(creep) });
            }
        }
        // sance na nahodny cil (aura bosse)
        let random = mods.map_or(0.0, |m| m.random_target);
        let target = if !cands.is_empty() && random > 0.0 && rng.gen::<f32>() < random { Some(cands[rng.gen_range(0..cands.len())]) } else { pick_target(&cands, &tower) };
        let Some(target) = target else { continue; };
        let dir = (target.pos - t_pos).normalize_or_zero();
        if dir == Vec2::ZERO { continue; }
        // zasahy do stejneho cile (This PC, Trojan); zmena cile pocitadlo resetuje
        if tower.focus == Some(target.e) { tower.focus_hits += 1; } else { tower.focus = Some(target.e); tower.focus_hits = 1; }
        let dmg_mul = mods.map_or(1.0, |m| m.dmg_mul);
        let base = (tower.damage_min + tower.damage_max) * 0.5 * dmg_mul;
        let damage = shot_damage(&tower, base, &target, range);
        let dot_dps = tower.dot_dps * dmg_mul; // frakcni bonus a Toner Booster plati i na DoT
        let control = matches!(tower.extra.target, crate::tower_def::TargetMode::Unslowed | crate::tower_def::TargetMode::Undotted);
        let lock = |c: &Cand| control.then_some(c.e);
        if !fire(&mut commands, &mut bullet_pool, &mut fx, &mut glow_mats, &shader_mats, &tower, t_tf.translation, dir, range, damage, dot_dps, lock(&target)) {
            continue; // pool prazdny -> cooldown se nespotrebuje, zkusi znovu
        }
        // vic cilu naraz: slow / DoT veze dalsi prvni bez efektu (cela rana), DDoS Swarm nejblizsi (slabsi rana)
        if tower.extra.multishot > 0 {
            cands.retain(|c| c.e != target.e);
            if control { cands.sort_by(|a, b| first_unmarked(tower.extra.target, a, b)); }
            else { cands.sort_by(|a, b| a.dist.total_cmp(&b.dist)); }
            let extra = cands.iter().take(tower.extra.multishot as usize).copied().collect::<Vec<_>>();
            for c in extra {
                let d = (c.pos - t_pos).normalize_or_zero();
                if d == Vec2::ZERO { continue; }
                fire(&mut commands, &mut bullet_pool, &mut fx, &mut glow_mats, &shader_mats, &tower, t_tf.translation, d, range, base * tower.extra.multishot_pct, dot_dps, lock(&c));
            }
        }
        tower.cooldown = 1.0 / (tower.fire_rate * t_slow.map_or(1.0, |s| s.factor) * mods.map_or(1.0, |m| m.rate_mul));
        tower.hit_count += 1;
    }
}

pub fn move_bullets(
    mut q: Query<(&mut Transform, &mut Bullet)>,
    creeps: Query<&Transform, (With<Creep>, Without<Bullet>)>,
    time: Res<Time>,
    paused: Res<crate::resources::WavePaused>,
) {
    if paused.0 { return; }
    for (mut tf, mut b) in q.iter_mut() {
        if !b.active { continue; } // volny slot z poolu
        let mut step = b.vel * time.delta_secs();
        if let Some(target) = b.lock {
            match creeps.get(target) {
                Ok(c) => {
                    let to = c.translation.truncate() - tf.translation.truncate();
                    let dir = to.normalize_or_zero();
                    b.vel = dir * b.vel.length();
                    step = dir * step.length().min(to.length()); // nepreletet cil
                    if crate::fx::shader_bullet(b.kind) { tf.rotation = Quat::from_rotation_z(dir.y.atan2(dir.x)); }
                }
                Err(_) => b.lock = None, // cil zmizel: leti rovne dal a zasahne kohokoli
            }
        }
        tf.translation.x += step.x;
        tf.translation.y += step.y;
        b.life.tick(time.delta());
    }
}

fn add_frame_dmg(map: &mut HashMap<Entity, (Vec2, f32, Color)>, e: Entity, pos: Vec2, dmg: f32, col: Color) {
    map.entry(e).or_insert((pos, 0.0, col)).1 += dmg;
}

// slow: plati jen nejsilnejsi; silnejsi nebo stejny slow prepise a obnovi trvani, slabsi se zahodi
fn apply_slow(commands: &mut Commands, slows: &mut Query<&mut crate::components::SlowDebuff>, e: Entity, strength: f32, secs: f32) {
    let factor = 1.0 - strength.clamp(0.0, crate::wave_def::SLOW_CAP);
    if let Ok(mut s) = slows.get_mut(e) {
        if factor <= s.factor {
            s.factor = factor;
            s.timer = Timer::from_seconds(secs, TimerMode::Once);
        }
    } else if let Some(mut ec) = commands.get_entity(e) {
        ec.try_insert(crate::components::SlowDebuff { timer: Timer::from_seconds(secs, TimerMode::Once), factor });
    }
}

// DoT: silnejsi hodnota vyhraje, trvani se obnovi; obnoveni neresetuje cas do dalsiho tiku
fn apply_burn(commands: &mut Commands, burns: &mut Query<&mut crate::components::BurnDebuff>, e: Entity, b: &Bullet, dps: f32) {
    if let Ok(mut burn) = burns.get_mut(e) {
        if dps >= burn.dps { burn.dps = dps; burn.kind = b.kind; burn.level = b.level; }
        burn.regen_cut = burn.regen_cut.max(b.extra.regen_cut);
        burn.timer = Timer::from_seconds(b.dot_dur, TimerMode::Once);
    } else if let Some(mut ec) = commands.get_entity(e) {
        ec.try_insert(crate::components::BurnDebuff {
            timer: Timer::from_seconds(b.dot_dur, TimerMode::Once),
            tick: Timer::from_seconds(0.5, TimerMode::Repeating),
            dps,
            level: b.level,
            kind: b.kind,
            regen_cut: b.extra.regen_cut,
        });
    }
}

// nejblizsi creepove kolem `pos` (bez `skip`), nejvys `max`
fn nearest_others(grid: &crate::resources::CreepGrid, near: &mut Vec<(Entity, Vec2)>, pos: Vec2, radius: f32, skip: Entity, max: u32) {
    near.clear();
    grid.query(pos, radius, near);
    near.retain(|(e, p)| *e != skip && p.distance(pos) <= radius);
    near.sort_by(|a, b| a.1.distance_squared(pos).total_cmp(&b.1.distance_squared(pos)));
    near.truncate(max as usize);
}

#[allow(clippy::too_many_arguments)]
pub fn bullet_hit(
    mut commands: Commands,
    mut pool: ResMut<crate::resources::DamageNumberPool>,
    mut bullet_pool: ResMut<crate::resources::BulletPool>,
    mut bolt_pool: ResMut<crate::systems::effects::BoltPool>,
    grid: Res<crate::resources::CreepGrid>,
    mut bullets: Query<(Entity, &Transform, &mut Bullet, &mut Visibility), (Without<Creep>, Without<Tower>)>,
    mut creeps: Query<(&mut crate::components::Health, Option<&crate::components::Marked>), With<Creep>>,
    creep_defs: Query<(Option<&crate::components::Resist>, Option<&crate::components::DmgTarget>)>, // odolnosti a damage typy
    mut slows: Query<&mut crate::components::SlowDebuff>,
    mut burns: Query<&mut crate::components::BurnDebuff>,
    mut time_and_pause: ParamSet<(Res<Time>, Res<crate::resources::WavePaused>)>,
    mut waves: ResMut<crate::fx::ShockwavePool>,
    mut wave_mats: ResMut<Assets<crate::fx::ShockwaveMaterial>>,
) {
    if time_and_pause.p1().0 { return; }
    let now = time_and_pause.p0().elapsed_secs_wrapped();
    let mut frame_dmg: HashMap<Entity, (Vec2, f32, Color)> = HashMap::new(); // 1 cislo na creepa za snimek
    let mut near: Vec<(Entity, Vec2)> = Vec::new(); // znovupouzity buffer - zadna alokace na strelu
    let mut chained: Vec<Entity> = Vec::new(); // kdo uz byl v chainu zasazen (znovupouzity buffer)
    let hit_col = Color::srgb(1.0, 0.4, 0.1);
    for (b_ent, b_tf, mut bullet, mut b_vis) in bullets.iter_mut() {
        if !bullet.active { continue; } // volny slot z poolu
        if bullet.life.finished() { bullet.active = false; *b_vis = Visibility::Hidden; bullet_pool.free.push(b_ent); continue; }
        let b_pos = b_tf.translation.truncate();
        // zasah: nejblizsi creep do hit_radius - hleda se jen v okoli (prostorova mrizka)
        near.clear();
        grid.query(b_pos, bullet.hit_radius, &mut near);
        let Some(&(hit_ent, hit_pos)) = near.iter().filter(|(e, _)| bullet.lock.map_or(true, |t| t == *e)).min_by(|a, b| a.1.distance_squared(b_pos).total_cmp(&b.1.distance_squared(b_pos))) else { continue; };
        let x = bullet.extra;
        // primarni cil: cela rana (+ znacka Backdooru)
        if let Ok((mut hp, marked)) = creeps.get_mut(hit_ent) {
            let dmg = bullet.damage * resist_mul(&creep_defs, hit_ent, bullet.kind) * (1.0 + marked.map_or(0.0, |m| m.mul));
            hp.0 -= dmg;
            add_frame_dmg(&mut frame_dmg, hit_ent, hit_pos, dmg, hit_col);
        }
        // splash: nejvys splash_max dalsich creepu v okoli za podil rany
        if bullet.aoe > 0.0 {
            crate::fx::spawn_shockwave(&mut commands, &mut waves, &mut wave_mats, now, hit_pos, bullet.aoe, attack_def(bullet.kind).color, 0.35); // vybuch
            nearest_others(&grid, &mut near, hit_pos, bullet.aoe, hit_ent, x.splash_max);
            for &(c_ent, c_pos) in near.iter() {
                if let Ok((mut hp, marked)) = creeps.get_mut(c_ent) {
                    let dmg = bullet.damage * x.splash_pct * resist_mul(&creep_defs, c_ent, bullet.kind) * (1.0 + marked.map_or(0.0, |m| m.mul));
                    hp.0 -= dmg;
                    add_frame_dmg(&mut frame_dmg, c_ent, c_pos, dmg, hit_col);
                }
            }
        }
        // slow: jen zasazeny cil (vic cilu resi veze vic strelami)
        if bullet.slow > 0.0 {
            apply_slow(&mut commands, &mut slows, hit_ent, bullet.slow * (1.0 - slow_resist(&creep_defs, hit_ent)), x.slow_dur);
        }
        // DoT: primarni cil, Overheated CPU i polovinu na 1 souseda
        if bullet.dot_dps > 0.0 {
            apply_burn(&mut commands, &mut burns, hit_ent, &bullet, bullet.dot_dps);
            if x.dot_spread > 0.0 {
                nearest_others(&grid, &mut near, hit_pos, x.dot_spread, hit_ent, 1);
                for &(c_ent, _) in near.iter() { apply_burn(&mut commands, &mut burns, c_ent, &bullet, bullet.dot_dps * 0.5); }
            }
        }
        // Backdoor: oznaceny cil dostava vic primeho damage
        if x.mark > 0.0 {
            if let Some(mut ec) = commands.get_entity(hit_ent) {
                ec.try_insert(crate::components::Marked { mul: x.mark, timer: Timer::from_seconds(2.0, TimerMode::Once) });
            }
        }
        if bullet.chain_left > 0 {
            // chain: skace vzdy na nejblizsiho jeste nezasazeneho creepa, kazdy skok o chain_falloff mene damage
            chained.clear();
            chained.push(hit_ent);
            let mut cur_pos = hit_pos;
            let mut dmg = bullet.damage;
            for _ in 0..bullet.chain_left {
                near.clear();
                grid.query(cur_pos, bullet.chain_radius, &mut near);
                let next = near.iter().filter(|(e, p)| !chained.contains(e) && p.distance(cur_pos) <= bullet.chain_radius).min_by(|a, b| a.1.distance_squared(cur_pos).total_cmp(&b.1.distance_squared(cur_pos)));
                let Some(&(c_ent, c_pos)) = next else { break; };
                dmg *= bullet.chain_falloff;
                if let Ok((mut hp, marked)) = creeps.get_mut(c_ent) {
                    let shown = dmg * resist_mul(&creep_defs, c_ent, bullet.kind) * (1.0 + marked.map_or(0.0, |m| m.mul));
                    hp.0 -= shown;
                    add_frame_dmg(&mut frame_dmg, c_ent, c_pos, shown, Color::srgb(0.6, 0.9, 1.0));
                }
                crate::systems::effects::spawn_bolt(&mut commands, &mut bolt_pool, cur_pos, c_pos); // svetla car mezi creepy
                chained.push(c_ent);
                cur_pos = c_pos;
            }
        }
        bullet.active = false; *b_vis = Visibility::Hidden; bullet_pool.free.push(b_ent); // zpet do poolu
    }
    // 1 cislo na creepa za snimek (soucet vsech zasahu)
    for (_, (pos, dmg, col)) in frame_dmg {
        crate::systems::debuff::spawn_damage_number(&mut commands, &mut pool, dmg, col, Vec2::new(pos.x, pos.y + 18.0), 25.0, 0.7);
    }
}

// Pred bullet_hit: prebuduje prostorovou mrizku creepu
pub fn build_creep_grid(mut grid: ResMut<crate::resources::CreepGrid>, creeps: Query<(Entity, &Transform), With<Creep>>) {
    grid.clear();
    for (e, tf) in creeps.iter() { grid.insert(e, tf.translation.truncate()); }
}

const BULLET_POOL_SIZE: usize = 800; // max strel naraz; kdyz dojdou, veze chvili nestrili

// Startup: predvytvori skryte strely
pub fn setup_bullet_pool(mut commands: Commands, mut pool: ResMut<crate::resources::BulletPool>) {
    for _ in 0..BULLET_POOL_SIZE {
        let e = commands.spawn((
            Sprite { color: Color::srgb(1.0, 1.0, 0.8), custom_size: Some(Vec2::new(8.0, 8.0)), ..default() },
            Transform::from_xyz(0.0, 0.0, 6.0),
            Visibility::Hidden,
            Bullet::default(),
        )).id();
        pool.free.push(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tower(kind: u8) -> Tower {
        let def = crate::tower_def::get_tower_def(kind, 1);
        Tower { side: crate::components::Side::Player, damage_min: def.dmg_min, damage_max: def.dmg_max, range: def.range, fire_rate: 1.0, cooldown: 0.0, kind, col: 0, row: 0, level: 1, splash: 0.0, slow_per_hit: 0.0, dot_dps: 0.0, dot_duration: 0.0, chain_targets: 0, chain_radius: 0.0, chain_falloff: 1.0, extra: def.extra, focus: None, focus_hits: 0, hit_count: 0, invested: 0 }
    }

    fn cand(i: u32, dist: f32, hp: f32) -> Cand {
        Cand { e: Entity::from_raw(i), pos: Vec2::ZERO, dist, left: dist, hp, max_hp: 100.0, slowed: false, dotted: false, big: false }
    }

    #[test]
    fn targeting_modes_pick_nearest_strongest_weakest_and_unslowed() {
        use crate::special::*;
        let mut cands = vec![cand(1, 50.0, 30.0), cand(2, 20.0, 80.0), cand(3, 90.0, 10.0)];
        assert_eq!(pick_target(&cands, &tower(CAPS_LOCK)).unwrap().e, Entity::from_raw(2));
        assert_eq!(pick_target(&cands, &tower(BANHAMMER)).unwrap().e, Entity::from_raw(2));
        assert_eq!(pick_target(&cands, &tower(POP_UP)).unwrap().e, Entity::from_raw(3));
        cands[1].slowed = true;
        assert_eq!(pick_target(&cands, &tower(BAIT_POST)).unwrap().e, Entity::from_raw(1));
    }

    #[test]
    fn slow_and_dot_towers_aim_at_the_first_creep_without_the_effect() {
        use crate::special::*;
        let mut cands = vec![cand(1, 10.0, 50.0), cand(2, 80.0, 50.0), cand(3, 40.0, 50.0)];
        cands[0].left = 500.0;
        cands[1].left = 100.0; // nejdal na ceste, i kdyz nejdal od veze
        cands[2].left = 300.0;
        for kind in [BAIT_POST, FLAMEWAR] {
            assert_eq!(pick_target(&cands, &tower(kind)).unwrap().e, Entity::from_raw(2));
        }
        cands[1].slowed = true;
        assert_eq!(pick_target(&cands, &tower(BAIT_POST)).unwrap().e, Entity::from_raw(3));
        assert_eq!(pick_target(&cands, &tower(FLAMEWAR)).unwrap().e, Entity::from_raw(2));
    }

    #[test]
    fn a_locked_bullet_follows_its_creep() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(crate::resources::WavePaused(false))
            .add_systems(Update, move_bullets);
        let creep = app.world_mut().spawn((Transform::from_xyz(0.0, 50.0, 0.0), Creep { is_boss: false, is_mega: false, base_radius: 8.0, speed_mul: 1.0, leak_cost: 1, kill_gold: 0 })).id();
        let bullet = app.world_mut().spawn((Transform::default(), Bullet { active: true, vel: Vec2::X * 100.0, lock: Some(creep), life: Timer::from_seconds(5.0, TimerMode::Once), ..default() })).id();
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs(1));
        app.update();
        assert_eq!(app.world().get::<Transform>(bullet).unwrap().translation.truncate(), Vec2::new(0.0, 50.0));
    }

    #[test]
    fn focus_towers_keep_their_target_and_get_the_bonus() {
        use crate::special::*;
        let cands = vec![cand(1, 50.0, 30.0), cand(2, 20.0, 80.0)];
        let mut pc = tower(THIS_PC);
        pc.focus = Some(Entity::from_raw(1));
        assert_eq!(pick_target(&cands, &pc).unwrap().e, Entity::from_raw(1)); // drzi cil, i kdyz neni nejblizsi
        pc.focus_hits = 2;
        assert_eq!(shot_damage(&pc, 10.0, &cands[0], 100.0), 10.0);
        pc.focus_hits = 3;
        assert!((shot_damage(&pc, 10.0, &cands[0], 100.0) - 12.5).abs() < 0.001);
        let mut trojan = tower(TROJAN);
        trojan.focus_hits = 4;
        assert!((shot_damage(&trojan, 10.0, &cands[0], 100.0) - 18.0).abs() < 0.001);
        trojan.focus_hits = 5;
        assert_eq!(shot_damage(&trojan, 10.0, &cands[0], 100.0), 10.0);
    }

    #[test]
    fn boss_high_hp_and_far_bonuses() {
        use crate::special::*;
        let mut boss = cand(1, 80.0, 90.0);
        boss.big = true;
        assert!((shot_damage(&tower(BANHAMMER), 10.0, &boss, 100.0) - 12.5).abs() < 0.001);
        assert!((shot_damage(&tower(DEEP_SCAN), 10.0, &boss, 100.0) - 12.0).abs() < 0.001);
        assert!((shot_damage(&tower(CRT_MONITOR), 10.0, &boss, 100.0) - 12.0).abs() < 0.001);
        assert_eq!(shot_damage(&tower(CRT_MONITOR), 10.0, &cand(2, 30.0, 90.0), 100.0), 10.0);
    }

    #[test]
    fn bullets_do_not_move_during_game_pause() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(crate::resources::WavePaused(true))
            .add_systems(Update, move_bullets);
        let bullet = crate::components::Bullet {
            active: true,
            vel: Vec2::X,
            life: Timer::from_seconds(5.0, TimerMode::Once),
            ..default()
        };
        let entity = app.world_mut().spawn((Transform::default(), bullet)).id();
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs(2));
        app.update();
        assert_eq!(app.world().get::<Transform>(entity).unwrap().translation, Vec3::ZERO);
        assert_eq!(app.world().get::<crate::components::Bullet>(entity).unwrap().life.remaining_secs(), 5.0);
    }
}
