// One hard light, a little haze, and darkness for everything else.
// p0 ember position, how awake it is
const KEY:vec3f=vec3f(1.,0.84,0.64)*14.;
const GLOW:vec3f=vec3f(1.,0.25,0.035);

// What metal sees when it looks around: a tall cold window, a faint warm wall, a dark floor.
fn room(d:vec3f)->vec3f {
    let window=smoothstep(0.80,0.95,dot(d,unit(vec3f(0.85,0.25,0.15))))*(0.6+0.4*smoothstep(-0.2,0.6,d.y));
    let top=smoothstep(0.55,1.,d.y);
    return vec3f(0.66,0.70,0.80)*window*1.1+vec3f(0.30,0.24,0.18)*top*0.35+vec3f(0.010,0.013,0.018);
}
// The shaft of light: soft-edged, dusty, and cut by whatever turns inside it.
fn shaft(p:vec3f)->f32 {
    let q=p-g.p[0].xyz; let side=length(q-g.light.xyz*dot(q,g.light.xyz));
    return (1.-smoothstep(0.95,1.45,side))*(0.5+0.9*soft3(p*0.23+vec3f(0.,-0.012,0.006)*g.eye.w));
}
fn haze(ro:vec3f,p:vec3f)->vec3f {
    let d=p-ro; let far=min(length(d),9.); let rd=unit(d); let steps=20;
    var lit=0.; let start=jitter2(3.).x;
    for(var i=0;i<steps;i+=1) {
        let q=ro+rd*far*(f32(i)+start)/f32(steps);
        lit+=shaft(q)*shadow(q,g.light.xyz);
    }
    let ember=g.p[0].xyz-ro; let along=clamp(dot(ember,rd),0.,far); let miss=length(ember-rd*along);
    return KEY*lit*far/f32(steps)*0.0030+GLOW*g.p[0].w*0.006/(0.02+miss*miss);
}
// GGX highlight.
fn gloss(n:vec3f,v:vec3f,l:vec3f,rough:f32)->f32 {
    let h=unit(v+l); let a=rough*rough; let nh=sat(dot(n,h)); let d=nh*nh*(a*a-1.)+1.;
    let k=a*0.5; let nl=sat(dot(n,l)); let nv=sat(dot(n,v));
    return a*a/(PI*d*d)*nl/(4.*mix(nl,1.,k)*mix(nv,1.,k)+1e-4);
}
fn shade(a:Varying,n0:vec3f,v:vec3f,visibility:f32)->vec3f {
    seed=a.pos.xy;
    if(a.mat==3u) { // ember
        let edge=pow(sat(dot(n0,v)),0.7);
        return mix(a.tint*0.02,GLOW*1.2+vec3f(1.,0.40,0.10)*5.*edge*edge*edge*(0.55+0.45*noise(a.uv.xyx*vec3f(38.,38.,9.))),g.p[0].w)+haze(g.eye.xyz,a.p);
    }
    let l=g.light.xyz; let sun=KEY*visibility*shaft(a.p);
    if(a.mat==4u) { return sun*0.35+haze(g.eye.xyz,a.p); } // dust
    var n=n0; var rough=0.30; var base=a.tint; var metal=1.;
    if(a.mat==0u) { // honed stone
        let grain=fbm(a.p*7.); base=a.tint*(0.6+0.8*grain); metal=0.; rough=0.32+0.25*grain;
    } else { // turned metal: fine rings from the lathe, and a little wear
        let marks=noise(vec3f(a.uv.x*900.,a.uv.y*1.5,2.)); let wear=fine3(vec3f(a.uv*0.9,0.3));
        rough=select(0.20,0.30,a.mat==2u)+0.13*marks+0.16*wear*wear;
        n=unit(n+(marks-0.5)*0.05*cross(n,vec3f(0.3,1.,0.2)));
        base*=0.82+0.26*wear;
    }
    let f0=mix(vec3f(0.04),base,metal); let fresnel=f0+(1.-f0)*pow(1.-sat(dot(n,v)),5.);
    var light=sun*(base*(1.-metal)*sat(dot(n,l))/PI+fresnel*gloss(n,v,l,rough));
    light+=fresnel*room(reflect(-v,n))*(1.-0.5*rough);
    // The ember lights its own cage.
    let e=g.p[0].xyz-a.p; let r2=dot(e,e); let toward=e/sqrt(r2);
    light+=GLOW*g.p[0].w*2.2/(0.05+r2)*(base*(1.-metal)*sat(dot(n,toward))/PI+fresnel*(gloss(n,v,toward,max(rough,0.42))+0.10*sat(dot(n,toward))));
    if(a.mat==0u) { light*=1.-0.75*exp(-dot(a.p.xz,a.p.xz)*4.5); } // contact shadow under the foot
    return light+haze(g.eye.xyz,a.p);
}
fn sky(ro:vec3f,rd:vec3f)->vec3f { return vec3f(0.004,0.006,0.010)+haze(ro,ro+rd*9.); }
