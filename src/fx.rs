// SHADEROVE EFEKTY: zarici strely, kruh dosahu, razove vlny.
#![allow(dead_code)] // derive ShaderType generuje kontrolni funkce, ktere se nevolaji
// Shadery jsou v assets/shaders/*.wgsl, tady jsou k nim materialy a pool razovych vln.
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};
use bevy::sprite::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct FxParams {
    pub color: Vec4,
    pub extra: Vec4,
}

fn params(color: Color, extra: Vec4) -> FxParams {
    let c = color.to_linear();
    FxParams { color: Vec4::new(c.red, c.green, c.blue, c.alpha), extra }
}

macro_rules! fx_material {
    ($name:ident, $path:literal) => {
        #[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
        pub struct $name {
            #[uniform(0)]
            pub params: FxParams,
        }
        impl Material2d for $name {
            fn fragment_shader() -> ShaderRef { $path.into() }
            fn alpha_mode(&self) -> AlphaMode2d { AlphaMode2d::Blend }
        }
    };
}
fx_material!(GlowMaterial, "shaders/glow.wgsl");
fx_material!(RangeMaterial, "shaders/range.wgsl");
fx_material!(ShockwaveMaterial, "shaders/shockwave.wgsl");

// === SHADEROVE VEZE A JEJICH STRELY ===
// Kazda vez ma vlastni shader, cas jde do materialu v uniformu (TimeParams.t.x).
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct TimeParams { pub t: Vec4 } // x = cas (s), y = uhel mireni hlavy (rad), z = s od posledniho vystrelu, w = pocet vystrelu + nabiti (0..1)

macro_rules! time_material {
    ($name:ident, $path:literal) => {
        #[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
        pub struct $name {
            #[uniform(0)]
            pub time: TimeParams,
        }
        impl Material2d for $name {
            fn fragment_shader() -> ShaderRef { $path.into() }
            fn alpha_mode(&self) -> AlphaMode2d { AlphaMode2d::Blend }
        }
    };
}
time_material!(GlitchTurretMaterial, "shaders/glitch_turret.wgsl");
time_material!(GlitchBulletMaterial, "shaders/glitch_bullet.wgsl");
time_material!(FrostBulletMaterial, "shaders/frost_bullet.wgsl");
time_material!(CookedTurretMaterial, "shaders/cooked_turret.wgsl");
time_material!(CookedBulletMaterial, "shaders/cooked_bullet.wgsl");
time_material!(CtrlZTurretMaterial, "shaders/ctrlz_turret.wgsl");
time_material!(CtrlZBulletMaterial, "shaders/ctrlz_bullet.wgsl");
time_material!(AimbotTurretMaterial, "shaders/aimbot_turret.wgsl");
time_material!(LoadingTurretMaterial, "shaders/loading_turret.wgsl");
time_material!(AimbotBulletMaterial, "shaders/aimbot_bullet.wgsl");

// kazda shaderova vez ma vlastni material (uhel mireni se u kazde veze lisi) -
// vytvari se ve shader_tower_visual_system a uklada do komponenty TurretGfx
#[derive(Component, Clone)]
pub enum TurretGfx {
    Glitch(Handle<GlitchTurretMaterial>),
    Cooked(Handle<CookedTurretMaterial>),
    CtrlZ(Handle<CtrlZTurretMaterial>),
    Aimbot(Handle<AimbotTurretMaterial>),
    Loading(Handle<LoadingTurretMaterial>),
}

// aktualni natoceni hlavy veze (plynule se staci za cilem)
// a kdy naposledy vystrelila (animace hlavne bezi jen pri skutecnem vystrelu)
#[derive(Component)]
pub struct TurretAim { pub angle: f32, pub last_shots: u32, pub since_shot: f32 }
impl Default for TurretAim {
    fn default() -> Self { Self { angle: 0.0, last_shots: 0, since_shot: 99.0 } }
}

// ktera vez vlastni ktery material - po odstraneni veze (prodej, upgrade, konec zapasu) se material uvolni
#[derive(Resource, Default)]
pub struct TurretMats { pub map: std::collections::HashMap<Entity, TurretGfx> }

