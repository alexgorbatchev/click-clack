// Screen-space contact shadows avoid drawing the entire toy shelf a second time.
@group(0) @binding(0) var<uniform> view: vec4f;
@group(0) @binding(1) var paint: texture_2d<f32>;
@group(0) @binding(2) var depth: texture_2d<f32>; // Unfiltered .r also works with GLSL depth textures.

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(uv * 2. - 1., 0., 1.);
}

fn coord(p: vec2i) -> vec2i {
    return clamp(p, vec2i(0), vec2i(view.xy) - 1);
}
fn pigment(p: vec2i) -> vec3f {
    return textureLoad(paint, coord(p), 0).rgb;
}
fn occlusion(p: vec2f, z: f32, offset: vec2f, low: f32, high: f32) -> f32 {
    let sample_z = textureLoad(depth, coord(vec2i(p + offset * view.z)), 0).r;
    return smoothstep(low, high, z - sample_z);
}

// Comparing part labels keeps bevels clear and catches flush joints.
fn contour(p: vec2i, part: f32, delta: vec2i) -> f32 {
    let a = textureLoad(paint, coord(p - delta), 0).a;
    let b = textureLoad(paint, coord(p + delta), 0).a;
    return select(0., 1., a != part || b != part);
}

@fragment fn fragment(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let xy = vec2i(pos.xy);
    let z = textureLoad(depth, xy, 0).r;
    // Sample the hemisphere and the denser penumbra below the overhead light.
    // Pre-scaled depth thresholds avoid per-tap length() and multiply.
    let p = pos.xy;
    var shadow = 0.;
    shadow += occlusion(p, z, vec2f(-0.1, -0.62), 0.00026167, 0.00171408);
    shadow += occlusion(p, z, vec2f(-0.83, 0.4), 0.00038390, 0.00221063);
    shadow += occlusion(p, z, vec2f(0.82, -0.52), 0.00040457, 0.00229463);
    shadow += occlusion(p, z, vec2f(0.63, 1.24), 0.00057953, 0.00300537);
    shadow += occlusion(p, z, vec2f(-1.4, -1.6), 0.00088585, 0.00424979);
    shadow += occlusion(p, z, vec2f(2.32, 0.61), 0.00099952, 0.00471160);
    shadow += occlusion(p, z, vec2f(-2.22, 1.8), 0.00119085, 0.00548887);
    shadow += occlusion(p, z, vec2f(0.75, -2.85), 0.00122792, 0.00563951);
    shadow += occlusion(p, z, vec2f(-3.71, -0.66), 0.00157010, 0.00702959);
    shadow += occlusion(p, z, vec2f(-0.45, -4.5), 0.00188435, 0.00830622);
    shadow += occlusion(p, z, vec2f(-3.74, -4.3), 0.00237455, 0.01029764);
    shadow += occlusion(p, z, vec2f(2.3, -5.8), 0.00259975, 0.01121251);
    shadow += occlusion(p, z, vec2f(-5.95, -5.1), 0.00326526, 0.01391614);
    shadow += occlusion(p, z, vec2f(-2.36, -8.6), 0.00371581, 0.01574651);
    shadow += occlusion(p, z, vec2f(-7.2, -11.0), 0.00547786, 0.02290485);
    shadow += occlusion(p, z, vec2f(-3.6, -15.8), 0.00675206, 0.02808127);
    let surface = textureLoad(paint, xy, 0);
    let center = surface.rgb;
    let crosshair = (pigment(xy + vec2i(0, 1)) + pigment(xy - vec2i(0, 1))
        + pigment(xy + vec2i(1, 0)) + pigment(xy - vec2i(1, 0))) * .25;
    let edge = min(.38, length(crosshair - center) * 1.2);
    var rgb = mix(center, crosshair, edge);
    if shadow > 0. {
        rgb *= exp(-shadow * vec3f(.061, .073, .08));
    }
    if surface.a > 0. {
        // A one-pixel fringe softens the stroke as a part turns or moves.
        let r = max(1, i32(round(view.z * .8)));
        let coverage = contour(xy, surface.a, vec2i(r, r)) + contour(xy, surface.a, vec2i(r, -r))
            + contour(xy, surface.a, vec2i(r + 1, 0)) + contour(xy, surface.a, vec2i(0, r + 1));
        rgb = mix(rgb, vec3f(.46, .84, 1.), smoothstep(0., 3., coverage));
    }
    return vec4f(rgb, 1.);
}

struct SeedOut {
    @location(0) color: vec4f,
    @builtin(frag_depth) depth: f32,
}

@fragment fn seed(@builtin(position) pos: vec4f) -> SeedOut {
    let xy = vec2i(pos.xy);
    var out: SeedOut;
    out.color = textureLoad(paint, xy, 0);
    out.depth = textureLoad(depth, xy, 0).r;
    return out;
}
