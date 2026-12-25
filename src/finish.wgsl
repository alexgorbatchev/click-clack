// Screen-space contact shadows avoid drawing the entire toy shelf a second time.
@group(0) @binding(0) var<uniform> view: vec4f;
@group(0) @binding(1) var paint: texture_2d<f32>;
@group(0) @binding(2) var depth: texture_2d<f32>; // Unfiltered .r also works with GLSL depth textures.

@vertex fn vertex(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return vec4f(uv*2.-1.,0.,1.);
}

fn coord(p:vec2i)->vec2i {
    return clamp(p,vec2i(0),vec2i(view.xy)-1);
}
fn pigment(p:vec2i)->vec3f {
    return textureLoad(paint,coord(p),0).rgb;
}
fn occlusion(p:vec2f,z:f32,offset:vec2f)->f32 {
    let sample_z = textureLoad(depth,coord(vec2i(p+offset*view.z)),0).r;
    let rise = (z-sample_z)*1536.;
    let reach = length(offset);
    return smoothstep(reach*.64,reach*2.6+1.,rise);
}

// Opposing samples cancel the slope of a tilted face. A step in depth
// survives, even when the parts on either side have the same paint.
fn contour(p:vec2i,z:f32,delta:vec2i)->f32 {
    let a = textureLoad(depth,coord(p-delta),0).r;
    let b = textureLoad(depth,coord(p+delta),0).r;
    return smoothstep(1.5,5.,abs((a-z)+(b-z))*1536.);
}

@fragment fn fragment(@builtin(position) pos:vec4f)->@location(0) vec4f {
    let xy = vec2i(pos.xy);
    let z = textureLoad(depth,xy,0).r;
    // Sample the hemisphere and the denser penumbra below the overhead light.
    let rays = array<vec2f,16>(
        vec2f(-.1,-.62),vec2f(-.83,.4),vec2f(.82,-.52),vec2f(.63,1.24),
        vec2f(-1.4,-1.6),vec2f(2.32,.61),vec2f(-2.22,1.8),vec2f(.75,-2.85),
        vec2f(-3.71,-.66),vec2f(-.45,-4.5),vec2f(-3.74,-4.3),vec2f(2.3,-5.8),
        vec2f(-5.95,-5.1),vec2f(-2.36,-8.6),vec2f(-7.2,-11.),vec2f(-3.6,-15.8)
    );
    var shadow = 0.;
    for(var i=0; i<16; i++){
        shadow+=occlusion(pos.xy,z,rays[i]);
    }
    let surface = textureLoad(paint,xy,0);
    let center = surface.rgb;
    let crosshair = (pigment(xy+vec2i(0,1))+pigment(xy-vec2i(0,1))+
        pigment(xy+vec2i(1,0))+pigment(xy-vec2i(1,0)))*.25;
    let edge = min(.38,length(crosshair-center)*1.2);
    var rgb = mix(center,crosshair,edge)*exp(-shadow*vec3f(.061,.073,.08));
    if surface.a > .5 {
        // A one-pixel fringe softens the stroke as a part turns or moves.
        let r = max(1,i32(round(view.z*.8)));
        let coverage = contour(xy,z,vec2i(r,r)) + contour(xy,z,vec2i(r,-r))
            + contour(xy,z,vec2i(r+1,0)) + contour(xy,z,vec2i(0,r+1));
        rgb = mix(rgb,vec3f(.10,.052,.046),.87*smoothstep(.2,2.5,coverage));
    }
    let linear = select(pow((rgb+.055)/1.055,vec3f(2.4)),rgb/12.92,rgb<=vec3f(.04045));
    return vec4f(linear,1.);
}