// sdilene materialy strel (cas se do nich pise kazdy snimek) a ctverec pro mesh
#[derive(Resource, Default)]
pub struct ShaderMats {
    pub quad: Handle<Mesh>,
    pub turret_quad: Handle<Mesh>, // ctverec velikosti policka (vez se nesmi skalovat, jinak naroste i text R1 nad ni)
    pub glitch_bullet: Handle<GlitchBulletMaterial>,
    pub frost_bullet: Handle<FrostBulletMaterial>,
    pub cooked_bullet: Handle<CookedBulletMaterial>,
    pub ctrlz_bullet: Handle<CtrlZBulletMaterial>,
    pub aimbot_bullet: Handle<AimbotBulletMaterial>,
}

// vez, ktera se kresli shaderem (None = barevny ctverecek / ikona)
pub fn shader_tower(kind: u8) -> bool {
    matches!(
        kind,
        crate::constants::GLITCH_INJECTOR
            | crate::special::NERFKA
            | crate::special::PEPA
            | crate::special::SNIPER
            | crate::special::MRAZAK
    )
}

// strela, ktera se kresli shaderem
pub fn shader_bullet(kind: u8) -> bool {
    shader_tower(kind) || kind == crate::special::MRAZAK
}

// Poole střel a veze sdileji entity, takze se pred novym vzhledem musi sundat vsechny ostatni materialy.
pub fn clear_bullet_visual(commands: &mut Commands, e: Entity) {
    commands.entity(e).remove::<(
        Sprite,
        Mesh2d,
        MeshMaterial2d<GlowMaterial>,
        MeshMaterial2d<GlitchBulletMaterial>,
        MeshMaterial2d<FrostBulletMaterial>,
        MeshMaterial2d<CookedBulletMaterial>,
        MeshMaterial2d<CtrlZBulletMaterial>,
        MeshMaterial2d<AimbotBulletMaterial>,
    )>();
}

fn clear_turret_visual(commands: &mut Commands, e: Entity) {
    commands.entity(e).remove::<(
        Sprite,
        Mesh2d,
        MeshMaterial2d<GlitchTurretMaterial>,
        MeshMaterial2d<CookedTurretMaterial>,
        MeshMaterial2d<CtrlZTurretMaterial>,
        MeshMaterial2d<AimbotTurretMaterial>,
        MeshMaterial2d<LoadingTurretMaterial>,
    )>();
}

fn shader_time_system(
    time: Res<Time>,
    mats: Res<ShaderMats>,
    mut glitch_bullets: ResMut<Assets<GlitchBulletMaterial>>,
    mut frost_bullets: ResMut<Assets<FrostBulletMaterial>>,
    mut cooked_bullets: ResMut<Assets<CookedBulletMaterial>>,
    mut ctrlz_bullets: ResMut<Assets<CtrlZBulletMaterial>>,
    mut aimbot_bullets: ResMut<Assets<AimbotBulletMaterial>>,
) {
    let t = Vec4::new(time.elapsed_secs(), 0.0, 0.0, 0.0);
    if let Some(m) = glitch_bullets.get_mut(&mats.glitch_bullet) { m.time.t = t; }
    if let Some(m) = frost_bullets.get_mut(&mats.frost_bullet) { m.time.t = t; }
    if let Some(m) = cooked_bullets.get_mut(&mats.cooked_bullet) { m.time.t = t; }
    if let Some(m) = ctrlz_bullets.get_mut(&mats.ctrlz_bullet) { m.time.t = t; }
    if let Some(m) = aimbot_bullets.get_mut(&mats.aimbot_bullet) { m.time.t = t; }
}

// material veze se uvolni, jakmile entita veze zmizi (prodej, upgrade = respawn, konec zapasu),
// aby po opakovanych upracích nic nelezelo v Assets
fn free_turret_mats_system(
    mut removed: RemovedComponents<TurretGfx>,
    mut owned: ResMut<TurretMats>,
    mut glitch_turrets: ResMut<Assets<GlitchTurretMaterial>>,
    mut cooked_turrets: ResMut<Assets<CookedTurretMaterial>>,
    mut ctrlz_turrets: ResMut<Assets<CtrlZTurretMaterial>>,
    mut aimbot_turrets: ResMut<Assets<AimbotTurretMaterial>>,
    mut loading_turrets: ResMut<Assets<LoadingTurretMaterial>>,
) {
    for e in removed.read() {
        match owned.map.remove(&e) {
            Some(TurretGfx::Glitch(h)) => { glitch_turrets.remove(&h); }
            Some(TurretGfx::Cooked(h)) => { cooked_turrets.remove(&h); }
            Some(TurretGfx::CtrlZ(h)) => { ctrlz_turrets.remove(&h); }
            Some(TurretGfx::Aimbot(h)) => { aimbot_turrets.remove(&h); }
            Some(TurretGfx::Loading(h)) => { loading_turrets.remove(&h); }
            None => {}
        }
    }
}

