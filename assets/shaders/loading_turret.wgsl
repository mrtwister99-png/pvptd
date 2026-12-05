// Loading: 99%: zamrzla vez s ukazatelem nacitani, ktery se nikdy nedokonci.
// Kresli se na ctverec (UV 0..1), cas a uhel mireni jdou z uniformu.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct LoadingParams {
    time: vec4<f32>, // x = cas ve sekundach, y = uhel mireni hlavy veze
}
@group(2) @binding(0) var<uniform> params: LoadingParams;

fn rot(a: f32) -> mat2x2<f32> {
    let s = sin(a);
    let c = cos(a);
    return mat2x2<f32>(c, -s, s, c);
}

fn sd_box(p: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = abs(p) - b;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    let aim = params.time.y;
    // UV v Bevy roste dolu, svet nahoru: Y se otoci, jinak hlava miri zrcadlove
    let uv = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);

    // ohraniceni na ctvercove policko
    let tile_mask = sd_box(uv, vec2<f32>(0.95));
    if (tile_mask > 0.0) {
        return vec4<f32>(0.02, 0.03, 0.05, 1.0);
    }

    // 1. zmrzla podlaha policka (ledova mrizka)
    var col = vec3<f32>(0.09, 0.14, 0.20);
    col = col + vec3<f32>(0.02) * step(0.93, fract(uv.x * 4.0)) + vec3<f32>(0.02) * step(0.93, fract(uv.y * 4.0));

    // 2. ledova zakladna s primrzlym sněhem
    let base_dist = sd_box(uv, vec2<f32>(0.70)) - 0.02;
    let rim = 1.0 - smoothstep(-0.10, 0.0, base_dist);
    if (base_dist < 0.0) {
        col = mix(vec3<f32>(0.44, 0.58, 0.72), vec3<f32>(0.20, 0.29, 0.38), rim);
        let snow = step(0.72, fract((uv.x + uv.y) * 7.0 + 0.2));
        col = col + vec3<f32>(0.35, 0.45, 0.55) * snow * rim * 0.6;
    }

    // 3. ukazatel nacitani 99 %: skoro plny, posledni kousek blika a nikdy nedobehne
    let bar_y = abs(uv.y + 0.60) - 0.055;
    let bar_x = abs(uv.x) - 0.52;
    let bar = max(bar_y, bar_x);
    if (bar < 0.0) {
        col = vec3<f32>(0.06, 0.09, 0.13);
        let fill_edge = -0.48 + 0.96 * 0.99;
        if (uv.x < fill_edge) {
            let stripe = step(0.5, fract(uv.x * 6.0 - t * 0.6));
            col = mix(vec3<f32>(0.10, 0.65, 0.95), vec3<f32>(0.45, 0.95, 1.0), stripe);
        } else {
            // zbyvajici 1 % pulzuje cervene
            col = vec3<f32>(1.0, 0.28, 0.22) * (0.55 + 0.45 * sin(t * 9.0));
        }
        col = mix(col, vec3<f32>(0.60, 0.80, 0.92), smoothstep(-0.02, 0.0, bar) * 0.7);
    }

    // 4. otocna mrazici hlava (hlavy se staci za creepem)
    let shot = exp(-params.time.z * 9.0); // zablesk pri skutecnem vystrelu
    let p = rot(aim) * (uv + vec2<f32>(cos(aim), sin(aim)) * shot * 0.06); // zpetny raz hlavy
    let head = sd_box(p, vec2<f32>(0.32, 0.27)) - 0.03;
    let p_prong = p - vec2<f32>(0.40, 0.0);
    let prong = sd_box(p_prong, vec2<f32>(0.24, 0.07)) - 0.02;
    let tip = sd_box(p_prong - vec2<f32>(0.22, 0.0), vec2<f32>(0.06, 0.04));
    let turret = min(min(head, prong), tip);

    if (turret < 0.0) {
        col = vec3<f32>(0.56, 0.73, 0.86);
        // mrazici hroty: bila ledova krehta
        if (prong < 0.0) {
            let ice = step(0.55, fract(p.x * 9.0 + t * 0.4));
            col = mix(col, vec3<f32>(0.80, 0.94, 1.0), ice * 0.75);
        }
        // svitici jadro
        let core = length(p) - 0.16;
        if (core < 0.0) {
            col = vec3<f32>(0.45, 0.95, 1.0) * (1.0 + 0.35 * sin(t * 4.0) + shot * 1.2);
        }
        col = col + vec3<f32>(0.35, 0.65, 0.85) * smoothstep(-0.03, 0.0, turret) * 0.7;
    }

    // 5. jemny mrazivy opar kolem veze
    let mist = smoothstep(0.55, 0.95, length(uv));
    col = col + vec3<f32>(0.15, 0.40, 0.55) * mist * (0.35 + 0.15 * sin(t * 1.3));

    // mrazivy zablesk na spicce pri vystrelu
    let flash = length(p - vec2<f32>(0.72, 0.0));
    col = col + vec3<f32>(0.6, 0.9, 1.0) * shot * smoothstep(0.28, 0.0, flash) * 1.5;

    // ramecek policka (ledove modry)
    let border = vec3<f32>(0.25, 0.55, 0.75);
    col = mix(col, border, smoothstep(-0.02, 0.0, tile_mask));

    return vec4<f32>(col, 1.0);
}
