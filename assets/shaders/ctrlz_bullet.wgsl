// Strela veze Ctrl+Z: tlakovy srpek, jaky tlaci creepy zpatky.
// Kresli se na ctverec (UV 0..1), hrot miri doprava (+x), natoceni dava Transform.
// Mimo kresbu je strela pruhledna.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct CtrlZBulletParams {
    time: vec4<f32>, // x = cas ve sekundach
}
@group(2) @binding(0) var<uniform> params: CtrlZBulletParams;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    let uv = in.uv * 2.0 - 1.0;
    let p = uv - vec2<f32>(0.35, 0.0);

    var col = vec3<f32>(0.0); // pozadi je pruhledne (alpha se pocita na konci)

    // zakriveny tlakovy srpek (miri doprava +x)
    let radius = 0.65;
    let arc_center = p + vec2<f32>(radius, 0.0);
    let dist_from_arc = abs(length(arc_center) - radius);

    // omezeni vysky srpku (zuzuje se ke krajum)
    let height_mask = smoothstep(0.62, 0.15, abs(p.y));
    let forward_mask = smoothstep(-0.35, 0.05, p.x);

    // 1. hlavni tlakova stena
    let thickness = 0.08 * height_mask;
    let wave = smoothstep(thickness, 0.0, dist_from_arc) * height_mask * forward_mask;

    // 2. sekundarni dozvukove vlny za hlavni stenou
    let ripples = sin((length(arc_center) - radius) * 35.0 + t * 20.0);
    var wake = smoothstep(-0.6, 0.0, p.x) * step(p.x, 0.02) * height_mask;
    wake = wake * smoothstep(0.35, 0.0, dist_from_arc) * (0.5 + 0.5 * ripples);

    let shock_col = mix(vec3<f32>(0.15, 0.6, 1.0), vec3<f32>(1.0, 0.85, 0.35), wave);
    col = col + shock_col * (wave * 1.8 + wake * 0.65);

    let a = clamp(max(max(col.r, col.g), col.b) * 2.5, 0.0, 1.0);
    return vec4<f32>(col, a);
}
