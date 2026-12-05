// Strela veze Cooked: rozhavena strela s kouricim chvostem (Cooked efekt).
// Kresli se na ctverec (UV 0..1), hrot miri doprava (+x), natoceni dava Transform.
// Mimo kresbu je strela pruhledna.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct CookedBulletParams {
    time: vec4<f32>, // x = cas ve sekundach
}
@group(2) @binding(0) var<uniform> params: CookedBulletParams;

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    let uv = in.uv * 2.0 - 1.0;
    let p = uv - vec2<f32>(0.30, 0.0);

    var col = vec3<f32>(0.0); // pozadi je pruhledne (alpha se pocita na konci)

    // 1. kour a horky vzduch za strelou
    let smoke_uv = p - vec2<f32>(-t * 2.2, 0.0);
    let smoke_cell = floor(smoke_uv * 16.0);
    let smoke_rnd = hash21(smoke_cell + floor(t * 12.0));
    let smoke_mask = smoothstep(0.30, -0.95, p.x) * smoothstep(0.42, 0.05, abs(p.y));
    if (smoke_rnd < smoke_mask * 0.75) {
        let warm = 0.4 + 0.6 * hash21(smoke_cell);
        col = col + mix(vec3<f32>(0.35, 0.12, 0.05), vec3<f32>(0.55, 0.30, 0.18), warm) * 0.55;
    }

    // 2. rozhavena stopa (horky tracer)
    let trail = smoothstep(0.10, 0.0, abs(p.y)) * smoothstep(0.26, -0.85, p.x) * smoothstep(-1.05, -0.25, p.x);
    col = col + mix(vec3<f32>(0.9, 0.25, 0.0), vec3<f32>(1.0, 0.65, 0.1), clamp(1.0 + p.x, 0.0, 1.0)) * trail * 1.1;

    // 3. samotne jadro strely (bilo-zluty hrot)
    let core = abs(p.y) + max(0.0, p.x - 0.16) * 0.5 + max(0.0, -p.x - 0.14) * 0.35;
    if (core < 0.05) {
        col = mix(vec3<f32>(1.0, 0.85, 0.35), vec3<f32>(1.0, 1.0, 0.92), smoothstep(0.05, 0.0, core));
    }

    // 4. bila zare kolem hrotu
    let glow = 0.012 / (0.02 + max(0.0, core - 0.04));
    col = col + vec3<f32>(1.0, 0.55, 0.12) * glow * 0.55;

    let a = clamp(max(max(col.r, col.g), col.b) * 2.5, 0.0, 1.0);
    return vec4<f32>(col, a);
}
