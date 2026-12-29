// SPDX-License-Identifier: GPL-3.0-or-later
// X Lightning: jagged electric cursor trail. WGSL port of x-lightning.slang
// for the Corvnox effects prelude (effect_main + fx/FxData).
//
// The bolt gets forks, afterglow and sparks. Tunables are declared as typed
// `const` values so `.pipeline` vars can replace them by name.
// `color` arrives straight-alpha from the prelude and the return value is
// straight-alpha; the prelude premultiplies on write. Emission raises the
// output alpha so glow/sparks stay visible over translucent backgrounds.

const BOLT_DURATION: f32 = 0.32;
const BOLT_CORE_WIDTH: f32 = 1.0;
const BOLT_GLOW_WIDTH: f32 = 5.0;
const BOLT_JAGGEDNESS: f32 = 0.11;
const BOLT_SEGMENTS: i32 = 12;
const FORK_COUNT: i32 = 4;
const BOLT_INTENSITY: f32 = 0.65;
const AFTERGLOW: f32 = 0.22;
const FLICKER: f32 = 0.04;

const MIN_MOVE_PX: f32 = 0.0;
const MAX_BOLT_LENGTH: f32 = 280.0;

const SPARK_OPACITY: f32 = 0.55;
const MAX_SPARKS: i32 = 18;
const SPARK_LIFETIME: f32 = 0.36;
const SPARK_EMIT: f32 = 0.12;
const SPARK_SPEED: f32 = 5.0;
const SPARK_SPREAD: f32 = 1.0;
const SPARK_SIZE: f32 = 0.09;
const SPARK_DRAG: f32 = 1.1;

const BOLT_CORE_COLOR: vec3<f32> = vec3<f32>(0.75, 0.92, 1.0);
const BOLT_GLOW_COLOR: vec3<f32> = vec3<f32>(0.25, 0.50, 1.0);
const BOLT_ACCENT_COLOR: vec3<f32> = vec3<f32>(0.55, 0.35, 1.0);
const SPARK_COLOR: vec3<f32> = vec3<f32>(0.70, 0.90, 1.0);

const PI: f32 = 3.14159265359;

fn fx_hash11(p_in: f32) -> f32 {
    var p = fract(p_in * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

fn fx_hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += vec3<f32>(dot(p3, vec3<f32>(p3.y, p3.z, p3.x) + vec3<f32>(33.33)));
    return fract((p3.x + p3.y) * p3.z);
}

fn fx_segment_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 0.000001), 0.0, 1.0);
    return length(p - (a + ab * t));
}

fn fx_bolt_point(a: vec2<f32>, b: vec2<f32>, t: f32, seed: f32) -> vec2<f32> {
    let delta = b - a;
    let bolt_len = max(length(delta), 0.00001);
    let perp = vec2<f32>(-delta.y, delta.x) / bolt_len;
    let node = floor(t * f32(BOLT_SEGMENTS) + 0.5);
    let rnd = fx_hash11(node * 17.17 + seed) * 2.0 - 1.0;
    let fade = sin(PI * clamp(t, 0.0, 1.0));
    return mix(a, b, t) + perp * rnd * bolt_len * BOLT_JAGGEDNESS * fade;
}

fn fx_bolt_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, seed: f32) -> f32 {
    var min_d = 100000.0;
    var prev = a;
    for (var i: i32 = 1; i <= BOLT_SEGMENTS; i = i + 1) {
        let t = f32(i) / f32(BOLT_SEGMENTS);
        let cur = fx_bolt_point(a, b, t, seed);
        min_d = min(min_d, fx_segment_dist(p, prev, cur));
        prev = cur;
    }
    return min_d;
}

fn fx_fork_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, seed: f32) -> f32 {
    var min_d = 100000.0;
    let delta = b - a;
    let bolt_len = max(length(delta), 0.00001);
    let perp = vec2<f32>(-delta.y, delta.x) / bolt_len;
    let dir = normalize(delta);

    for (var i: i32 = 0; i < FORK_COUNT; i = i + 1) {
        let fi = f32(i);
        let t = 0.24 + fi * 0.16;
        let root = fx_bolt_point(a, b, t, seed);
        let side = mix(-1.0, 1.0, step(0.5, fx_hash11(seed + fi * 41.0)));
        let reach = bolt_len * (0.05 + 0.05 * fx_hash11(seed + fi * 53.0));
        let along = dir * reach * (fx_hash11(seed + fi * 67.0) - 0.30);
        let tip = root + perp * side * reach + along;
        let elbow = mix(root, tip, 0.52)
            - perp * side * reach * (0.12 + 0.18 * fx_hash11(seed + fi * 79.0));
        min_d = min(min_d, fx_segment_dist(p, root, elbow));
        min_d = min(min_d, fx_segment_dist(p, elbow, tip));
    }
    return min_d;
}

