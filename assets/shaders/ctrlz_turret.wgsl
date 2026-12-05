// Ctrl+Z: kineticke beranidlo odtlacujici creepy zpatky (kralovska modra + zlata energie).
// Kresli se na ctverec (UV 0..1), cas jde z uniformu.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct CtrlZParams {
    time: vec4<f32>, // x = cas ve sekundach, y = uhel mireni hlavy veze
}
@group(2) @binding(0) var<uniform> params: CtrlZParams;

fn rot(a: f32) -> mat2x2<f32> {
    let s = sin(a);
    let c = cos(a);
    return mat2x2<f32>(c, -s, s, c);
}

fn sd_box(p: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = abs(p) - b;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

// vzor sipek >>> na podlaze a vezi (vizualni signal pro push-back)
fn chevron_pattern(p: vec2<f32>) -> f32 {
    let wave = abs(p.y) * 1.4 - p.x;
    return smoothstep(0.06, 0.02, abs(fract(wave * 3.5) - 0.5) - 0.25);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    // UV v Bevy roste dolu, svet nahoru: Y se otoci, jinak hlava miri zrcadlove
    let uv = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);

    let tile_mask = sd_box(uv, vec2<f32>(0.95));
    if (tile_mask > 0.0) {
        return vec4<f32>(0.01, 0.02, 0.04, 1.0);
    }

    // cyklus nabiieni a silneho uderu (slam) vpred
    // hlava miri na creep (uhel z uniformu)
    let angle = params.time.y;
    // natazeni dozadu podle nabiti na dalsi ranu, bleskovy uder vpred pri skutecnem vystrelu
    let since = params.time.z;
    let charge = smoothstep(0.0, 1.0, fract(params.time.w)) * smoothstep(0.05, 0.25, since);
    let slam = smoothstep(0.0, 0.03, since) * exp(-since * 7.0);
    let wave_progress = since / 0.33;
    let punch_offset = -charge * 0.16 + slam * 0.22;

    // 1. zakladna (tezka kotva proti zpetnemu razu)
    let base_dist = sd_box(uv, vec2<f32>(0.74)) - 0.08;

    // 2. otocne kineticke beranidlo
    let p_turret = rot(angle) * uv;

    // dva bocni hydraulicke pisty
    var p_pistons = p_turret - vec2<f32>(0.15 + punch_offset * 0.5, 0.0);
    p_pistons.y = abs(p_pistons.y);
    let pistons = sd_box(p_pistons - vec2<f32>(0.0, 0.28), vec2<f32>(0.32, 0.06));

    // siroky odrazovy talir / stit vpredu (repulsor plate)
    var p_plate = p_turret - vec2<f32>(0.46 + punch_offset, 0.0);
    // mirne prohnuti talire do oblouku
    p_plate.x = p_plate.x - (p_plate.y * p_plate.y) * 0.35;
    let plate = sd_box(p_plate, vec2<f32>(0.08, 0.44)) - 0.02;

    // zadni reaktor / kondenzator
    let body = sd_box(p_turret + vec2<f32>(0.12, 0.0), vec2<f32>(0.34, 0.36)) - 0.05;
    let turret_shape = min(min(body, pistons), plate);

    // --- barvy (kralovska modra + zlatooranzova kineticka energie) ---
    var col = vec3<f32>(0.05, 0.07, 0.12);
    // jemna mrizka + pulzujici sipky na zemi ve smeru odhozeni
    col = col + vec3<f32>(0.02) * step(0.92, fract(uv.x * 4.0)) + vec3<f32>(0.02) * step(0.92, fract(uv.y * 4.0));
    let floor_arrows = chevron_pattern(p_turret - vec2<f32>(t * 0.4, 0.0)) * smoothstep(0.9, 0.3, length(uv));
    col = col + vec3<f32>(0.1, 0.35, 0.7) * floor_arrows * 0.25;

    // stin
    col = col * (1.0 - smoothstep(0.14, -0.05, min(base_dist, turret_shape - 0.03)) * 0.65);

    // zakladna
    if (base_dist < 0.0) {
        col = vec3<f32>(0.26, 0.33, 0.46);
        // rohove stabilizatory
        if (abs(uv.x) > 0.45 && abs(uv.y) > 0.45) {
            col = vec3<f32>(0.85, 0.55, 0.1) * 0.85; // zlate prumyslove patky
        }
        col = col + vec3<f32>(0.25, 0.55, 0.9) * smoothstep(-0.02, 0.0, base_dist) * 0.6;
    }

    // telo a pisty veze
    if (turret_shape < 0.0) {
        col = vec3<f32>(0.38, 0.46, 0.62);
        // svitici kondenzator uprostred (nabiji se zlate pred uderem)
        let core = sd_box(p_turret + vec2<f32>(0.12, 0.0), vec2<f32>(0.18, 0.2));
        if (core < 0.0) {
            let chev = chevron_pattern(p_turret * 1.5);
            let energy_col = mix(vec3<f32>(0.1, 0.5, 1.0), vec3<f32>(1.0, 0.75, 0.15), charge + slam);
            col = energy_col * (0.6 + 0.6 * chev + slam);
        }
        // predni odrazovy talir sviti pri uderu
        if (plate < 0.0) {
            col = mix(vec3<f32>(0.25, 0.6, 1.0), vec3<f32>(1.0, 0.9, 0.5), slam);
        }
        col = col + vec3<f32>(0.4, 0.7, 1.0) * smoothstep(-0.02, 0.0, turret_shape) * 0.7;
    }

    // 3. expandujici tlakova vlna pri uderu
    if (wave_progress < 1.0) {
        let p_wave = p_turret - vec2<f32>(0.45 + wave_progress * 0.7, 0.0);
        let arc = abs(length(p_wave + vec2<f32>(0.3, 0.0)) - (0.45 + wave_progress * 0.4));
        let wave_mask = smoothstep(0.06, 0.0, arc) * step(0.0, p_wave.x + 0.1) * smoothstep(0.6, 0.2, abs(p_wave.y));
        col = col + vec3<f32>(1.0, 0.8, 0.3) * wave_mask * (1.0 - wave_progress) * 2.0;
    }

    let border = mix(vec3<f32>(0.2, 0.5, 0.9), vec3<f32>(1.0, 0.75, 0.2), slam);
    col = mix(col, border, smoothstep(-0.02, 0.0, tile_mask));

    return vec4<f32>(col, 1.0);
}
