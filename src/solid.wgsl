// x and y are pixels. z stays in millimetre-like board units across screen densities.
@group(0) @binding(0) var<uniform> view: vec4f;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var art_sampler: sampler;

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
    let p = vec3f(v.position.xyz) / select(24.,2400.,v.position.w == 1);
    let w = mat4x4f(v.a, v.b, v.c, v.d) * vec4f(p,1.);
    var o: Face;
    o.pos = vec4f(w.xy / view.xy * vec2f(2.,-2.) + vec2f(-1.,1.), (768.-w.z)/1536., 1.);
    o.n = mat3x3f(v.i.xyz, v.j.xyz, v.k.xyz) * v.normal.xyz;
    o.local = p;
    o.pigment = v.pigment;
    o.finish = v.finish;
    o.tint = v.tint;
    o.params = vec4f(v.params.xyz,round(v.normal.w*127.));
    o.clip = v.clip;
    return o;
}

fn art(pixel:vec2f) -> vec4f {
    return textureSampleLevel(atlas,art_sampler,pixel/2048.,0.);
}

@fragment fn fragment(f: Face) -> @location(0) vec4f {
    if any(f.pos.xy < f.clip.xy) || any(f.pos.xy >= f.clip.zw) { discard; }
    let radius = f.params.z;
    if radius > 0. {
        let margin = min(f.pos.xy-f.clip.xy,f.clip.zw-f.pos.xy);
        if length(max(vec2f(0.),radius-margin)) > radius { discard; }
    }
    let uv = f.local.xy + .5;
    let kind = f.params.x;
    let n = normalize(f.n);
    if kind == 1. {
        let fade = clamp(uv.y/max(.000001,f.params.y),0.,1.);
        return vec4f(art(uv*1253.+.5).rgb, select(f.tint.a,fade,f.params.y>0.));
    }
    if kind == 2. {
        let offset = array<vec2f,4>(vec2f(1260,0),vec2f(1260,630),vec2f(0,1260),vec2f(630,1260));
        let sample = art(offset[u32(f.params.y)] + uv*626.+.5);
        if sample.a < .42 { discard; }
        let fill = .84+.19*max(dot(n,vec3f(-.28,-.52,.80)),0.);
        return vec4f(sample.rgb*fill,f.tint.a);
    }
    if kind == 3. {
        let r = max(0.,1.-2.*length(f.local.xy));
        return vec4f(f.tint.rgb,f.tint.a*r*r);
    }
    if kind == 4. {
        let angle = fract(atan2(f.local.x,-f.local.y)/6.2831853 + 1.);
        let delta = abs(length(f.local.xy) - .434);
        let alpha = 1.-smoothstep(.024,.044,delta);
        return vec4f(f.tint.rgb,select(0.,alpha,angle<f.params.y));
    }

    if kind == 5. {
        // Steam puffs overlap. Only shade the lit front of each lobe.
        if n.z <= 0. { discard; }
        let light = .80 + .20*max(0.,dot(n,vec3f(-.4,-.7,.6)));
        return vec4f(vec3f(1.,.97,.90)*light, f.tint.a*(.45+.48*n.z));
    }
    let metal = f.pigment.a;
    let rough = max(.12,f.finish.x);
    let lacquer = f.finish.y;
    let grain = f.finish.z;
    let emission = f.finish.w*4.;
    let p = f.local.xy + f.local.z*vec2f(.45,.17);
    let st = select(p,p.yx,f.params.w==1.);
    let grain_uv = fract(st / mix(vec2f(357.,164.),vec2f(190.,66.),metal));
    let fibers = art(vec2f(1281.)+grain_uv*765.).rg - .5;
    let wood = 1.+grain*(fibers.r*.75 + fibers.g*.28);
    let base = f.pigment.rgb*f.tint.rgb*wood;

    // A warm overhead softbox, a window from the left, and the darker reflection
    // of the bench below the horizon. The highlights stay put when toys turn.
    let light = normalize(vec3f(-.42,-.63,.72));
    let key = max(0.,dot(n,light));
    let bounce = max(0.,dot(n,vec3f(.68,.22,.44)));
    let diffuse = vec3f(.53,.48,.46) + vec3f(.53,.57,.61)*key + .18*bounce;
    let r = reflect(vec3f(0.,0.,-1.),n);
    let streak = smoothstep(.72,.99,1.-abs(r.y+.42+fibers.g*.055))*.43;
    let env = .54 - .18*r.y + .18*r.z + streak + .21*smoothstep(.22,.6,r.y);
    let highlight = pow(max(0.,dot(r,light)), 3.7/(rough*rough));
    let edge = pow(1.-clamp(n.z,0.,1.),3.);
    let box = pow(max(0.,dot(r,normalize(vec3f(.79,-.29,.53)))),12.);
    let glint = (highlight*.91+box*.48)*(.18+lacquer+.62*metal);
    let spec = mix(vec3f(1.,.97,.9),vec3f(1.,.82,.5),metal);
    let rgb = base*mix(diffuse,vec3f(env),metal)+spec*(glint+edge*(.12+metal*.15))+base*emission*.48;
    return vec4f(rgb,f.tint.a);
}
