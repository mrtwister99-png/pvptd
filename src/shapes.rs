// TVARY VEZI: podpurne (power-up) veze = trojuhelnik, veze co davaji damage = kosoctverec,
// Special budovy (symboly pod cilem) = hvezda. Barva zustava podle frakce (tower_def::faction_shade).
// Shaderove veze maji vlastni vzhled, dostanou pod sebe jen kosoctvercovou podlozku v barve frakce.
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::collections::HashMap;
use crate::components::Tower;
use crate::constants::CELL;
use crate::tower_def::get_tower_def;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TowerShape { Triangle, Rhombus, Star }

pub fn tower_shape(kind: u8) -> TowerShape {
    if crate::constants::is_special_tower(kind) { TowerShape::Star }
    else if crate::special::is_support(kind) { TowerShape::Triangle }
    else { TowerShape::Rhombus }
}

#[derive(Resource)]
pub struct ShapeMeshes { pub triangle: Handle<Mesh>, pub rhombus: Handle<Mesh>, pub star: Handle<Mesh>, outline: Handle<ColorMaterial> }

impl ShapeMeshes {
    pub fn get(&self, s: TowerShape) -> Handle<Mesh> {
        match s { TowerShape::Triangle => self.triangle.clone(), TowerShape::Rhombus => self.rhombus.clone(), TowerShape::Star => self.star.clone() }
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

// velikost tvaru = jako puvodni ctverecek veze (CELL - 6)
pub fn setup_shape_meshes(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let s = CELL - 6.0;
    let h = s / 2.0;
    commands.insert_resource(ShapeMeshes {
        triangle: meshes.add(Triangle2d::new(Vec2::new(0.0, h), Vec2::new(-h, -h + 2.0), Vec2::new(h, -h + 2.0))),
        rhombus: meshes.add(Rhombus::new(s, s)),
        star: meshes.add(star_mesh(h + 2.0, h * 0.5)),
        outline: materials.add(ColorMaterial::from_color(Color::srgba(0.0, 0.0, 0.0, 0.75))),
    });
}

#[derive(Component)]
pub struct TowerShapeOutline;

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
        if crate::fx::shader_tower(kind) {
            // shader kresli vez sam; podlozka v barve frakce ukaze tvar (kosoctverec)
            let col = get_tower_def(kind, 1).color.with_alpha(0.55);
            let mat = plate_cache.entry(kind).or_insert_with(|| materials.add(ColorMaterial::from_color(col))).clone();
            commands.entity(e).with_children(|p| {
                p.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(mat), Transform::from_xyz(0.0, 0.0, -0.5).with_scale(Vec3::splat(1.15)), TowerShapeOutline));
            });
            continue;
        }
        let col = get_tower_def(kind, 1).color;
        let mat = cache.entry(kind).or_insert_with(|| materials.add(ColorMaterial::from_color(col))).clone();
        commands.entity(e).remove::<Sprite>().insert((Mesh2d(mesh.clone()), MeshMaterial2d(mat))).with_children(|p| {
            p.spawn((Mesh2d(mesh), MeshMaterial2d(shapes.outline.clone()), Transform::from_xyz(0.0, 0.0, -0.1).with_scale(Vec3::splat(1.14)), TowerShapeOutline));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_towers_are_triangles_damage_towers_rhombi_and_specials_stars() {
        for kind in 1..=30u8 {
            let want = if kind % 6 == 0 { TowerShape::Triangle } else { TowerShape::Rhombus };
            assert_eq!(tower_shape(kind), want, "vez {}", kind);
        }
        for kind in 31..=35u8 { assert_eq!(tower_shape(kind), TowerShape::Star); }
    }

    #[test]
    fn star_mesh_has_ten_points_around_a_center() {
        let m = star_mesh(20.0, 10.0);
        assert_eq!(m.count_vertices(), 11);
        assert_eq!(m.indices().map(|i| i.len()), Some(30));
    }
}