// Center (xy) and size (zw) in pixels of a cursor rectangle given in UV edges.
fn fx_rect_center_size(edges: vec4<f32>, pixel_dims: vec2<f32>) -> vec4<f32> {
    let lo = vec2<f32>(edges.x, edges.w) * pixel_dims;
    let hi = vec2<f32>(edges.y, edges.z) * pixel_dims;
    return vec4<f32>((lo + hi) * 0.5, hi - lo);
}

fn fx_valid_rect(edges: vec4<f32>) -> bool {
    return edges.y > edges.x && edges.z > edges.w;
}

fn effect_main(color: vec4<f32>, pos: vec2<f32>, uv: vec2<f32>) -> vec4<f32> {
    if (fx.cursor_trail_change_time <= 0.0) {
        return color;
    }
    if (!fx_valid_rect(fx.cursor_trail_edge)) {
        return color;
    }

    let age = max(0.0, fx.timestamp - fx.cursor_trail_change_time);
    if (age >= BOLT_DURATION + SPARK_LIFETIME) {
        return color;
    }

    let pixel_dims = fx.viewport_size_pixels;
    let px = pos;

    let cur = fx_rect_center_size(fx.cursor_trail_edge, pixel_dims);
    let prev = fx_rect_center_size(fx.cursor_trail_prev_edge, pixel_dims);
    var a = cur.xy;
    let b = cur.xy;
    if (fx_valid_rect(fx.cursor_trail_prev_edge)) {
        a = prev.xy;
    } else {
        // First move after the trail starts: draw a short bolt above the cursor.
        a = b - vec2<f32>(0.0, max(cur.w, 1.0) * 1.5);
    }

    let delta0 = b - a;
    var bolt_len = length(delta0);
    if (bolt_len < max(MIN_MOVE_PX, 0.5)) {
        return color;
    }
    if (bolt_len > MAX_BOLT_LENGTH) {
        a = b - (delta0 / bolt_len) * MAX_BOLT_LENGTH;
    }
    let delta = b - a;
    bolt_len = length(delta);
    let perp = vec2<f32>(-delta.y, delta.x) / bolt_len;
    let dir = delta / bolt_len;

    let seed = floor(fx.cursor_trail_change_time * 1000.0) * 0.013;
    let trail_rgb = select(
        fx.cursor_color.rgb,
        fx.cursor_trail_color.rgb,
        fx.cursor_trail_color.a > 0.0,
    );
    let glow_rgb = mix(BOLT_GLOW_COLOR, trail_rgb, 0.35);

    let d_main = fx_bolt_dist(px, a, b, seed);
    let d_side = fx_bolt_dist(px, a + perp * 3.0, b + perp * 2.0, seed + 13.0);
    let d_fork = fx_fork_dist(px, a, b, seed);

    let aa = max(fwidth(d_main), 0.65);
    let core = 1.0 - smoothstep(BOLT_CORE_WIDTH, BOLT_CORE_WIDTH + aa, d_main);
    let side_core = 1.0
        - smoothstep(BOLT_CORE_WIDTH * 0.55, BOLT_CORE_WIDTH * 0.55 + aa, d_side);
    let fork_core = 1.0
        - smoothstep(BOLT_CORE_WIDTH * 0.70, BOLT_CORE_WIDTH * 0.70 + aa, d_fork);

    let glow = exp(-d_main * d_main / (BOLT_GLOW_WIDTH * BOLT_GLOW_WIDTH));
    let side_glow = exp(-d_side * d_side / (BOLT_GLOW_WIDTH * BOLT_GLOW_WIDTH * 0.55));
    let fork_glow = exp(-d_fork * d_fork / (BOLT_GLOW_WIDTH * BOLT_GLOW_WIDTH * 0.55));

    var flash = max(0.0, 1.0 - age / BOLT_DURATION);
    flash = flash * flash;
    flash = flash * (1.0 - FLICKER + FLICKER * sin(age * 45.0 + seed));
    // Short moves (typing) keep a small, dimmer pulse; long jumps get the full bolt.
    flash = flash * (0.45 + 0.55 * smoothstep(4.0, 48.0, bolt_len));

    // Keep the afterglow attached to the bolt instead of tinting the whole terminal.
    let after = exp(-age * 4.5) * AFTERGLOW * 0.35
        * exp(-d_main * d_main / (BOLT_GLOW_WIDTH * BOLT_GLOW_WIDTH * 4.0));

    var core_amt = max(max(core, side_core * 0.50), fork_core * 0.70);
    var glow_amt = max(max(glow, side_glow * 0.40), fork_glow * 0.40);

    // Compact electric pulse at the cursor for short (typing) moves.
    let d_cur = length(px - cur.xy);
    let small_gain = 1.0 - smoothstep(6.0, 24.0, bolt_len);
    let cursor_glow = exp(-d_cur * d_cur / (BOLT_GLOW_WIDTH * BOLT_GLOW_WIDTH * 1.6))
        * small_gain
        * flash
        * BOLT_INTENSITY
        * 0.55;
    glow_amt = max(glow_amt, cursor_glow);
    core_amt = max(core_amt, cursor_glow * 0.30);

    core_amt = clamp(core_amt * flash * BOLT_INTENSITY, 0.0, 1.0);
    glow_amt = clamp(glow_amt * flash * BOLT_INTENSITY, 0.0, 1.0);
    let accent = clamp(
        exp(-d_main * d_main / (BOLT_GLOW_WIDTH * BOLT_GLOW_WIDTH * 3.5)) * flash * 0.30,
        0.0,
        1.0,
    );

    var lit = mix(color.rgb, glow_rgb, clamp(glow_amt + after, 0.0, 0.85));
    lit = mix(lit, BOLT_CORE_COLOR, core_amt);
    lit = mix(lit, BOLT_ACCENT_COLOR, clamp(accent * 0.45, 0.0, 0.45));

    // Sparks fly off the bolt while it is alive.
    var spark_boost = 0.0;
    if (age < SPARK_LIFETIME + SPARK_EMIT) {
        let spark_scale = max(cur.w, 1.0);
        var sparks = vec3<f32>(0.0);
        var spark_alpha = 0.0;
        for (var i: i32 = 0; i < MAX_SPARKS; i = i + 1) {
            let fi = f32(i);
            let r1 = fx_hash11(fi * 0.618 + seed + 4.1);
            let r2 = fx_hash11(fi * 1.117 + seed + 11.3);
            let r3 = fx_hash11(fi * 2.317 + seed + 27.1);
            let u = (fi + r1) / f32(MAX_SPARKS);
            let t = age - u * SPARK_EMIT;
            if (t < 0.0 || t >= SPARK_LIFETIME) {
                continue;
            }

            let spawn = mix(a, b, u)
                + perp * (r2 * 2.0 - 1.0) * spark_scale * 0.8;
            var vel = perp * (r3 * 2.0 - 1.0) * SPARK_SPREAD
                + dir * (0.25 + 0.75 * r2) * 0.45;
            vel = normalize(vel + vec2<f32>(0.00001, 0.00001));
            let travel = SPARK_SPEED * spark_scale
                * (1.0 - exp(-SPARK_DRAG * t)) / SPARK_DRAG;
            let life = 1.0 - t / SPARK_LIFETIME;
            let radius = max(SPARK_SIZE * spark_scale * mix(0.4, 1.0, life), 0.6);
            let disc = clamp(radius + 0.5 - length(px - (spawn + vel * travel)), 0.0, 1.0);
            spark_alpha = max(spark_alpha, disc * life);
            sparks = max(sparks, SPARK_COLOR * disc * life);
        }
        spark_boost = clamp(spark_alpha * SPARK_OPACITY * flash, 0.0, 1.0);
        lit = lit + sparks * (SPARK_OPACITY * flash);
    }

    // Emission increases alpha so glow and sparks stay visible on translucent
    // or transparent backgrounds.
    let emission_alpha = clamp(
        max(max(glow_amt + after, core_amt), max(accent * 0.45, spark_boost)),
        0.0,
        1.0,
    );
    var out_alpha = clamp(max(color.a, emission_alpha), 0.0, 1.0);

    // Keep the cursor itself crisp on top of the effect.
    let inside = step(fx.cursor_trail_edge.x, uv.x) * step(uv.x, fx.cursor_trail_edge.y)
        * step(fx.cursor_trail_edge.w, uv.y) * step(uv.y, fx.cursor_trail_edge.z);
    lit = mix(lit, color.rgb, inside);
    out_alpha = mix(out_alpha, color.a, inside);
    return vec4<f32>(lit, out_alpha);
}
