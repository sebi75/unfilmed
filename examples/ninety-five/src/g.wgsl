// Shared by every scene shader. Must match G in render.rs. Everything is in the SHIP frame:
// the ship never moves, the world does. w2s / s2w carry the pose.
struct G {
    vp:mat4x4f, inv:mat4x4f, sunA:mat4x4f, sunB:mat4x4f, w2s:mat4x4f, s2w:mat4x4f,
    eye:vec4f,      // xyz, film seconds
    lightA:vec4f,   // direction to the light, metres per shadow texel
    colA:vec4f,     // colour, value outside the shadow map
    lightB:vec4f, colB:vec4f,
    res:vec4f,      // width, height, frame, tan(fov/2)
    lens:vec4f,     // focus, aperture, exposure, bloom
    cam:vec4f,      // near, far, sample, samples
    p:array<vec4f,16>,
}
@group(0) @binding(0) var<uniform> g:G;
// p0  haze inside, haze outside, inside the hall 0..1, occlusion strength
// p1  sun direction in the world, sun strength for the sky
// p2  altitude, stars, 0 = hall sky / 1 = real sky, cloud clock
// p3  seconds since ignition, since lift-off, plume power, plume length
// p4  dust torn 0..1.4, frost, airspeed, vapour cone
// p5  cabin lamps 1 2 3, instruments
// p6 p7  torch 1 position+power, direction+cosine    p8 p9  torch 2. In the ride p8.x is how far the wind has carried the dust, p8.y softens the smoke with speed, p8.z thins it, p9.x is twilight, p9.y the open steppe
// p10 ambient from above, window glow    p11 ambient from below, floods
// p12 fire glow colour, warm lamps       p13 last grain position, brightness
// p14 dust in the air, wind clock, cloud wisps, frost vapour
// p15 glass dust, seconds since the hall lamps struck, floor prints, shaft half-width

const PI:f32=3.14159265359;
fn sat(x:f32)->f32 { return clamp(x,0.,1.); }
fn sq(x:f32)->f32 { return x*x; }
fn unit(v:vec3f)->vec3f { return v*inverseSqrt(max(dot(v,v),1e-12)); }
fn hash(p:vec2f)->f32 {
    var q=fract(p.xyx*vec3f(0.1031,0.11369,0.13787));
    q+=dot(q,q.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}
fn luma(c:vec3f)->f32 { return dot(c,vec3f(0.2126,0.7152,0.0722)); }
fn bow(s:f32,l:f32)->f32 { let u=1.-min(s,l)/l; return sqrt(max(1.-u*u,0.)); }
// The fuselage, as in ship.rs.
fn halfw(s:f32)->f32 { return 2.75*bow(s,10.); }
fn topy(s:f32)->f32 { return -0.95+1.5*bow(s,5.5)+1.72*smoothstep(3.55,6.7,s)+0.33*smoothstep(6.2,11.,s); }
fn bely(s:f32)->f32 { return -0.95-1.25*bow(s,6.); }
fn midy(s:f32)->f32 { return -0.95+0.75*smoothstep(0.,10.,s); }
// Light A is the flame once it burns: bright at the tail, spent by the time it reaches the nose.
fn along(p:vec3f)->f32 { return select(1.,1.9/(1.+sq((p.x+38.)/15.)),g.p[3].x>0.); }
// Seven old mercury lamps in a line over the ship. They strike from the tail to the nose.
const LAMPC=vec3f(0.80,1.0,0.93);
fn strike(i:i32)->f32 { let u=g.p[15].y-0.20*f32(i); if(u<=0.) { return 0.; } return (0.35+0.65*smoothstep(0.05,0.9,u))*(1.-0.85*step(0.05,u)*step(u,0.11)); }
fn pendant(w:vec3f,n:vec3f,solid:f32)->f32 {
    var c=0.; if(g.p[15].y<=0.) { return 0.; }
    for(var i=0;i<7;i+=1) { let v=vec3f(-70.+16.*f32(i),25.6,0.)-w; let d2=dot(v,v); let l=v/sqrt(d2);
        c+=strike(i)*smoothstep(0.80,0.985,l.y)*mix(1.,sat(dot(n,l)),solid)/(d2+3.); }
    return c;
}
fn skin(p:vec3f)->f32 {
    // Metres outside the fuselage, good near the surface and conservative far away.
    let s=clamp(-p.x,0.02,34.); let w=max(halfw(s),0.05); let m=midy(s);
    let h=select(m-bely(s),topy(s)-m,p.y>m);
    let q=vec2f(abs(p.z)/w,abs(p.y-m)/max(h,0.05));
    let k=pow(pow(q.x,2.3)+pow(q.y,2.3),1./2.3);
    // The scale eases from belly to back, or the distance would jump along the waterline.
    let scale=mix(min(w,max(m-bely(s),0.05)),min(w,max(topy(s)-m,0.05)),smoothstep(-2.,2.,p.y-m)); let radial=(k-1.)*scale;
    let past=max(max(p.x,-p.x-34.),0.);
    return select(radial,length(vec2f(max(radial,0.),past)),past>0.);
}
