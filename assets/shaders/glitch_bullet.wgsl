// Strela Glitch Injectoru: datovy hrot s pixelovym chvostem a RGB rozkladem.
// Kresli se na ctverec 1x1 (UV 0..1), hrot miri doprava (+x), natoceni dava Transform.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct GlitchParams {
    time: vec4<f32>, // x = cas ve sekundach
}
@group(2) @binding(0) var<uniform> params: GlitchParams;

fn hash11(p_in: f32) -> f32 {
    var p = fract(p_in * 0.1031);
    p = p * (p + 33.33);
    p = p * (p + p);
    return fract(p);
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn render_projectile(uv_in: vec2<f32>, t: f32) -> vec3<f32> {
    var uv = uv_in;

    // horizontalni roztrzeni strely
    let slice = floor(uv.y * 32.0);
    if (hash21(vec2<f32>(slice, floor(t * 25.0))) > 0.85) {
        uv.x = uv.x + (hash11(slice + t) - 0.5) * 0.18;
    }

    let p = uv - vec2<f32>(0.28, 0.0);

    // 1. hlavni datovy hrot (ostry sip miri doprava)
    let tip = abs(p.y) + (p.x - 0.35) * 0.45;
    let back = -p.x - 0.25;
    let arrow_dist = max(tip, back);

    // pozadi je pruhledne (alpha se pocita na konci)
    var col = vec3<f32>(0.0);

    // 2. digitalni chvost z rozbitych pixelu (data trail)
    let trail_uv = p + vec2<f32>(t * 3.5, 0.0);
    let cell_id = floor(trail_uv * 18.0);
    let rnd = hash21(cell_id);

    let trail_mask = smoothstep(0.25, -0.1, p.x) * smoothstep(-1.1, -0.1, p.x);
    let width_mask = smoothstep(0.38, 0.02, abs(p.y));

    if (rnd < trail_mask * width_mask * 0.85) {
        if (rnd > 0.35) {
            col = col + vec3<f32>(0.0, 0.95, 1.0);       // azurovy datovy blok
        } else if (rnd > 0.15) {
            col = col + vec3<f32>(1.0, 0.05, 0.55);      // purpurovy error blok
        } else {
            col = col + vec3<f32>(1.0);                  // bily bit
        }
    }

    // 3. samotny hrot strely
    if (arrow_dist < 0.0) {
        // vnitrek sipu ma rychle blikajici carovy kod
        let barcode = step(0.4, hash11(floor(p.x * 30.0 + t * 30.0)));
        col = mix(vec3<f32>(0.0, 0.8, 1.0), vec3<f32>(1.0), barcode);
        // ostry purpurovy okraj
        col = mix(col, vec3<f32>(1.0, 0.1, 0.6), smoothstep(-0.03, 0.0, arrow_dist));
    }

    // energeticka aura kolem spicky
    let glow = 0.015 / (0.03 + max(0.0, arrow_dist));
    col = col + vec3<f32>(0.2, 0.8, 1.0) * glow * 0.6;

    return col;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    let uv = in.uv * 2.0 - 1.0;

    // silny RGB rozklad kolem letici strely
    let shift = 0.025 + 0.015 * sin(t * 40.0);
    let r = render_projectile(uv + vec2<f32>(shift, 0.0), t).r;
    let g = render_projectile(uv, t).g;
    let b = render_projectile(uv - vec2<f32>(shift, 0.0), t).b;
    let col = vec3<f32>(r, g, b);

    // mimo kresbu je strela pruhledna, at je videt mapa
    let a = clamp(max(max(col.r, col.g), col.b) * 2.5, 0.0, 1.0);
    return vec4<f32>(col, a);
}
