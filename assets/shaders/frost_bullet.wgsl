// Strela Loading: 99% - ledovy rampouch s mrazivou mlhou a jiskrickami.
// Kresli se na ctverec (UV 0..1), hrot miri doprava (+x), natoceni dava Transform.
// Mimo kresbu je strela pruhledna.
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct FrostParams {
    time: vec4<f32>, // x = cas ve sekundach
}
@group(2) @binding(0) var<uniform> params: FrostParams;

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

fn fbm2(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(fbm(p), fbm(p + vec2<f32>(2.4, 6.1)));
}

// ostry asymetricky rampouch mirici doprava (+x)
fn sd_icicle(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    let sx = select(0.25, 0.55, p.x > 0.0); // predni spicka je ostra, zadni cast kratsi
    let sy = 0.16;
    p.y = abs(p.y);
    return (p.x * sy + p.y * sx - sx * sy) / length(vec2<f32>(sx, sy));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = params.time.x;
    let uv = in.uv * 2.0 - 1.0;

    // pozice hrotu strely (miri doprava)
    let p = uv - vec2<f32>(0.25, 0.0);

    // proudeni ledove mlhy dozadu (doleva)
    let flow_uv = p * vec2<f32>(1.2, 2.8) - vec2<f32>(t * 4.0, 0.0);
    let q = fbm2(flow_uv);
    let r = fbm2(flow_uv + 2.5 * q - vec2<f32>(t * 2.5, 0.0));
    let warp = fbm(flow_uv + 2.5 * r);

    // 1. mraziva mlha za strelou (chvost)
    var mist_pos = p + vec2<f32>(0.25, 0.0);
    if (mist_pos.x < 0.0) {
        mist_pos.x = mist_pos.x * 0.4;
        mist_pos.y = mist_pos.y * (1.0 + abs(mist_pos.x) * 1.4);
    }
    let mist_dist = length(mist_pos) + warp * 0.22;
    let mist = smoothstep(0.55, 0.05, mist_dist);

    // 2. samotny pevny ledovy krystal (rampouch)
    let shard_dist = sd_icicle(p) + warp * 0.025; // jemne zubate ledove hrany

    var col = vec3<f32>(0.0); // pozadi je pruhledne (alpha se pocita na konci)

    // mraziva mlha
    let mist_col = mix(vec3<f32>(0.05, 0.35, 0.7), vec3<f32>(0.5, 0.9, 1.0), smoothstep(-0.3, 0.5, warp));
    col = col + mist_col * mist * 0.9;

    // pevny ledovy krystal
    if (shard_dist < 0.0) {
        // vnitrni struktura ledu + svetle lomy svetla
        var ice_body = mix(vec3<f32>(0.2, 0.75, 0.98), vec3<f32>(0.95, 0.99, 1.0), smoothstep(-0.2, 0.4, warp));
        // horni polovina chyta vic svetla (3D efekt brouseneho ledu)
        if (p.y > 0.0) {
            ice_body = ice_body + vec3<f32>(0.15);
        } else {
            ice_body = ice_body - vec3<f32>(0.1);
        }
        // ostry bily okraj
        ice_body = mix(ice_body, vec3<f32>(1.0), smoothstep(-0.025, 0.0, shard_dist));
        col = ice_body;
    }

    // drobne odletujici ledove jiskricky / snehove vlocky v chvostu
    let flakes = smoothstep(0.65, 0.75, warp) * smoothstep(0.85, 0.15, mist_dist);
    col = col + vec3<f32>(0.85, 0.97, 1.0) * flakes * 1.6;

    let a = clamp(max(max(col.r, col.g), col.b) * 2.5, 0.0, 1.0);
    return vec4<f32>(col, a);
}
