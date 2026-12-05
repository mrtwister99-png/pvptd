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
        ))
        .add_plugins(StatusFxPlugin)
        .add_systems(Update, (glitch_time_system, glitch_tower_visual_system).run_if(resource_exists::<GlitchMats>));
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

// === GLITCH INJECTOR: shaderova vez a jeji strela (assets/shaders/glitch_*.wgsl) ===
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct GlitchTime { pub t: Vec4 } // x = cas ve sekundach

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GlitchTurretMaterial {
    #[uniform(0)]
    pub time: GlitchTime,
}
impl Material2d for GlitchTurretMaterial {
    fn fragment_shader() -> ShaderRef { "shaders/glitch_turret.wgsl".into() }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GlitchBulletMaterial {
    #[uniform(0)]
    pub time: GlitchTime,
}
impl Material2d for GlitchBulletMaterial {
    fn fragment_shader() -> ShaderRef { "shaders/glitch_bullet.wgsl".into() }
    fn alpha_mode(&self) -> AlphaMode2d { AlphaMode2d::Blend }
}

// ledova strela veze Loading: 99% (assets/shaders/frost_bullet.wgsl)
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FrostBulletMaterial {
    #[uniform(0)]
    pub time: GlitchTime,
}
impl Material2d for FrostBulletMaterial {
    fn fragment_shader() -> ShaderRef { "shaders/frost_bullet.wgsl".into() }
    fn alpha_mode(&self) -> AlphaMode2d { AlphaMode2d::Blend }
}

// sdilene materialy (cas se do nich pise kazdy snimek) a ctverec pro mesh
#[derive(Resource, Default)]
pub struct GlitchMats {
    pub turret: Handle<GlitchTurretMaterial>,
    pub bullet: Handle<GlitchBulletMaterial>,
    pub frost_bullet: Handle<FrostBulletMaterial>,
    pub quad: Handle<Mesh>,
}

fn glitch_time_system(
    time: Res<Time>,
    mats: Res<GlitchMats>,
    mut turrets: ResMut<Assets<GlitchTurretMaterial>>,
    mut bullets: ResMut<Assets<GlitchBulletMaterial>>,
    mut frost: ResMut<Assets<FrostBulletMaterial>>,
) {
    let t = Vec4::new(time.elapsed_secs(), 0.0, 0.0, 0.0);
    if let Some(m) = turrets.get_mut(&mats.turret) { m.time.t = t; }
    if let Some(m) = bullets.get_mut(&mats.bullet) { m.time.t = t; }
    if let Some(m) = frost.get_mut(&mats.frost_bullet) { m.time.t = t; }
}

// nova vez Glitch Injector dostane misto barevneho ctverecku shader (upgrade vez respawnuje, takze to plati i pro ranky)
fn glitch_tower_visual_system(
    mut commands: Commands,
    mats: Res<GlitchMats>,
    mut q: Query<(Entity, &crate::components::Tower, &mut Transform), Added<crate::components::Tower>>,
) {
    if q.is_empty() { return; }
    for (e, tower, mut tf) in q.iter_mut() {
        if tower.kind != crate::constants::GLITCH_INJECTOR || crate::constants::tower_icon_path(tower.kind).is_some() { continue; }
        let s = crate::constants::CELL - 2.0;
        tf.scale = Vec3::new(s, s, 1.0);
        commands.entity(e).remove::<Sprite>().insert((Mesh2d(mats.quad.clone()), MeshMaterial2d(mats.turret.clone())));
    }
}

pub fn setup_fx(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut waves: ResMut<Assets<ShockwaveMaterial>>, mut turret_mats: ResMut<Assets<GlitchTurretMaterial>>, mut bullet_mats: ResMut<Assets<GlitchBulletMaterial>>, mut frost_mats: ResMut<Assets<FrostBulletMaterial>>) {
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    let glitch = GlitchMats {
        turret: turret_mats.add(GlitchTurretMaterial { time: GlitchTime::default() }),
        bullet: bullet_mats.add(GlitchBulletMaterial { time: GlitchTime::default() }),
        frost_bullet: frost_mats.add(FrostBulletMaterial { time: GlitchTime::default() }),
        quad: quad.clone(),
    };
    commands.insert_resource(glitch);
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
