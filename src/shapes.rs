// TVARY VEZI: damage veze = ctverec, DoT = mensi ctverec s ctvercovym ramem navic, slow = obraceny trojuhelnik,
// power-up = kosoctverec, Special budovy (symboly pod cilem) = hvezda. Barva zustava podle frakce (tower_def::faction_shade).
// Skupinove veze (splash / chain / multishot, 3. vez frakce) maji dvojity obrys.
// Shaderove veze maji vlastni vzhled, dostanou pod sebe jen podlozku sveho tvaru v barve frakce.
// Pro UI (balicek, nabidka stavby) jsou tytez tvary jako bile obrazky, barvi se pres ImageNode.color.
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::collections::HashMap;
use crate::components::Tower;
use crate::constants::CELL;
use crate::tower_def::get_tower_def;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TowerShape { Square, FramedSquare, TriangleDown, Rhombus, Star }

pub fn tower_shape(kind: u8) -> TowerShape {
    if crate::constants::is_special_tower(kind) { TowerShape::Star }
    else if crate::special::is_support(kind) { TowerShape::Rhombus }
    else if is_slow_slot(kind) { TowerShape::TriangleDown }
    else if is_dot_slot(kind) { TowerShape::FramedSquare }
    else { TowerShape::Square }
}

// skupinova vez (3. ve frakci: Copypasta, Recycle Bin, Defragmenter, DDoS Swarm, Keyboard) = dvojity obrys
// slow vez = 4. ve frakci (Bait Post, Hourglass, Firewall, Lag Spike, Cooling Fan) = obraceny trojuhelnik
pub fn is_slow_slot(kind: u8) -> bool {
    crate::special::shoots(kind) && (kind - 1) % 6 == 3
}

// DoT vez = 5. ve frakci (Flamewar, Print Queue, Quarantine, Worm, Overheated CPU)
pub fn is_dot_slot(kind: u8) -> bool {
    crate::special::shoots(kind) && (kind - 1) % 6 == 4
}

pub fn double_outline(kind: u8) -> bool {
    crate::special::shoots(kind) && (kind - 1) % 6 == 2
}

#[derive(Resource)]
pub struct ShapeMeshes { pub square: Handle<Mesh>, pub small_square: Handle<Mesh>, pub triangle_down: Handle<Mesh>, pub rhombus: Handle<Mesh>, pub star: Handle<Mesh>, frame: Handle<Mesh>, frame_edge: Handle<Mesh>, outline: Handle<ColorMaterial> }

impl ShapeMeshes {
    pub fn get(&self, s: TowerShape) -> Handle<Mesh> {
        match s { TowerShape::Square => self.square.clone(), TowerShape::FramedSquare => self.small_square.clone(), TowerShape::TriangleDown => self.triangle_down.clone(), TowerShape::Rhombus => self.rhombus.clone(), TowerShape::Star => self.star.clone() }
    }
}

// 5cipa hvezda, spicka nahoru (outer = polomer spicek, inner = polomer vnitrnich rohu)
pub fn star_mesh(outer: f32, inner: f32) -> Mesh {
    let mut pos = vec![[0.0, 0.0, 0.0]];
    for i in 0..10 {
        let r = if i % 2 == 0 { outer } else { inner };
        let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        pos.push([r * a.cos(), r * a.sin(), 0.0]);
    }
    let uv: Vec<[f32; 2]> = pos.iter().map(|p| [0.5 + p[0] / (2.0 * outer), 0.5 - p[1] / (2.0 * outer)]).collect();
    let idx: Vec<u32> = (0..10u32).flat_map(|i| [0, 1 + i, 1 + (i + 1) % 10]).collect();
    let n = pos.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(idx));
    m
}

// ctvercovy ram (mezikruzi): outer / inner = polovina vnejsi / vnitrni strany
pub fn frame_mesh(outer: f32, inner: f32) -> Mesh {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let pos: Vec<[f32; 3]> = [outer, inner].iter().flat_map(|&h| corners.map(|c| [c[0] * h, c[1] * h, 0.0])).collect();
    let uv: Vec<[f32; 2]> = pos.iter().map(|p| [0.5 + p[0] / (2.0 * outer), 0.5 - p[1] / (2.0 * outer)]).collect();
    let idx: Vec<u32> = (0..4u32).flat_map(|i| { let j = (i + 1) % 4; [i, j, 4 + j, i, 4 + j, 4 + i] }).collect();
    let n = pos.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(idx));
    m
}

// velikost tvaru = jako puvodni ctverecek veze (CELL - 6)
pub fn setup_shape_meshes(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let s = CELL - 6.0;
    let h = s / 2.0;
    commands.insert_resource(ShapeMeshes {
        square: meshes.add(Rectangle::new(s * 0.84, s * 0.84)), // o kus mensi, aby se vesel i dvojity obrys
        small_square: meshes.add(Rectangle::new(h * 1.04, h * 1.04)),
        frame: meshes.add(frame_mesh(h - 0.5, h - 4.5)),
        frame_edge: meshes.add(frame_mesh(h + 1.0, h - 6.0)),
        triangle_down: meshes.add(Triangle2d::new(Vec2::new(0.0, -h), Vec2::new(h, h - 2.0), Vec2::new(-h, h - 2.0))),
        rhombus: meshes.add(Rhombus::new(s, s)),
        star: meshes.add(star_mesh(h + 2.0, h * 0.5)),
        outline: materials.add(ColorMaterial::from_color(Color::srgba(0.0, 0.0, 0.0, 0.75))),
    });
}

