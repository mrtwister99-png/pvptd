// Aimbot.exe: takticky strelec s HUD kruhem, laserem a zlatym critical vystrelem.
// Kresli se na ctverec (UV 0..1), cas jde z uniformu.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct AimbotParams {
    time: vec4<f32>, // x = cas ve sekundach, y = uhel mireni hlavy veze
}
@group(2) @binding(0) var<uniform> params: AimbotParams;

const TAU: f32 = 6.2831853;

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

    let tile_mask = sd_box(uv, vec2<f32>(0.95));
    if (tile_mask > 0.0) {
        return vec4<f32>(0.02, 0.02, 0.02, 1.0);
    }

    // cyklus strelby: kazdy 3. vystrel je 3x crit
    let shot_index = floor(params.time.w);
    let fire_cycle = params.time.z * 1.4; // jen pri skutecnem vystrelu
    let is_crit = shot_index > 0.5 && (shot_index % 3.0) < 0.5; // kazdy 3. vystrel = 3x dmg

    let recoil = exp(-fire_cycle * 8.0) * select(0.09, 0.18, is_crit);
    let flash = exp(-fire_cycle * 10.0);

    // presne mireni na cil (uhel z uniformu)
    let angle = params.time.y;

    // 1. zakladna (takticky zkoseny bunkr)
    let base_dist = max(sd_box(uv, vec2<f32>(0.70)), sd_box(rot(0.785) * uv, vec2<f32>(0.78))) - 0.03;

    // 2. otocny strelec / odstrelovaci vez
    let p_turret = rot(angle) * uv;

    // dlouha presna odstrelovaci hlaven s tlumicem
    let p_barrel = p_turret - vec2<f32>(0.45 - recoil, 0.0);
    var barrel = sd_box(p_barrel, vec2<f32>(0.38, 0.055)) - 0.01;
    let suppressor = sd_box(p_barrel - vec2<f32>(0.28, 0.0), vec2<f32>(0.14, 0.075)) - 0.01;
    barrel = min(barrel, suppressor);

    // ramena / takticka vesta operatora (kruhova silueta + helma)
    let shoulders = sd_box(p_turret + vec2<f32>(0.06, 0.0), vec2<f32>(0.26, 0.36)) - 0.12;
    let helmet = length(p_turret + vec2<f32>(0.04, 0.0)) - 0.22;
    let unit_shape = min(min(shoulders, helmet), barrel);

    // --- barvy (spec-ops tmave olivova + laserova cervena / crit zlata) ---
    var col = vec3<f32>(0.06, 0.07, 0.06);
    col = col + vec3<f32>(0.02) * step(0.93, fract(uv.x * 4.0)) + vec3<f32>(0.02) * step(0.93, fract(uv.y * 4.0));

    // takticky zamerovaci HUD kruh kolem vojaka
    let hud_ring = abs(length(uv) - 0.78);
    let hud_ticks = step(0.6, sin(atan2(uv.y, uv.x) * 12.0 + t * select(1.5, 6.0, is_crit)));
    let hud_color = select(vec3<f32>(0.9, 0.15, 0.15), vec3<f32>(1.0, 0.75, 0.1), is_crit);
    col = col + hud_color * smoothstep(0.015, 0.0, hud_ring) * hud_ticks * 0.55;

    // stin
    col = col * (1.0 - smoothstep(0.12, -0.04, min(base_dist, unit_shape - 0.02)) * 0.65);

    // zakladna bunkru
    if (base_dist < 0.0) {
        col = vec3<f32>(0.28, 0.32, 0.28);
        // zlate elitni prýmky (3 prouzky v rohu = 3x crit rank)
        let p_rank = abs(uv);
        if (p_rank.x > 0.42 && p_rank.y > 0.42) {
            let stripes = step(0.45, fract((uv.x + uv.y) * 14.0));
            col = mix(col, vec3<f32>(0.95, 0.75, 0.15), stripes);
        }
        col = col + vec3<f32>(0.3, 0.35, 0.3) * smoothstep(-0.02, 0.0, base_dist);
    }

    // 3. laserovy zamerovac (laser sight)
    if (p_turret.x > 0.35) {
        let laser_beam = smoothstep(0.012 + select(0.0, 0.008, is_crit), 0.0, abs(p_turret.y));
        col = col + hud_color * laser_beam * select(0.8, 1.4, is_crit);
    }

    // vykresleni vojaka a zbrane
    if (unit_shape < 0.0) {
        col = vec3<f32>(0.42, 0.47, 0.42); // takticka zbroj
        // cerna karbonova hlaven
        if (barrel < 0.0) {
            col = vec3<f32>(0.22, 0.24, 0.26);
        }
        // helma a svitici takticky hledacek (visor)
        if (helmet < 0.0) {
            col = vec3<f32>(0.32, 0.37, 0.33);
            let visor = sd_box(p_turret - vec2<f32>(0.11, 0.0), vec2<f32>(0.05, 0.13));
            if (visor < 0.0) {
                col = hud_color * 1.5;
            }
        }
        col = col + vec3<f32>(0.45, 0.5, 0.45) * smoothstep(-0.015, 0.0, unit_shape) * 0.5;
    }

    // zablesk z hlavne (pri 3x critu je obrovsky a zlaty)
    if (flash > 0.05) {
        let p_muzzle = p_turret - vec2<f32>(0.88, 0.0);
        let muzzle_flash = length(p_muzzle * vec2<f32>(0.5, 1.8));
        col = col + hud_color * smoothstep(select(0.18, 0.35, is_crit), 0.0, muzzle_flash) * flash * 2.5;
    }

    // ramecek (pri 3x crit vystrelu zezlatne)
    let border = select(vec3<f32>(0.35, 0.4, 0.35), vec3<f32>(1.0, 0.78, 0.15), is_crit);
    col = mix(col, border, smoothstep(-0.02, 0.0, tile_mask));

    return vec4<f32>(col, 1.0);
}
