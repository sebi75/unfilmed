// Shared by every scene. Your WGSL is appended to this file.
//
//   shade(a, n, v, visibility)  colour of a mesh surface. visibility is 0 in the key light's shadow.
//   sky(ro, rd)                 everything behind the meshes. Ray-march whole worlds here.
//   windPose(a)                 optional: move a vertex, in the scene and in its shadow alike.
//   frameLight()                optional: light worked out once per frame, read as FRAME in sky.
//
// Return linear light: 0.18 is middle grey, 1 is bright, 4 and up glows.
@group(0) @binding(1) var sunMap:texture_depth_2d;
@group(0) @binding(2) var pcf:sampler_comparison;
@group(0) @binding(3) var heights:texture_2d_array<f32>;
@group(0) @binding(4) var volume:texture_3d<f32>;
@group(0) @binding(5) var tile:sampler;
// Noise that tiles with period 1. r billowy cloud, g cells, b soft fbm, a fine value noise.
fn tex3(p:vec3f)->vec4f { return textureSampleLevel(volume,tile,p,0.); }
// The same b and a channels alone: an eighth of the memory traffic.
@group(0) @binding(6) var volumeSoft:texture_3d<f32>;
@group(0) @binding(7) var volumeFine:texture_3d<f32>;
fn soft3(p:vec3f)->f32 { return textureSampleLevel(volumeSoft,tile,p,0.).r; }
fn fine3(p:vec3f)->f32 { return textureSampleLevel(volumeFine,tile,p,0.).r; }