#[derive(Component)]
pub struct TowerShapeOutline;

// obrys tvaru v jednotkach [-1, 1] (spicka nahoru)
fn shape_polygon(shape: TowerShape) -> Vec<Vec2> {
    match shape {
        TowerShape::Square => square_polygon(0.86),
        TowerShape::FramedSquare => square_polygon(0.56), // ram kolem prida shape_pixels
        TowerShape::TriangleDown => vec![Vec2::new(0.0, -0.95), Vec2::new(1.0, 0.8), Vec2::new(-1.0, 0.8)],
        TowerShape::Rhombus => vec![Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, -1.0), Vec2::new(-1.0, 0.0)],
        TowerShape::Star => (0..10).map(|i| {
            let r = if i % 2 == 0 { 1.0 } else { 0.48 };
            let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            Vec2::new(r * a.cos(), r * a.sin())
        }).collect(),
    }
}

fn square_polygon(h: f32) -> Vec<Vec2> {
    vec![Vec2::new(-h, h), Vec2::new(h, h), Vec2::new(h, -h), Vec2::new(-h, -h)]
}

fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x { c = !c; }
    }
    c
}

fn edge_dist(poly: &[Vec2], p: Vec2) -> f32 {
    let n = poly.len();
    (0..n).map(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        (p - (a + (b - a) * t)).length()
    }).fold(f32::MAX, f32::min)
}

// bily tvar s cernym obrysem (u skupinovych dvojitym): RGBA pixely size x size
pub fn shape_pixels(shape: TowerShape, double: bool, size: u32) -> Vec<u8> {
    let poly = shape_polygon(shape);
    let px = 2.0 / size as f32; // jeden pixel v jednotkach tvaru
    let line = 2.5 * px;
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let p = Vec2::new((x as f32 + 0.5) * px - 1.0, 1.0 - (y as f32 + 0.5) * px);
            let d = if inside(&poly, p) {
                edge_dist(&poly, p)
            } else if shape == TowerShape::FramedSquare {
                // ram: pas mezi ctverci o polovine strany 0.70 a 1.0
                let r = p.x.abs().max(p.y.abs());
                if r < 0.70 { continue; }
                (r - 0.70).min(1.0 - r)
            } else {
                continue;
            };
            let black = d < line || (double && d >= 2.0 * line && d < 3.0 * line);
            let v = if black { 0 } else { 255 };
            let alpha = (d / px).clamp(0.0, 1.0); // vyhlazeny okraj
            let i = ((y * size + x) * 4) as usize;
            out[i..i + 4].copy_from_slice(&[v, v, v, (alpha * 255.0) as u8]);
        }
    }
    out
}

// obrazky tvaru pro UI: klic (tvar, dvojity obrys)
#[derive(Resource, Default)]
pub struct ShapeImages(pub HashMap<(u8, bool), Handle<Image>>);

impl ShapeImages {
    pub fn for_kind(&self, kind: u8) -> Handle<Image> {
        self.0.get(&(tower_shape(kind) as u8, double_outline(kind))).cloned().unwrap_or_default()
    }
}

pub fn setup_shape_images(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const SIZE: u32 = 64;
    let mut map = HashMap::new();
    for shape in [TowerShape::Square, TowerShape::FramedSquare, TowerShape::TriangleDown, TowerShape::Rhombus, TowerShape::Star] {
        for double in [false, true] {
            let img = Image::new(Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 }, TextureDimension::D2, shape_pixels(shape, double, SIZE), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
            map.insert((shape as u8, double), images.add(img));
        }
    }
    commands.insert_resource(ShapeImages(map));
}

// tvar veze jako UI ikona (obarvena barvou veze) se zkratkou uprostred
pub fn spawn_shape_icon(p: &mut ChildBuilder, images: &ShapeImages, kind: u8, size: f32, extra: impl Bundle) {
    let def = get_tower_def(kind, 1);
    let c = def.color.to_srgba();
    let text = if c.red + c.green + c.blue < 1.0 { Color::WHITE } else { Color::BLACK };
    // zkratka do siroke casti trojuhelniku
    let text_bottom = if tower_shape(kind) == TowerShape::TriangleDown { size * 0.18 } else { 0.0 };
    p.spawn((
        ImageNode { image: images.for_kind(kind), color: def.color, ..default() },
        Node { width: Val::Px(size), height: Val::Px(size), justify_content: JustifyContent::Center, align_items: AlignItems::Center, padding: UiRect { bottom: Val::Px(text_bottom), ..default() }, ..default() },
        extra,
    )).with_children(|sq| {
        sq.spawn((Text::new(crate::constants::tower_tag(kind)), TextFont { font_size: (size * 0.27).clamp(8.0, 11.0), ..default() }, TextColor(text)));
    });
}