// nova vez s shaderem dostane misto barevneho ctverecku Mesh2d s materialem;
// upgrade vez respawnuje, takze to plati i pro vyssi ranky
fn shader_tower_visual_system(
    mut commands: Commands,
    mats: Res<ShaderMats>,
    mut glitch_turrets: ResMut<Assets<GlitchTurretMaterial>>,
    mut cooked_turrets: ResMut<Assets<CookedTurretMaterial>>,
    mut ctrlz_turrets: ResMut<Assets<CtrlZTurretMaterial>>,
    mut aimbot_turrets: ResMut<Assets<AimbotTurretMaterial>>,
    mut loading_turrets: ResMut<Assets<LoadingTurretMaterial>>,
    mut owned: ResMut<TurretMats>,
    mut q: Query<(Entity, &crate::components::Tower, &mut Transform), Added<crate::components::Tower>>,
) {
    if q.is_empty() { return; }
    let t = TimeParams::default();
    for (e, tower, mut tf) in q.iter_mut() {
        if !shader_tower(tower.kind) || crate::constants::tower_icon_path(tower.kind).is_some() { continue; }
        tf.scale = Vec3::ONE; // velikost dava mesh, ne scale (deti veze = texty by se zvetsily s ni)
        clear_turret_visual(&mut commands, e);
        // vlastni material pro kazdou vez: do time.y se pise uhel mireni
        match tower.kind {
            crate::constants::GLITCH_INJECTOR => {
                let h = glitch_turrets.add(GlitchTurretMaterial { time: t });
                owned.map.insert(e, TurretGfx::Glitch(h.clone()));
                commands.entity(e).insert((MeshMaterial2d(h.clone()), TurretGfx::Glitch(h)));
            }
            crate::special::NERFKA => {
                let h = cooked_turrets.add(CookedTurretMaterial { time: t });
                owned.map.insert(e, TurretGfx::Cooked(h.clone()));
                commands.entity(e).insert((MeshMaterial2d(h.clone()), TurretGfx::Cooked(h)));
            }
            crate::special::PEPA => {
                let h = ctrlz_turrets.add(CtrlZTurretMaterial { time: t });
                owned.map.insert(e, TurretGfx::CtrlZ(h.clone()));
                commands.entity(e).insert((MeshMaterial2d(h.clone()), TurretGfx::CtrlZ(h)));
            }
            crate::special::MRAZAK => {
                let h = loading_turrets.add(LoadingTurretMaterial { time: t });
                owned.map.insert(e, TurretGfx::Loading(h.clone()));
                commands.entity(e).insert((MeshMaterial2d(h.clone()), TurretGfx::Loading(h)));
            }
            _ => {
                let h = aimbot_turrets.add(AimbotTurretMaterial { time: t });
                owned.map.insert(e, TurretGfx::Aimbot(h.clone()));
                commands.entity(e).insert((MeshMaterial2d(h.clone()), TurretGfx::Aimbot(h)));
            }
        }
        commands.entity(e).insert((Mesh2d(mats.turret_quad.clone()), TurretAim { last_shots: tower.hit_count, ..default() }));
    }
}

