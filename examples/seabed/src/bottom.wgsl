// The bottom of the ocean. Meshes are the lilies and the disc; floor and water are marched.
// p0 disc centre, radius   p1 disc up, silt cover   p2 disc x axis, landing puff
// p3 current, silt fall, murk
const LILY:u32=1u;
fn current(p:vec3f,phase:f32)->vec3f {
    let t=g.eye.w; let push_=g.p[3].x;
    let a=sin(t*1.05-p.x*0.32+phase*2.4)*0.5+0.5*sin(t*0.63+p.z*0.3+phase*4.);
    return vec3f(0.55*push_+a*0.42,-0.16*push_*push_-0.05*a,0.16*sin(t*0.8+phase*6.));
}
fn windPose(a:Vertex)->Pose {
    if(u32(round(a.tint.a*255.))!=LILY) { return Pose(a.p,a.n.xyz); }
    let w=a.n.w*a.n.w;
    // Arms trail behind the stem and ripple toward the tips.
    let flutter=vec3f(0.,sin(g.eye.w*2.1+a.p.x*2.2+a.p.y*1.4+a.uv.y*9.),sin(g.eye.w*1.7+a.p.y*2.6))*0.030*smoothstep(0.35,1.,w);
    return Pose(a.p+current(a.p,a.uv.y)*w*1.25+flutter,a.n.xyz);
}
fn silt(p:vec2f)->f32 {
    let a=soft3(vec3f(p/5.,0.31))-0.5; let b=soft3(vec3f(p/0.9,0.7))-0.5;
    let ripple=sin(p.x*5.2+p.y*2.0+a*13.+b*2.)*0.5+0.5;
    let q=p-g.p[0].xz;
    // The disc pushed a small crater, and silt climbs back over it.
    let r=length(q)/g.p[0].w; let down=step(g.p[0].y,0.2);
    let bowl=down*(-0.030*exp(-sq(r/1.5))+0.020*exp(-sq((r-1.75)/0.45)));
    let near=exp(-dot(q,q)/0.9);
    var h=a*0.30*(1.-near)+b*0.045*(1.-0.6*near)+ripple*ripple*0.035*(1.-0.75*near)+bowl;
    h+=g.p[1].w*(0.105+0.030*(soft3(vec3f(p/0.21,0.2))-0.5))*near*down;
    return h;
}
fn siltFine(p:vec2f)->f32 {
    return silt(p)+(soft3(vec3f(p/0.17,0.4))-0.5)*0.016+(fine3(vec3f(p/0.052,0.9))-0.5)*0.0065+(fine3(vec3f(p/0.017,0.1))-0.5)*0.0016;
}
fn beam(p:vec3f)->f32 {
    // One weak shaft from the far-off surface.
    let l=g.light.xyz; let o=vec3f(0.35,3.2,-0.2);
    let d=length(cross(p-o,l)); let axis=p.xz-l.xz/l.y*p.y;
    let c=soft3(vec3f(axis/3.2,g.eye.w*0.045))*0.6+soft3(vec3f(axis/1.1,g.eye.w*0.07))*0.4;
    return exp(-sq(d/2.1))*smoothstep(0.32,0.62,c)*1.9+0.03*exp(-sq(d/6.));
}
fn lit(p:vec3f)->f32 {
    let clip=g.sun*vec4f(p,1.); let c=uvOf(clip);
    if(any(c<vec2f(0.)) || any(c>vec2f(1.))) { return 1.; }
    return textureSampleCompareLevel(sunMap,pcf,c,clip.z/clip.w-0.0006);
}
const SHAFT=vec3f(0.40,0.94,0.84);
fn water(ro:vec3f,rd:vec3f,dist:f32,surface:vec3f,steps:i32,snow:bool)->vec3f {
    let j=jitter2(3.); let far=min(dist,17.); var glow=0.; let dt=far/f32(steps);
    for(var i=0;i<steps;i+=1) {
        let s=(f32(i)+j.x)*dt; let p=ro+rd*s; if(p.y<-0.2) { break; }
        glow+=beam(p)*lit(p)*exp(-s*0.10)*dt*(0.75+0.7*soft3(vec3f(p.xy/2.6,p.z/2.6+g.eye.w*0.03)));
    }
    let up=sat(rd.y*0.9+0.42);
    let deep=vec3f(0.0012,0.0062,0.0082)+vec3f(0.0015,0.022,0.0245)*up*up*(0.35+1.0*exp(-sq((rd.x+0.16)/0.42)));
    let thick=g.p[3].z;
    var c=mix(deep,surface,exp(-dist*(0.095+thick*0.5)))+SHAFT*glow*0.050;
    if(snow) {
        // Marine snow, and the heavier fall that will bury everything.
        let fall=g.p[3].y;
        for(var i=0;i<9;i+=1) {
            let s=0.38+0.30*f32(i)+0.10*f32(i*i); if(s>dist) { break; }
            let p=ro+rd*s; let k=0.115+0.030*f32(i); let t=g.eye.w;
            let q=vec2f(p.x-t*(0.10+0.12*g.p[3].x)+0.05*sin(p.y*3.+t+f32(i)),p.y+t*(0.085+0.03*f32(i%3))+p.z*0.7)/k;
            let id=floor(q); let r=hash(id+f32(i)*13.7);
            if(r<0.80-0.42*fall) { continue; }
            let o=fract(q)-0.5-(vec2f(hash(id+2.3),hash(id+6.1))-0.5)*0.7;
            let size=0.022+0.055*sq(hash(id+8.8)); let soft=0.010+0.05*abs(s-g.lens.x)/s;
            let b=beam(p)*1.3+0.16;
            c+=vec3f(0.55,0.95,0.84)*b*0.42*smoothstep(size+soft,max(size-soft,0.),length(o))*sq(size/(size+soft))*exp(-s*0.12);
        }
    }
    return murk(c,thick);
}
fn shade(a:Varying,n0:vec3f,v:vec3f,visibility:f32)->vec3f {
    let l=g.light.xyz; var n=n0; let b=beam(a.p); var col:vec3f;
    if(a.mat==LILY) {
        if(dot(n,v)<0.) { n=-n; }
        let grain=0.80+0.4*soft3(a.p*2.3)*soft3(a.p*9.)*2.;
        let base=a.tint*grain;
        // Thin living arms glow when the shaft stands behind them.
        let back=pow(sat(dot(-v,l)*0.5+0.62),2.6);
        let wrap=sat(dot(n,l)*0.6+0.4);
        let rim=pow(1.-sat(dot(n,v)),2.4);
        col=base*SHAFT*(wrap*1.2+back*3.0*vec3f(1.75,0.96,0.52)+rim*1.3*vec3f(1.3,1.,0.8))*b*(0.22+0.78*visibility);
        col+=base*vec3f(0.006,0.026,0.027)*(0.7+0.5*n.y+rim*1.6);
        // A breath of its own colour, so the lily is alive against the green.
        col+=base*vec3f(0.115,0.034,0.010)*(0.25+rim)*exp(-length(a.p-vec3f(1.2,5.3,0.))*0.45);
    } else {
        let q=a.uv*2.-1.; let up=unit(g.p[1].xyz); let x=unit(g.p[2].xyz); let z=cross(x,up);
        var star_=0.; var grit=0.;
        if(a.tint.r>0.5) {
            let e=0.004; let c=starDisc(q); star_=c.y;
            let g1=soft3(vec3f(q*1.4,0.3)); let k=0.25;
            let dx=(starDisc(q+vec2f(e,0.)).x-c.x)/e*k+(soft3(vec3f((q+vec2f(0.01,0.))*3.,0.3))-soft3(vec3f(q*3.,0.3)))*2.6;
            let dz=(starDisc(q+vec2f(0.,e)).x-c.x)/e*k+(soft3(vec3f((q+vec2f(0.,0.01))*3.,0.3))-soft3(vec3f(q*3.,0.3)))*2.6;
            n=unit(up-x*dx-z*dz*sign(dot(cross(x,up),z)));
            grit=g1;
            // Silt takes the low ground first.
            let h=c.x+0.20*(fine3(vec3f(q*3.4,0.8))-0.5)+0.18*(g1-0.5);
            if(g.p[0].y<0.2) { star_*=1.; grit=mix(grit,-1.,smoothstep(h-0.10,h+0.02,g.p[1].w*1.05)); }
        }
        if(a.tint.r<=0.5) {
            // The worn wall between two joints.
            let o=(a.p-g.p[0].xyz)/g.p[0].w; let h=vec3f(dot(o,x),dot(o,up),dot(o,z)); let s=soft3(h*0.55);
            grit=soft3(h*1.9)*0.7+s*0.3;
            n=unit(n+(vec3f(soft3(h*0.55+vec3f(0.03,0.,0.))-s,soft3(h*0.55+vec3f(0.,0.03,0.))-s,soft3(h*0.55+vec3f(0.,0.,0.03))-s)*4.5
                +(vec3f(soft3(h*1.9+vec3f(0.02,0.,0.)),soft3(h*1.9+vec3f(0.,0.02,0.)),soft3(h*1.9+vec3f(0.,0.,0.02)))-soft3(h*1.9))*2.2));
        }
        let base=select(mix(vec3f(0.33,0.275,0.200),vec3f(0.57,0.490,0.365),star_)*(0.66+0.60*max(grit,0.)),vec3f(0.115,0.12,0.095),grit<0.);
        let near=b*1.1+0.34*smoothstep(1.4,0.3,a.p.y);
        let side=unit(vec3f(-0.75,0.42,0.30));
        col=base*SHAFT*(sat(dot(n,l))*2.5*(0.25+0.75*visibility)+pow(sat(dot(n,side)),1.4)*1.5)*near;
        col+=base*vec3f(0.012,0.045,0.043)*(0.6+0.6*n.y);
        col+=SHAFT*pow(sat(dot(n,unit(l+v))),34.)*0.10*near*step(0.,grit);
        col*=vec3f(1.45,1.02,0.88);
        if(a.p.y<siltFine(a.p.xz)) { discard; }
    }
    let d=distance(g.eye.xyz,a.p);
    seed=a.pos.xy;
    return water(g.eye.xyz,-v,d,col,select(8,4,d>6.5),d<6.5);
}
fn frameLight()->FrameLight { return FrameLight(vec3f(0.),vec3f(0.)); }
fn sky(ro:vec3f,rd:vec3f)->vec3f {
    var dist=1e4; var col=vec3f(0.);
    if(rd.y<-0.01) {
        var t=max((0.45-ro.y)/rd.y,0.); var hit=false;
        for(var i=0;i<70;i+=1) {
            let p=ro+rd*t; let d=p.y-siltFine(p.xz); if(d<0.0004*t) { hit=true; break; }
            t+=d*0.55; if(t>30.) { break; }
        }
        if(hit) {
            let p=ro+rd*t; let e=0.0016*t+0.0012; let h=siltFine(p.xz);
            let n=unit(vec3f(h-siltFine(p.xz+vec2f(e,0.)),e,h-siltFine(p.xz+vec2f(0.,e))));
            let l=g.light.xyz; let s=shadow(p,vec3f(0.,1.,0.)); let near=beam(p)*0.9+0.34*exp(-length(p-g.p[0].xyz)*1.15);
            let g1=soft3(vec3f(p.xz/0.35,0.2)); let g2=fine3(vec3f(p.xz/0.03,0.6));
            var base=mix(vec3f(0.085,0.088,0.070),vec3f(0.17,0.165,0.125),g1)*(0.55+0.8*g2);
            // Pale crumbs of shell.
            let id=floor(p.xz/0.075); let r=hash(id); let o=fract(p.xz/0.075)-0.5-(vec2f(hash(id+3.),hash(id+7.))-0.5)*0.5;
            base=mix(base,vec3f(0.42,0.37,0.28),step(0.86,r)*(1.-smoothstep(0.08,0.15,length(o*vec2f(1.,1.6)))));
            let side=unit(vec3f(-0.75,0.42,0.30));
            col=base*SHAFT*(sat(dot(n,l))*2.3*s+pow(sat(dot(n,side)),1.3)*1.2)*near+base*vec3f(0.012,0.045,0.043);
            dist=t;
        }
    }
    col=water(ro,rd,dist,col,22,true);
    // The puff where it lands.
    let puff=g.p[2].w;
    if(puff>0.001) {
        let c=g.p[0].xyz+vec3f(0.,0.04,0.); let s=dot(c-ro,rd); let q=ro+rd*s-c; let spread=0.16+0.55*(1.-puff);
        let a=exp(-dot(q*vec3f(1.,2.4,1.),q*vec3f(1.,2.4,1.))/sq(spread))*sat(soft3(q*1.6+vec3f(0.,-g.eye.w*0.2,0.4))*2.4-0.7);
        col=mix(col,vec3f(0.085,0.135,0.110)*0.8,a*puff*0.75);
    }
    return col;
}
