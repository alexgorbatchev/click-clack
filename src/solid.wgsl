// x and y are pixels. z stays in millimetre-like board units across screen densities.
@group(0) @binding(0) var<uniform> view: vec4f;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var art_sampler: sampler;

const LIGHT: vec3f = vec3f(-0.40197370, -0.60296054, 0.68909776);
const BOUNCE: vec3f = vec3f(0.68, 0.22, 0.44);
const BOX_LIGHT: vec3f = vec3f(0.79434102, -0.29159354, 0.53291233);

struct Vertex {
    @location(0) position: vec4i,
    @location(1) normal: vec4f,
    @location(2) pigment: vec4f,
    @location(3) finish: vec4f,
    @location(4) a: vec4f, @location(5) b: vec4f,
    @location(6) c: vec4f, @location(7) d: vec4f,
    @location(8) i: vec4f, @location(9) j: vec4f, @location(10) k: vec4f,
    @location(11) clip: vec4f, @location(12) tint: vec4f, @location(13) params: vec4f,
}

struct Face {
    @builtin(position) pos: vec4f,
    @location(0) n: vec3f,
    @location(1) local: vec3f,
    @location(2) @interpolate(flat) pigment: vec4f,
    @location(3) @interpolate(flat) finish: vec4f,
    @location(4) @interpolate(flat) clip: vec4f,
    @location(5) @interpolate(flat) tint: vec4f,
    @location(6) @interpolate(flat) params: vec4f,
}

@vertex fn vertex(v: Vertex) -> Face {
    let p = vec3f(v.position.xyz) / select(24., 2400., v.position.w == 1);
    let w = mat4x4f(v.a, v.b, v.c, v.d) * vec4f(p, 1.);
    var o: Face;
    o.pos = vec4f(w.xy / view.xy * vec2f(2., -2.) + vec2f(-1., 1.), (768. - w.z) / 1536., 1.);
    o.n = mat3x3f(v.i.xyz, v.j.xyz, v.k.xyz) * v.normal.xyz;
    o.local = p;
    o.pigment = v.pigment;
    o.finish = v.finish;
    o.tint = v.tint;
    o.params = vec4f(v.params.xyz, round(v.normal.w * 127.));
    o.clip = v.clip;
    return o;
}

fn art(pixel: vec2f) -> vec4f {
    return textureSampleLevel(atlas, art_sampler, pixel / 2048., 0.);
}

fn shade_solid(f: Face, n: vec3f) -> vec4f {
    let metal = f.pigment.a;
    let rough = max(.12, f.finish.x);
    let lacquer = f.finish.y;
    let grain = f.finish.z;
    let emission = f.finish.w * 4.;
    var fibers = vec2f(0.);
    if grain > 0. || metal > 0. {
        let p = f.local.xy + f.local.z * vec2f(.45, .17);
        let st = select(p, p.yx, f.params.w == 1.);
        let grain_uv = fract(st / mix(vec2f(357., 164.), vec2f(190., 66.), metal));
        fibers = art(vec2f(1281.) + grain_uv * 765.).rg - .5;
    }
    let wood = 1. + grain * (fibers.r * .75 + fibers.g * .28);
    let base = f.pigment.rgb * f.tint.rgb * wood;

    // A warm overhead softbox, a window from the left, and the darker reflection
    // of the bench below the horizon. The highlights stay put when toys turn.
    let key = max(0., dot(n, LIGHT));
    let bounce = max(0., dot(n, BOUNCE));
    let diffuse = vec3f(.53, .48, .46) + vec3f(.53, .57, .61) * key + .18 * bounce;
    let r = reflect(vec3f(0., 0., -1.), n);
    let streak = smoothstep(.72, .99, 1. - abs(r.y + .42 + fibers.g * .055)) * .43;
    let env = .54 - .18 * r.y + .18 * r.z + streak + .21 * smoothstep(.22, .6, r.y);
    let spec_dot = dot(r, LIGHT);
    let highlight = select(0., pow(max(0., spec_dot), 3.7 / (rough * rough)), spec_dot > 0.001);
    let e = 1. - clamp(n.z, 0., 1.);
    let edge = e * e * e;
    let b1 = max(0., dot(r, BOX_LIGHT));
    let b2 = b1 * b1;
    let b4 = b2 * b2;
    let box_spec = b4 * b4 * b4;
    let glint = (highlight * .91 + box_spec * .48) * (.18 + lacquer + .62 * metal);
    let spec = mix(vec3f(1., .97, .9), vec3f(1., .82, .5), metal);
    let rgb = base * mix(diffuse, vec3f(env), metal)
        + spec * (glint + edge * (.12 + metal * .15))
        + base * emission * .48;
    return vec4f(rgb, f.tint.a);
}

// Early-Z-friendly entry point: no `discard`, no clip checks, no material branches.
@fragment fn fragment_opaque(f: Face) -> @location(0) vec4f {
    return shade_solid(f, normalize(f.n));
}

@fragment fn fragment(f: Face) -> @location(0) vec4f {
    if any(f.pos.xy < f.clip.xy) || any(f.pos.xy >= f.clip.zw) { discard; }
    let radius = f.params.z;
    if radius > 0. {
        let margin = min(f.pos.xy - f.clip.xy, f.clip.zw - f.pos.xy);
        if length(max(vec2f(0.), radius - margin)) > radius { discard; }
    }
    let uv = f.local.xy + .5;
    let kind = f.params.x;
    let n = normalize(f.n);
    if kind == 1. {
        let fade = clamp(uv.y / max(.000001, f.params.y), 0., 1.);
        return vec4f(art(uv * 1253. + .5).rgb, select(f.tint.a, fade, f.params.y > 0.));
    }
    if kind == 2. {
        let offset = array<vec2f, 4>(
            vec2f(1260., 0.),
            vec2f(1260., 630.),
            vec2f(0., 1260.),
            vec2f(630., 1260.),
        );
        let sample = art(offset[u32(f.params.y)] + uv * 626. + .5);
        if sample.a < .42 { discard; }
        let fill = .84 + .19 * max(dot(n, vec3f(-.28, -.52, .80)), 0.);
        return vec4f(sample.rgb * fill, f.tint.a);
    }
    if kind == 3. {
        let r = max(0., 1. - 2. * length(f.local.xy));
        return vec4f(f.tint.rgb, f.tint.a * r * r);
    }
    if kind == 4. {
        let angle = fract(atan2(f.local.x, -f.local.y) / 6.2831853 + 1.);
        let delta = abs(length(f.local.xy) - .434);
        let alpha = 1. - smoothstep(.024, .044, delta);
        return vec4f(f.tint.rgb, select(0., alpha, angle < f.params.y));
    }
    if kind == 5. {
        // Steam puffs overlap. Only shade the lit front of each lobe.
        if n.z <= 0. { discard; }
        let light = .80 + .20 * max(0., dot(n, vec3f(-.4, -.7, .6)));
        return vec4f(vec3f(1., .97, .90) * light, f.tint.a * (.45 + .48 * n.z));
    }
    return shade_solid(f, n);
}

// Scissored clear for incremental static backdrop repair.
struct ClearOut {
    @location(0) color: vec4f,
    @builtin(frag_depth) depth: f32,
}

@vertex fn clear_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(uv * 2. - 1., 0., 1.);
}

@fragment fn clear_fragment() -> ClearOut {
    return ClearOut(vec4f(0.), 1.);
}