// hlava shaderove veze se otaci za nejblizsim creepem v dosahu (time.y = uhel v radianech)
fn turret_aim_system(
    time: Res<Time>,
    mut q: Query<(&Transform, &crate::components::Tower, &TurretGfx, &mut TurretAim)>,
    creeps: Query<&Transform, (With<crate::components::Creep>, Without<crate::components::Tower>)>,
    mut glitch_turrets: ResMut<Assets<GlitchTurretMaterial>>,
    mut cooked_turrets: ResMut<Assets<CookedTurretMaterial>>,
    mut ctrlz_turrets: ResMut<Assets<CtrlZTurretMaterial>>,
    mut aimbot_turrets: ResMut<Assets<AimbotTurretMaterial>>,
    mut loading_turrets: ResMut<Assets<LoadingTurretMaterial>>,
) {
    if q.is_empty() { return; }
    let now = time.elapsed_secs();
    let turn = 1.0 - (-14.0 * time.delta_secs()).exp(); // cim vyssi, tim rychlejsi otoceni
    for (tf, tower, gfx, mut aim) in q.iter_mut() {
        let pos = tf.translation.truncate();
        let range_sq = tower.range * tower.range;
        let mut best = f32::MAX;
        let mut wanted: Option<f32> = None;
        for c_tf in creeps.iter() {
            let p = c_tf.translation.truncate();
            let d = pos.distance_squared(p);
            if d <= range_sq && d < best {
                best = d;
                let v = p - pos;
                wanted = Some(v.y.atan2(v.x));
            }
        }
        // novy vystrel = hit_count se zvedl (tower_shoot ho zvysuje pri kazde rane)
        if tower.hit_count != aim.last_shots {
            aim.last_shots = tower.hit_count;
            aim.since_shot = 0.0;
        } else {
            aim.since_shot = (aim.since_shot + time.delta_secs()).min(99.0);
        }
        // nabiti na dalsi ranu 0..1 (kdyz vez stoji bez cile, zustane nabita)
        let interval = 1.0 / tower.fire_rate.max(0.01);
        let charge = (1.0 - tower.cooldown.max(0.0) / interval).clamp(0.0, 0.999);
        if let Some(target) = wanted {
            // otoceni po kratsi strane kruhu
            let diff = (target - aim.angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            aim.angle += diff * turn;
        }
        let t = Vec4::new(now, aim.angle, aim.since_shot, (tower.hit_count % 3000) as f32 + charge);
        match gfx {
            TurretGfx::Glitch(h) => { if let Some(m) = glitch_turrets.get_mut(h) { m.time.t = t; } }
            TurretGfx::Cooked(h) => { if let Some(m) = cooked_turrets.get_mut(h) { m.time.t = t; } }
            TurretGfx::CtrlZ(h) => { if let Some(m) = ctrlz_turrets.get_mut(h) { m.time.t = t; } }
            TurretGfx::Aimbot(h) => { if let Some(m) = aimbot_turrets.get_mut(h) { m.time.t = t; } }
            TurretGfx::Loading(h) => { if let Some(m) = loading_turrets.get_mut(h) { m.time.t = t; } }
        }
    }
}

pub struct FxPlugin;
impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            Material2dPlugin::<GlowMaterial>::default(),
            Material2dPlugin::<RangeMaterial>::default(),
            Material2dPlugin::<ShockwaveMaterial>::default(),
            Material2dPlugin::<GlitchTurretMaterial>::default(),
            Material2dPlugin::<GlitchBulletMaterial>::default(),
            Material2dPlugin::<FrostBulletMaterial>::default(),
            Material2dPlugin::<CookedTurretMaterial>::default(),
            Material2dPlugin::<CookedBulletMaterial>::default(),
            Material2dPlugin::<CtrlZTurretMaterial>::default(),
            Material2dPlugin::<CtrlZBulletMaterial>::default(),
            Material2dPlugin::<AimbotTurretMaterial>::default(),
            Material2dPlugin::<AimbotBulletMaterial>::default(),
            Material2dPlugin::<LoadingTurretMaterial>::default(),
        ))
        .add_plugins(StatusFxPlugin)
        .init_resource::<TurretMats>()
        .add_systems(Update, (shader_time_system, shader_tower_visual_system, turret_aim_system).run_if(resource_exists::<ShaderMats>))
        .add_systems(Update, free_turret_mats_system);
    }
}

// sdileny ctverec 1x1 (velikost efektu se dela pres scale) + zarici material pro kazdy druh veze
#[derive(Resource)]
pub struct FxAssets {
    pub quad: Handle<Mesh>,
    pub glow: std::collections::HashMap<u8, Handle<GlowMaterial>>,
}

impl FxAssets {
    // zarici material pro druh veze (vytvori se pri prvni strele toho druhu)
    pub fn glow_for(&mut self, kind: u8, color: Color, mats: &mut Assets<GlowMaterial>) -> Handle<GlowMaterial> {
        self.glow.entry(kind).or_insert_with(|| mats.add(GlowMaterial { params: params(color, Vec4::new(kind as f32 * 1.7, 0.0, 0.0, 0.0)) })).clone()
    }
}

// pool razovych vln: kazda ma vlastni material (zacatek a barva v uniformu), bere se dokola nejstarsi
#[derive(Resource, Default)]
pub struct ShockwavePool { pub items: Vec<(Entity, Handle<ShockwaveMaterial>)>, pub next: usize }

const SHOCKWAVE_POOL_SIZE: usize = 48;

