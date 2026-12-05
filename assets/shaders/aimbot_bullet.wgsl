// Strela veze Aimbot.exe: zlata prurazna kulka s dlouhou stopou a sonic ringem.
// Kresli se na ctverec (UV 0..1), hrot miri doprava (+x), natoceni dava Transform.
// Mimo kresbu je strela pruhledna.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct AimbotBulletParams {
    time: vec4<f32>, // x = cas ve sekundach
}
@group(2) @binding(0) var<uniform> params: AimbotBulletParams;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    let uv = in.uv * 2.0 - 1.0;
    let p = uv - vec2<f32>(0.35, 0.0);

    var col = vec3<f32>(0.0); // pozadi je pruhledne (alpha se pocita na konci)

    // 1. dlouha ostra stopa (tracer wake)
    if (p.x < 0.1 && p.x > -1.3) {
        let length_fade = smoothstep(-1.3, 0.1, p.x);
        let width = smoothstep(0.065 * length_fade, 0.0, abs(p.y));
        let trail_col = mix(vec3<f32>(0.9, 0.15, 0.1), vec3<f32>(1.0, 0.85, 0.2), length_fade);
        col = col + trail_col * width * 1.4;
    }

    // 2. prurazna zlata kulka (ostra jehla)
    let needle = abs(p.y) + max(0.0, p.x - 0.15) * 0.25 + max(0.0, -p.x - 0.2) * 0.15;
    if (needle < 0.045) {
        col = vec3<f32>(1.0, 0.98, 0.85); // oslnive bilo-zlate jadro
    }

    // 3. kruhovy prstenec pri pruletu vzduchem (sonic ring)
    let ring = abs(length((p - vec2<f32>(0.05, 0.0)) * vec2<f32>(2.2, 1.0)) - 0.18);
    col = col + vec3<f32>(1.0, 0.75, 0.15) * smoothstep(0.025, 0.0, ring) * 0.9;

    // ostra zlata aura
    let glow = 0.01 / (0.015 + max(0.0, needle - 0.04));
    col = col + vec3<f32>(1.0, 0.65, 0.1) * glow * 0.65;

    let a = clamp(max(max(col.r, col.g), col.b) * 2.5, 0.0, 1.0);
    return vec4<f32>(col, a);
}
