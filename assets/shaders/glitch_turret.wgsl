// Glitch Injector: digitalni sum, trhani obrazu, rozkostikovane virus jadro.
// Kresli se na ctverec (UV 0..1) pres Mesh2d; cas jde z uniformu (params.time.x).
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct GlitchParams {
    time: vec4<f32>, // x = cas ve sekundach, y = uhel mireni hlavy veze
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

fn rot(a: f32) -> mat2x2<f32> {
    let s = sin(a);
    let c = cos(a);
    return mat2x2<f32>(c, -s, s, c);
}

fn sd_box(p: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = abs(p) - b;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

fn render_turret(uv_in: vec2<f32>, t: f32, glitch_power: f32, aim: f32) -> vec3<f32> {
    var uv = uv_in;

    // 1. horizontalni trhani obrazu (scanline glitch)
    let slice_y = floor(uv.y * 28.0);
    let slice_rand = hash21(vec2<f32>(slice_y, floor(t * 18.0)));
    if (slice_rand > (0.92 - glitch_power * 0.35)) {
        uv.x = uv.x + (hash11(slice_y + t) - 0.5) * (0.12 + glitch_power * 0.25);
    }

    // mireni (hlava se otaci za creepem) a cyklus vstriku (rychle bodnuti dopredu)
    let angle = aim;
    let fire_cycle = params.time.z * 3.3; // jen pri skutecnem vystrelu
    let inject_thrust = smoothstep(0.0, 0.08, fire_cycle) * exp(-fire_cycle * 5.5);
    let flash = exp(-fire_cycle * 8.0);

    // 2. zakladna (industrialni cerny ram s vyrezy)
    let base_outer = sd_box(uv, vec2<f32>(0.72));
    let base_cut1 = sd_box(uv, vec2<f32>(0.8, 0.22));
    let base_cut2 = sd_box(uv, vec2<f32>(0.22, 0.8));
    let base_dist = max(base_outer, -min(base_cut1, base_cut2));

    // 3. otocna hlava a injekcni hlaven
    let p_turret = rot(angle) * uv;

    // dve bocni kolejnice (vidlice)
    var p_rails = p_turret - vec2<f32>(0.35, 0.0);
    p_rails.y = abs(p_rails.y);
    let rails = sd_box(p_rails - vec2<f32>(0.05, 0.2), vec2<f32>(0.32, 0.045));

    // injekcni jehla (vystreluje dopredu pri vystrelu)
    let p_needle = p_turret - vec2<f32>(0.45 + inject_thrust * 0.35, 0.0);
    let needle_body = sd_box(p_needle, vec2<f32>(0.28, 0.03));
    let needle_tip = abs(p_needle.y) + (p_needle.x - 0.28) * 0.35;
    let needle = max(needle_body, needle_tip - 0.03);

    // telo veze (zkoseny blok)
    let head = max(sd_box(p_turret, vec2<f32>(0.42)), sd_box(rot(0.785) * p_turret, vec2<f32>(0.46)));
    let turret_shape = min(min(head, rails), needle);

    // --- barvy a digitalni sum ---
    var col = vec3<f32>(0.03, 0.03, 0.05);

    // binarni mrizka na podlaze (blikajici pixely)
    let grid_id = floor(uv * 16.0);
    let cell_noise = hash21(grid_id + floor(t * 8.0));
    if (cell_noise > 0.94) {
        col = col + vec3<f32>(0.0, 0.35, 0.4) * 0.5;
    }
    col = col + vec3<f32>(0.025) * step(0.92, fract(uv.x * 8.0));
    col = col + vec3<f32>(0.025) * step(0.92, fract(uv.y * 8.0));

    // zakladna veze
    if (base_dist < 0.0) {
        col = vec3<f32>(0.11, 0.12, 0.15);
        let stripes = step(0.5, fract((uv.x + uv.y) * 10.0));
        col = col + vec3<f32>(0.15, 0.02, 0.12) * stripes;
        col = col + vec3<f32>(0.0, 0.8, 0.9) * smoothstep(-0.02, 0.0, base_dist) * 0.6;
    }

    // otocna hlava a jehla
    if (turret_shape < 0.0) {
        col = vec3<f32>(0.16, 0.17, 0.22);
        col = col + vec3<f32>(0.9, 0.1, 0.6) * smoothstep(-0.02, 0.0, turret_shape);
        if (needle < 0.0) {
            col = mix(vec3<f32>(0.0, 0.85, 1.0), vec3<f32>(1.0), flash);
        }
    }

    // 4. nestabilni glitch jadro (rozkostikovany virus uprostred)
    let core_dist = length(p_turret) - 0.25;
    if (core_dist < 0.0) {
        let block_uv = floor(p_turret * 22.0);
        let virus = hash21(block_uv + floor(t * 24.0));
        var glitch_col = vec3<f32>(0.05);
        if (virus > 0.65) {
            glitch_col = vec3<f32>(0.0, 1.0, 0.85);
        } else if (virus > 0.35) {
            glitch_col = vec3<f32>(1.0, 0.05, 0.55);
        } else if (virus > 0.25) {
            glitch_col = vec3<f32>(1.0);
        }
        col = glitch_col * (1.1 + flash);
    }

    // zare kolem jadra
    col = col + vec3<f32>(0.6, 0.05, 0.8) * (0.015 / (0.04 + max(0.0, core_dist))) * (0.5 + flash);

    return col;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    // UV v Bevy roste dolu, svet nahoru: Y se otoci, jinak hlava miri zrcadlove
    let uv = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);

    // ohraniceni na ctvercove policko
    let tile_mask = sd_box(uv, vec2<f32>(0.95));
    if (tile_mask > 0.0) {
        return vec4<f32>(0.01, 0.01, 0.02, 1.0);
    }

    // nahodne pulzy nestability veze (kazdou chvili se "sekne")
    let burst = step(0.82, hash11(floor(t * 4.5)));
    let fire_pulse = exp(-params.time.z * 26.0);
    let glitch_power = max(burst * 0.7, fire_pulse);

    // 5. chromaticka aberace (rozpad na R, G, B kanaly)
    let rgb_shift = vec2<f32>(0.012 + glitch_power * 0.045, 0.0);
    let r = render_turret(uv + rgb_shift, t, glitch_power, params.time.y).r;
    let g = render_turret(uv, t, glitch_power, params.time.y).g;
    let b = render_turret(uv - rgb_shift, t, glitch_power, params.time.y).b;
    var col = vec3<f32>(r, g, b);

    // jemne CRT scanlines
    col = col * (0.9 + 0.1 * sin(in.position.y * 1.5));

    // ramecek ctverce (obcas problikne)
    let border_col = mix(vec3<f32>(0.0, 0.8, 0.9), vec3<f32>(1.0, 0.1, 0.6), glitch_power);
    col = mix(col, border_col, smoothstep(-0.02, 0.0, tile_mask));

    return vec4<f32>(col, 1.0);
}