pub fn setup_fx(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut waves: ResMut<Assets<ShockwaveMaterial>>,
    mut glitch_bullets: ResMut<Assets<GlitchBulletMaterial>>,
    mut frost_bullets: ResMut<Assets<FrostBulletMaterial>>,
    mut cooked_bullets: ResMut<Assets<CookedBulletMaterial>>,
    mut ctrlz_bullets: ResMut<Assets<CtrlZBulletMaterial>>,
    mut aimbot_bullets: ResMut<Assets<AimbotBulletMaterial>>,
) {
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    let t = TimeParams::default();
    let cell = crate::constants::CELL - 2.0;
    commands.insert_resource(ShaderMats {
        quad: quad.clone(),
        turret_quad: meshes.add(Rectangle::new(cell, cell)),
        glitch_bullet: glitch_bullets.add(GlitchBulletMaterial { time: t }),
        frost_bullet: frost_bullets.add(FrostBulletMaterial { time: t }),
        cooked_bullet: cooked_bullets.add(CookedBulletMaterial { time: t }),
        ctrlz_bullet: ctrlz_bullets.add(CtrlZBulletMaterial { time: t }),
        aimbot_bullet: aimbot_bullets.add(AimbotBulletMaterial { time: t }),
    });
    let mut pool = ShockwavePool::default();
    for _ in 0..SHOCKWAVE_POOL_SIZE {
        // zacatek v minulosti = neviditelna (shader ji zahodi)
        let mat = waves.add(ShockwaveMaterial { params: params(Color::WHITE, Vec4::new(-100.0, 0.5, 0.0, 0.0)) });
        let e = commands.spawn((Mesh2d(quad.clone()), MeshMaterial2d(mat.clone()), Transform::from_xyz(0.0, 0.0, 6.5))).id();
        pool.items.push((e, mat));
    }
    commands.insert_resource(pool);
    commands.insert_resource(FxAssets { quad, glow: Default::default() });
}

// spusti razovou vlnu v miste `pos` o polomeru `radius`
pub fn spawn_shockwave(commands: &mut Commands, pool: &mut ShockwavePool, mats: &mut Assets<ShockwaveMaterial>, now: f32, pos: Vec2, radius: f32, color: Color, secs: f32) {
    if pool.items.is_empty() { return; }
    let (e, mat) = pool.items[pool.next].clone();
    pool.next = (pool.next + 1) % pool.items.len();
    if let Some(m) = mats.get_mut(&mat) { m.params = params(color, Vec4::new(now, secs, 0.0, 0.0)); }
    if let Some(mut ec) = commands.get_entity(e) {
        ec.insert(Transform::from_xyz(pos.x, pos.y, 6.5).with_scale(Vec3::new(radius * 2.0, radius * 2.0, 1.0)));
    }
}

// material kruhu dosahu s barvou veze a tloustkou okraje podle polomeru
pub fn range_params(color: Color, radius: f32) -> FxParams {
    params(color, Vec4::new(3.0 / radius.max(1.0), 0.0, 0.0, 0.0))
}


// === ZPOMALENI: shaderovy obrys kolem creepa (assets/shaders/status.wgsl) ===
fx_material!(StatusMaterial, "shaders/status.wgsl");

pub struct StatusFxPlugin;
impl Plugin for StatusFxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<StatusMaterial>::default())
            .add_systems(Update, slow_ring_swap_system);
    }
}

// kazdy novy obrys zpomaleni (SlowOutline) dostane misto plneho kruhu shaderovy kruzek;
// zmensovani podle zbyvajiciho casu dela dal update_outline pres scale
fn slow_ring_swap_system(
    mut commands: Commands,
    q: Query<Entity, Added<crate::components::SlowOutline>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StatusMaterial>>,
    mut cache: Local<Option<(Handle<Mesh>, Handle<StatusMaterial>)>>,
) {
    if q.is_empty() { return; }
    let (quad, mat) = cache.get_or_insert_with(|| (
        meshes.add(Rectangle::new(2.0, 2.0)), // 2x2: scale = polomer (stejne jako puvodni kruh)
        mats.add(StatusMaterial { params: params(Color::srgba(0.35, 0.75, 1.0, 0.95), Vec4::ZERO) }),
    )).clone();
    for e in q.iter() {
        if let Some(mut ec) = commands.get_entity(e) {
            ec.remove::<MeshMaterial2d<ColorMaterial>>().try_insert((Mesh2d(quad.clone()), MeshMaterial2d(mat.clone())));
        }
    }
}