// nova vez (i po upgradu, vez se respawnuje): ctverecek -> tvar podle role, cerny obrys za nim
pub fn tower_shape_system(
    mut commands: Commands,
    shapes: Option<Res<ShapeMeshes>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut cache: Local<HashMap<u8, Handle<ColorMaterial>>>,
    mut plate_cache: Local<HashMap<u8, Handle<ColorMaterial>>>,
    q: Query<(Entity, &Tower), Added<Tower>>,
) {
    let Some(shapes) = shapes else { return; };
    for (e, tower) in q.iter() {
        let kind = tower.kind;
        let mesh = shapes.get(tower_shape(kind));
        let double = double_outline(kind);
        if crate::fx::shader_tower(kind) {
            // shader kresli vez sam; podlozka v barve frakce ukaze tvar (kosoctverec)
            let col = get_tower_def(kind, 1).color.with_alpha(0.55);
            let mat = plate_cache.entry(kind).or_insert_with(|| materials.add(ColorMaterial::from_color(col))).clone();
            let outline = shapes.outline.clone();
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(mat), Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1.15)), TowerShapeOutline));
                if double { p.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(outline), Transform::from_xyz(0.0, 0.0, -0.6).with_scale(Vec3::splat(1.27)), TowerShapeOutline)); }
            });
            continue;
        }
        let col = get_tower_def(kind, 1).color;
        let mat = cache.entry(kind).or_insert_with(|| materials.add(ColorMaterial::from_color(col))).clone();
        let outline = shapes.outline.clone();
        if tower_shape(kind) == TowerShape::FramedSquare {
            // ctvercovy ram kolem mensiho ctverce, mezi nimi je videt pole
            let (frame, edge) = (shapes.frame.clone(), shapes.frame_edge.clone());
            let (frame_mat, edge_mat) = (mat.clone(), outline.clone());
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh2d(edge), MeshMaterial2d(edge_mat), Transform::from_xyz(0.0, 0.0, -0.2), TowerShapeOutline));
                p.spawn((Mesh2d(frame), MeshMaterial2d(frame_mat), Transform::from_xyz(0.0, 0.0, -0.15), TowerShapeOutline));
            });
        }
        commands.entity(e).remove::<Sprite>().insert((Mesh2d(mesh.clone()), MeshMaterial2d(mat.clone()))).with_children(|p| {
            // obrys: cerna / (u skupinovych) barva veze / cerna - vrstvy za sebou, kazda o kus vetsi
            let layers: &[(f32, bool)] = if double { &[(1.10, true), (1.20, false), (1.30, true)] } else { &[(1.14, true)] };
            for (i, &(scale, black)) in layers.iter().enumerate() {
                let m = if black { outline.clone() } else { mat.clone() };
                p.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(m), Transform::from_xyz(0.0, 0.0, -0.1 * (i + 1) as f32).with_scale(Vec3::splat(scale)), TowerShapeOutline));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_towers_are_squares_dot_framed_slow_triangles_support_rhombi_and_specials_stars() {
        for kind in 1..=30u8 {
            let want = match kind % 6 { 0 => TowerShape::Rhombus, 4 => TowerShape::TriangleDown, 5 => TowerShape::FramedSquare, _ => TowerShape::Square };
            assert_eq!(tower_shape(kind), want, "vez {}", kind);
        }
        for kind in 31..=35u8 { assert_eq!(tower_shape(kind), TowerShape::Star); }
    }

    #[test]
    fn group_towers_have_a_double_outline() {
        let doubles: Vec<u8> = (1..=35u8).filter(|&k| double_outline(k)).collect();
        assert_eq!(doubles, vec![3, 9, 15, 21, 27]);
        // dvojity obrys = uvnitr tvaru je i druhy cerny prouzek
        let single = shape_pixels(TowerShape::Rhombus, false, 64);
        let double = shape_pixels(TowerShape::Rhombus, true, 64);
        let black = |px: &[u8]| px.chunks(4).filter(|c| c[3] > 200 && c[0] == 0).count();
        assert!(black(&double) > black(&single) * 3 / 2);
    }

    #[test]
    fn dot_icon_has_a_gap_between_the_small_square_and_its_frame() {
        let px = shape_pixels(TowerShape::FramedSquare, false, 64);
        let alpha = |x: usize| px[(32 * 64 + x) * 4 + 3];
        assert!(alpha(32) > 200); // stred
        assert_eq!(alpha(11), 0); // mezera
        assert!(alpha(4) > 200);  // ram
    }

    #[test]
    fn star_mesh_has_ten_points_around_a_center() {
        let m = star_mesh(20.0, 10.0);
        assert_eq!(m.count_vertices(), 11);
        assert_eq!(m.indices().map(|i| i.len()), Some(30));
    }
}