const PI:f32=3.14159265359;
fn sat(x:f32)->f32 { return clamp(x,0.,1.); }
fn sq(x:f32)->f32 { return x*x; }
// Stable hash without a texture. From Ravine (MIT, see THIRD-PARTY-NOTICES.md), like uvOf.
fn hash(p:vec2f)->f32 {
    var q=fract(p.xyx*vec3f(0.1031,0.11369,0.13787));
    q+=dot(q,q.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}
fn h3(p:vec3f)->f32 { return hash(p.xy+p.z*vec2f(37.17,113.13)); }
fn noise(p:vec3f)->f32 {
    let i=floor(p); let f=fract(p); let u=f*f*(3.-2.*f);
    return mix(mix(mix(h3(i),h3(i+vec3f(1.,0.,0.)),u.x),
                   mix(h3(i+vec3f(0.,1.,0.)),h3(i+vec3f(1.,1.,0.)),u.x),u.y),
               mix(mix(h3(i+vec3f(0.,0.,1.)),h3(i+vec3f(1.,0.,1.)),u.x),
                   mix(h3(i+vec3f(0.,1.,1.)),h3(i+vec3f(1.)),u.x),u.y),u.z);
}
fn fbm(p:vec3f)->f32 {
    return noise(p)*0.57+noise(p*2.03+vec3f(17.2,8.3,4.1))*0.28
        +noise(p*4.13+vec3f(3.2,29.1,11.7))*0.15;
}
fn uvOf(p:vec4f)->vec2f { return p.xy*vec2f(0.5,-0.5)/p.w+0.5; }
fn unit(v:vec3f)->vec3f { return v*inverseSqrt(max(dot(v,v),1e-12)); }
fn rotateZ(p:vec3f,a:f32)->vec3f {
    let c=cos(a); let s=sin(a); return vec3f(c*p.x-s*p.y,s*p.x+c*p.y,p.z);
}
struct Vertex {
    @location(0) p:vec3f,
    @location(1) n:vec4f,
    @location(2) tint:vec4f,
    @location(3) uv:vec2f,
}
struct Pose { p:vec3f, n:vec3f }
struct Varying {
    @builtin(position) pos:vec4f,
    @location(0) p:vec3f,
    @location(1) n:vec3f,
    @location(2) tint:vec3f,
    @location(3) uv:vec2f,
    @location(4) @interpolate(flat) mat:u32,
}
// g.light.w = world units per shadow texel. g.lens = focus, pupil radius,
// exposure, bloom. g.res = width, height, local integer frame, tan(verticalFov/2).
fn shadow(p:vec3f,n:vec3f)->f32 {
    let cosine=dot(n,g.light.xyz);
    let facing=select(-n,n,cosine>=0.);
    let normalOffset=g.light.w*(0.12+0.48*(1.-abs(cosine)));
    let clip=g.sun*vec4f(p+facing*normalOffset,1.);
    let coord=uvOf(clip);
    let z=clip.z/clip.w-0.000012;
    if(any(coord<vec2f(0.)) || any(coord>vec2f(1.)) || z<=0. || z>=1.) { return 1.; }
    let texel=1./vec2f(textureDimensions(sunMap));
    var visibility=0.;
    for(var y:i32=-1;y<=1;y+=1) {
        for(var x:i32=-1;x<=1;x+=1) {
            let weight=select(1.,2.,x==0)*select(1.,2.,y==0);
            visibility+=weight*textureSampleCompareLevel(sunMap,pcf,
                coord+vec2f(f32(x),f32(y))*texel*0.7,z);
        }
    }
    return visibility/16.;
}
@vertex fn shadow_vertex(a:Vertex)->@builtin(position) vec4f {
    return g.sun*vec4f(windPose(a).p,1.);
}
@vertex fn scene(a:Vertex)->Varying {
    let b=windPose(a);
    return Varying(g.vp*vec4f(b.p,1.),b.p,b.n,a.tint.rgb,a.uv,u32(round(a.tint.a*255.)));
}
@fragment fn surface(a:Varying)->@location(0) vec4f {
    let n=unit(a.n);
    let v=unit(g.eye.xyz-a.p);
    let visibility=shadow(a.p,n);
    // Preserve the authored normal even on a back face. Tint is raw UNORM RGB.
    return vec4f(clamp(shade(a,n,v,visibility)*g.lens.z,vec3f(0.),vec3f(60000.)),1.);
}
// Light that is constant over a frame is worked out once, in the vertex stage.
struct FrameLight { a:vec3f, b:vec3f }
struct SkyPixel { @builtin(position) pos:vec4f, @location(0) uv:vec2f, @location(1) @interpolate(flat) a:vec3f, @location(2) @interpolate(flat) b:vec3f }
var<private> FRAME:FrameLight;
@vertex fn sky_vertex(@builtin(vertex_index) i:u32)->SkyPixel {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    let l=frameLight();
    return SkyPixel(vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),1.,1.),uv,l.a,l.b);
}
// Per-pixel stratified randoms. Independent of the pixel grid's axes and re-seeded
// every frame, so unresolved light looks like film grain instead of a pattern.
var<private> seed:vec2f;
fn jitter2(k:f32)->vec2f {
    // PCG hash of pixel, frame and purpose, then a low-discrepancy step per sample.
    var v=vec3u(vec2u(seed),u32(g.res.z)*8u+u32(k))*1664525u+1013904223u;
    v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>vec3u(16u);
    v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y;
    return fract(vec2f(v.xy>>vec2u(8u))/16777216.+g.p[7].x*vec2f(0.7548777,0.5698403));
}
@fragment fn sky_fragment(a:SkyPixel)->@location(0) vec4f {
    let point=g.inv*vec4f((a.uv-0.5)*vec2f(2.,-2.),0.5,1.);
    var rd=unit(point.xyz/point.w-g.eye.xyz);
    var ro=g.eye.xyz;
    seed=a.pos.xy; FRAME=FrameLight(a.a,a.b);
    if(g.p[7].w>0.) {
        // Thin lens in world units, sampled per pixel.
        let centre=g.inv*vec4f(0.,0.,0.5,1.);
        let f=unit(centre.xyz/centre.w-ro);
        let r=unit(cross(f,vec3f(0.,1.,0.001))); let u=cross(r,f);
        let j=jitter2(1.); let b=j.y*6.2831853;
        let lens=(r*cos(b)+u*sin(b))*sqrt(j.x)*g.p[7].w;
        let target_=ro+rd*(g.lens.x/dot(rd,f));
        ro+=lens; rd=unit(target_-ro);
    }
    return vec4f(clamp(sky(ro,rd)*g.lens.z,vec3f(0.),vec3f(60000.)),1.);
}
