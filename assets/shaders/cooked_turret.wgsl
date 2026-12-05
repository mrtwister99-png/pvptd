// Cooked: pretlacena dvouhlavnova vez, prehrate hlavne, para a varovne pruhy.
// Kresli se na ctverec (UV 0..1), cas jde z uniformu.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct CookedParams {
    time: vec4<f32>, // x = cas (s), y = uhel mireni, z = s od posledniho vystrelu, w = pocet vystrelu + nabiti 0..1
}
@group(2) @binding(0) var<uniform> params: CookedParams;

fn hash2(p: vec2<f32>) -> f32 {
    return -1.0 + 2.0 * fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash2(i + vec2<f32>(0.0, 0.0)), hash2(i + vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var f = 0.0;
    f = f + 0.5000 * noise2(p);
    p = mat2x2<f32>(0.80, 0.60, -0.60, 0.80) * p * 2.02;
    f = f + 0.2500 * noise2(p);
    p = mat2x2<f32>(0.80, 0.60, -0.60, 0.80) * p * 2.03;
    f = f + 0.1250 * noise2(p);
    return f / 0.875;
}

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
    // UV v Bevy roste dolu, svet nahoru: Y se otoci, jinak hlava miri zrcadlove
    let uv = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);

    // ohraniceni na ctvercove policko
    let tile_mask = sd_box(uv, vec2<f32>(0.95));
    if (tile_mask > 0.0) {
        return vec4<f32>(0.02, 0.01, 0.01, 1.0);
    }

    // --- rychla kadence a stridani hlavni ---
    // jen pri skutecnem vystrelu; hlavne se stridaji podle sudeho/licheho vystrelu
    let since = params.time.z;
    let kick = exp(-since * 45.0);
    let left = (floor(params.time.w) % 2.0) < 0.5;
    let shot_l = select(0.0, kick, left);
    let shot_r = select(kick, 0.0, left);
    let any_shot = max(shot_l, shot_r);

    // mikrootresy cele veze pri kazde tvrde rane
    let shake = vec2<f32>(sin(t * 110.0), cos(t * 95.0)) * any_shot * 0.018;
    let p = uv + shake;

    // hlava miri na creep (uhel z uniformu), pri rane se otrese
    let angle = params.time.y + sin(t * 23.0) * 0.02 * any_shot;

    // 1. masivni prumyslova zakladna
    let base_dist = sd_box(p, vec2<f32>(0.74)) - 0.06;

    // 2. otocna tezka vez
    let p_turret = rot(angle) * p;

    // leva (horni) a prava (dolni) tezka hlaven se zpetnym razem
    let p_bar_l = p_turret - vec2<f32>(0.46 - shot_l * 0.14, 0.19);
    let p_bar_r = p_turret - vec2<f32>(0.46 - shot_r * 0.14, -0.19);
    var bar_l = sd_box(p_bar_l, vec2<f32>(0.32, 0.085)) - 0.015;
    var bar_r = sd_box(p_bar_r, vec2<f32>(0.32, 0.085)) - 0.015;
    // ustove brzdy na koncich hlavni
    bar_l = min(bar_l, sd_box(p_bar_l - vec2<f32>(0.28, 0.0), vec2<f32>(0.05, 0.11)));
    bar_r = min(bar_r, sd_box(p_bar_r - vec2<f32>(0.28, 0.0), vec2<f32>(0.05, 0.11)));
    let barrels = min(bar_l, bar_r);

    // pancerova kabina veze (hranaty bunkr)
    let cabin = sd_box(p_turret + vec2<f32>(0.05, 0.0), vec2<f32>(0.44, 0.42)) - 0.05;
    let turret_shape = min(cabin, barrels);

    // textura opaleneho kovu
    let metal_noise = fbm(p_turret * 8.0);

    // --- podlaha policka ---
    var col = vec3<f32>(0.08, 0.07, 0.07);
    col = col + vec3<f32>(0.02) * step(0.92, fract(p.x * 4.0)) + vec3<f32>(0.02) * step(0.92, fract(p.y * 4.0));

    // stin pod vezi
    col = col * (1.0 - smoothstep(0.14, -0.05, min(base_dist, turret_shape - 0.03)) * 0.65);

    // zakladna s cerno-zlutym varovnym pruhovanim
    if (base_dist < 0.0) {
        col = vec3<f32>(0.22, 0.21, 0.24) * (0.85 + 0.3 * metal_noise);
        if (base_dist > -0.08) {
            let hazard = step(0.5, fract((p.x + p.y) * 9.0));
            col = mix(vec3<f32>(0.12), vec3<f32>(0.95, 0.65, 0.05), hazard);
        }
        col = col + vec3<f32>(0.35) * smoothstep(-0.02, 0.0, base_dist);
    }

    // 3. para / horky vzduch z bocnich vyfuku ("cooked" efekt)
    let p_steam = vec2<f32>(p_turret.x + 0.1, abs(p_turret.y) - 0.45);
    if (p_steam.y > 0.0 && abs(p_steam.x) < 0.35) {
        let steam_flow = fbm(vec2<f32>(p_steam.x * 6.0, p_steam.y * 5.0 - t * 6.0));
        let steam_mask = smoothstep(0.45, 0.0, p_steam.y) * smoothstep(0.35, 0.1, abs(p_steam.x));
        col = col + vec3<f32>(0.9, 0.85, 0.8) * steam_flow * steam_mask * 0.55;
    }

    // hlavne rozzhavene do cervena/oranzova od prehrati
    if (barrels < 0.0) {
        let gun_metal = vec3<f32>(0.34, 0.32, 0.34) * (0.8 + 0.4 * metal_noise);
        let heat = smoothstep(0.25, 0.78, p_turret.x);
        let cooked_glow = mix(vec3<f32>(0.8, 0.1, 0.0), vec3<f32>(1.0, 0.75, 0.1), heat * heat);
        col = mix(gun_metal, cooked_glow, heat * 0.85);
    }

    // pancerova kabina
    if (cabin < 0.0) {
        col = vec3<f32>(0.38, 0.36, 0.39) * (0.85 + 0.3 * metal_noise);

        // rozzhavene chladici zebrovani na strese veze (pulzuje s vystrely)
        let p_vents = p_turret + vec2<f32>(0.12, 0.0);
        if (abs(p_vents.x) < 0.22 && abs(p_vents.y) < 0.26) {
            let grills = step(0.45, fract(p_vents.x * 16.0));
            let vent_heat = mix(vec3<f32>(0.7, 0.1, 0.0), vec3<f32>(1.0, 0.8, 0.2), any_shot);
            col = mix(vec3<f32>(0.08), vent_heat * 1.4, grills);
        }
        // kovove lemovani kabiny
        col = col + vec3<f32>(0.45, 0.42, 0.4) * smoothstep(-0.025, 0.0, cabin);
    }

    // 4. ostre zablesky z hlavni (muzzle flash)
    let p_flash_l = p_turret - vec2<f32>(0.82, 0.19);
    let p_flash_r = p_turret - vec2<f32>(0.82, -0.19);
    let flash_cone_l = max(abs(p_flash_l.y) - p_flash_l.x * 0.45, p_flash_l.x - 0.38);
    let flash_cone_r = max(abs(p_flash_r.y) - p_flash_r.x * 0.45, p_flash_r.x - 0.38);

    if (p_flash_l.x > 0.0 && flash_cone_l < 0.0) {
        col = col + vec3<f32>(1.0, 0.85, 0.3) * shot_l * 2.2;
    }
    if (p_flash_r.x > 0.0 && flash_cone_r < 0.0) {
        col = col + vec3<f32>(1.0, 0.85, 0.3) * shot_r * 2.2;
    }

    // ramecek ctverce (zhne oranzove pri strelbe)
    let border = mix(vec3<f32>(0.32, 0.24, 0.16), vec3<f32>(1.0, 0.5, 0.1), any_shot);
    col = mix(col, border, smoothstep(-0.02, 0.0, tile_mask));

    return vec4<f32>(col, 1.0);
}
