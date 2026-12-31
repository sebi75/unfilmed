// The ride. Everything is ray-marched around the slab, which sits at the origin.
// p0 altitude, growth layer, mountains?, cloud cover   p1 sun dir, strength
// p2 moon dir, night   p3 cloud base, top, drift, falls
// p4 wet, frost, summit wind, snowline   p5 star wheel, night, splash
// p6 star x, z, radius
struct Pose_ { a:f32 }
fn windPose(a:Vertex)->Pose { return Pose(a.p,a.n.xyz); }
fn shade(a:Varying,n:vec3f,v:vec3f,visibility:f32)->vec3f { return vec3f(0.); }

const EARTH:f32=2.2e6;          // Metres. Smaller than the real one, so the curve reads.
const SPAN:f32=50000.;         // The simulated 82 km squeezed: steeper than nature, on purpose.
var<private> T:f32;
var<private> KEY:vec3f;         // Direction to the brighter of sun and moon.
var<private> KEYC:vec3f;        // Its colour at slab height.
var<private> SKYC:vec3f;        // Ambient from above.
var<private> LOWC:vec3f;        // Ambient from below and the horizon.
var<private> PIN:f32;           // Height of the summit in the current snapshot.

fn drop_(p:vec3f)->f32 { return dot(p.xz,p.xz)/(2.*EARTH); }
fn hg(c:f32,k:f32)->f32 { let b=1.+k*k-2.*k*c; return (1.-k*k)/(4.*PI*b*sqrt(b)); }
fn smax(a:f32,b:f32,k:f32)->f32 { let h=max(k-abs(a-b),0.)/k; return max(a,b)+h*h*k*0.25; }
fn soft(x:f32,k:f32)->f32 { return (x+sqrt(x*x+k*k))*0.5; }

// ---------------------------------------------------------------- atmosphere
const BR=vec3f(0.0058,0.0135,0.0331);
const BM:f32=0.0042;
const BO=vec3f(0.00055,0.00105,0.00007);
// Chapman grazing path (after C. Schueler), in scale heights.
fn chapman(X:f32,mu:f32)->f32 {
    let c=sqrt(X*1.5707963);
    if(mu>=0.) { return c/((c-1.)*mu+1.); }
    let s=sqrt(max(1.-mu*mu,0.));
    let x0=X*s; let c0=sqrt(max(x0,0.01)*1.5707963);
    return 2.*c0*exp(min(X-x0,60.))-c/((c-1.)*(-mu)+1.);
}
fn sunThrough(h:f32,mu:f32)->vec3f {
    let r=EARTH*0.001*1.6;
    let a=exp(-h/8.)*8.*chapman((r+h)/8.,mu);
    let b=exp(-h/1.2)*1.2*chapman((r+h)/1.2,mu);
    let o=14.*chapman((r+25.)/14.,mu)*exp(-max(h-25.,0.)/14.);
    return exp(-min(BR*a+vec3f(BM*1.1*b)+BO*o,vec3f(60.)));
}
struct Air { glow:vec3f, clear:vec3f }
fn air(altitude:f32,rd:vec3f,range:f32,steps:i32,dither:f32)->Air {
    // Kilometres. Single scattering plus a small isotropic share of the rest.
    let sun=g.p[1].xyz; let c=dot(rd,sun);
    let pr=0.0596831*(1.+c*c); let pm=hg(c,0.76)*0.92+hg(c,0.2)*0.08;
    let R=EARTH*0.001; let h0=altitude*0.001;
    var far=min(range*0.001,420.);
    if(rd.y>0.) { far=min(far,70./max(rd.y,0.06)); }
    var od=vec3f(0.); var glow=vec3f(0.); var last=0.;
    for(var i=0;i<steps;i+=1) {
        let u=(f32(i)+1.)/f32(steps); let t1=far*u*u; let dt=t1-last;
        let t=mix(last,t1,dither); last=t1;
        let h=max(h0+rd.y*t+t*t*(1.-rd.y*rd.y)/(2.*R),0.);
        let dr=exp(-h/8.); let dm=exp(-h/1.2)*(1.+1.2*exp(-h/0.4)); let dz=max(1.-abs(h-25.)/14.,0.);
        let ext=BR*dr+vec3f(BM*1.1*dm)+BO*dz;
        let tr=exp(-(od+ext*dt*0.5));
        let mu=sun.y+t*dot(rd.xz,sun.xz)/R;
        let light=sunThrough(h,mu);
        glow+=tr*dt*(light*(BR*dr*pr+vec3f(BM*dm*pm))+(light*0.055+vec3f(0.008,0.012,0.02)*smoothstep(-0.18,0.05,mu))*(BR*dr+vec3f(BM*dm)));
        od+=ext*dt;
    }
    let moon=g.p[2].w*vec3f(0.0022,0.0038,0.0075)*(1.-exp(-od*2.4));
    return Air(glow*g.p[1].w+moon,exp(-od));
}

// ---------------------------------------------------------------- night sky
fn stars(rd:vec3f)->vec3f {
    // The whole sky turns about a pole low over the range.
    let pole=unit(vec3f(-0.18,0.50,-0.85));
    let x=unit(cross(pole,vec3f(0.,1.,0.))); let y=cross(pole,x);
    let lat=acos(clamp(dot(rd,pole),-1.,1.));
    let lon=atan2(dot(rd,y),dot(rd,x))+g.p[5].x*2.4;
    var c=vec3f(0.);
    for(var layer=0;layer<3;layer+=1) {
        let fl=f32(layer); let bands=90.+fl*85.;
        let row=floor(lat*bands/PI*2.); let v=fract(lat*bands/PI*2.)-0.5;
        let cells=max(floor(sin((row+0.5)*PI/(2.*bands))*bands*2.4),3.);
        let u0=fract(lon/6.2831853+hash(vec2f(row,7.+fl)))*cells;
        let id=vec2f(floor(u0),row+fl*311.);
        let r=hash(id+3.1); if(r<0.74) { continue; }
        let off=vec2f(hash(id+5.7)-0.5,hash(id+9.2)-0.5)*0.55;
        let q=vec2f((fract(u0)-0.5-off.x)/2.4*2.,v-off.y);
        let size=(0.017+0.024*sq((r-0.74)/0.26))*(1.+fl*0.45);
        let warm=hash(id+1.9);
        c+=exp(-dot(q,q)/(size*size))*pow((r-0.72)/0.28,6.)*(17.-3.*fl)*mix(vec3f(0.65,0.8,1.2),vec3f(1.25,0.95,0.7),warm);
    }
    // The galaxy, turning with them.
    let w=vec3f(sin(lat)*cos(lon),sin(lat)*sin(lon),cos(lat));
    let band=dot(w,unit(vec3f(0.55,0.35,-0.42)));
    let dust=soft3(w*0.9+0.2); let fine=soft3(w*3.1);
    let glow=exp(-sq(band/0.20))*(0.35+dust*1.0)*smoothstep(0.34,0.68,dust*0.55+fine*0.6);
    let lane=smoothstep(0.42,0.62,soft3(w*1.7+0.5)+0.12-abs(band)*1.6);
    c+=glow*(1.-0.75*lane)*vec3f(0.20,0.22,0.30)*0.9;
    return c;
}

// ---------------------------------------------------------------- the range
fn layerHeight(uv:vec2f)->f32 {
    let s=g.p[0].y; let i=i32(floor(s)); let f=fract(s);
    let a=textureSampleLevel(heights,tile,uv,i,0.).r;
    let b=textureSampleLevel(heights,tile,uv,min(i+1,13),0.).r;
    return mix(a,b,f);
}
// Compass heading of the view.
fn mapped(p:vec2f)->vec2f { let c=cos(g.p[6].w); let s=sin(g.p[6].w); return vec2f(p.x*c-p.y*s,p.x*s+p.y*c); }
fn ground(p:vec3f,fine:bool)->f32 {
    // Local y of the mountain surface. The range rides up with us, so it is measured
    // from our own summit; the cloud and the sea are what fall away.
    let q=mapped(p.xz);
    var uv=q/SPAN+0.5; uv.y=clamp(uv.y,0.002,0.998);
    let r2=dot(p.xz,p.xz); let away=sqrt(r2);
    var h=0.;
    if(away<5200.) {
        // Close by, single cells of the simulation would show. Read a small disc instead.
        let e=mix(1.7,0.6,smoothstep(3400.,5200.,away))/2048.;
        h=(layerHeight(uv+vec2f(e,e*0.4))+layerHeight(uv+vec2f(-e*0.4,e))+layerHeight(uv+vec2f(-e,-e*0.4))+layerHeight(uv+vec2f(e*0.4,-e)))*0.25-PIN;
    } else { h=layerHeight(uv)-PIN; }
    // Two parallel ranges, one on each side, from other parts of the same simulation.
    if(away>3500.) {
        let side=select(-1.,1.,uv.y>0.5);
        let twin=layerHeight(vec2f(uv.x+select(0.71,0.36,side>0.),uv.y-side*0.225))-PIN-350.-900.*(1.-smoothstep(3500.,8000.,away));
        h=smax(h,twin,160.);
    }
    // Outlying ridges start late and tear upward to catch us.
    if(g.p[5].w<1.16 && away>900.) {
        let order=soft3(vec3f(q/21000.,0.55));
        let late=smoothstep(900.,5200.,away)*(1.-smoothstep(order*0.75,order*0.75+0.42,g.p[5].w));
        h-=late*(2600.+900.*order);
    }
    h-=520.*smoothstep(150.,1000.,away);
    if(fine) {
        let a=soft3(vec3f(q/2300.,0.31))-0.5; let b=soft3(vec3f(q/520.,0.63))-0.5;
        let c=1.-abs(soft3(vec3f(q/900.,0.12))*2.-1.);
        h+=(a*120.+b*20.+(c-0.7)*60.)*smoothstep(0.,400.,away);
    }
    let cap=-40.-0.66*min(away,950.)-150.*(1.-exp(-away/800.));
    h=-smax(-h,-cap,110.);
    return h-r2/(2.*EARTH);
}
fn groundNormal(p:vec3f,e:f32)->vec3f {
    let h=ground(p,true);
    return unit(vec3f(h-ground(p+vec3f(e,0.,0.),true),e,h-ground(p+vec3f(0.,0.,e),true)));
}
fn marchRange(ro:vec3f,rd:vec3f,limit:f32)->f32 {
    // ground() is capped below our feet, and lower still past the first kilometre.
    if(rd.y>-0.001) { return -1.; }
    var t=max(30.,(-34.-ro.y)/rd.y); if(rd.y>-0.55) { t=max(t,(-700.-ro.y)/rd.y); }
    if(t>limit) { return -1.; }
    var last=t; var gap=0.;
    for(var i=0;i<190;i+=1) {
        let p=ro+rd*t; let d=p.y-ground(p,d_close(gap,t));
        if(d<0.0012*t) {
            // One secant step lands on the ridge line instead of inside it.
            return mix(last,t,clamp(gap/max(gap-d,0.001),0.,1.));
        }
        last=t; gap=d;
        t+=max(d*mix(0.27,0.42,smoothstep(900.,4500.,t)),0.0018*t+1.);
        if(t>limit || (rd.y>0. && p.y+g.p[0].x>9400.)) { break; }
    }
    return -1.;
}
fn d_close(gap:f32,t:f32)->bool { return gap<420.; }
fn rangeShadow(p:vec3f,l:vec3f)->f32 {
    if(l.y<0.) { return 0.; }
    var t=45.+45.*jitter2(5.).x; var lit=1.;
    for(var i=0;i<22;i+=1) {
        let q=p+l*t; let d=q.y-ground(q,false);
        lit=min(lit,0.5+0.5*d/(0.014*t+6.));
        if(lit<0.02 || q.y>-34. || (q.y>-690. && dot(q.xz,q.xz)>1.1e6)) { break; }
        t+=max(d*0.75,75.+t*0.10);
    }
    return smoothstep(0.,1.,clamp(lit,0.,1.));
}
fn rangeColour(p:vec3f,rd:vec3f,t:f32)->vec3f {
    let n=groundNormal(p,max(mix(88.,38.,smoothstep(1500.,6000.,t)),t*0.0026));
    let broad=groundNormal(p,220.);
    let alt=p.y+g.p[0].x+drop_(p); let q=mapped(p.xz);
    let fallen=vec3f(p.x,p.y*0.30,p.z); let grit=soft3(fallen/330.); let grain=soft3(fallen/88.);
    // Beds you can follow from peak to peak, like the Yellow Band.
    let s=alt+260.*(soft3(vec3f(q/14000.,0.4))-0.5)+q.x*0.03;
    let bed=soft3(vec3f(0.21,s/1500.,0.77)); let thin=soft3(vec3f(0.6,s/310.,0.1));
    var rock=mix(vec3f(0.075,0.072,0.076),vec3f(0.20,0.165,0.130),smoothstep(0.35,0.7,bed));
    rock=mix(rock,vec3f(0.36,0.26,0.15),smoothstep(0.60,0.72,thin)*0.55);
    rock*=0.55+0.9*grit; rock*=0.75+0.5*grain;
    let line=g.p[4].w+700.*(grit-0.5)+500.*(broad.z);
    let hold=mix(n.y,broad.y,0.55)+0.10*(grit-0.5)+0.04*(grain-0.5);
    let snow=smoothstep(line-250.,line+500.,alt)*smoothstep(0.42,0.60,hold);
    // Ice settles where the valleys gather it.
    var bowl=0.;
    for(var i=0;i<6;i+=1) { let a=f32(i)*1.0472; bowl+=ground(p+vec3f(cos(a),0.,sin(a))*900.,false); }
    bowl=bowl/6.-p.y;
    let ice=smoothstep(90.,330.,bowl)*smoothstep(line-1500.,line-300.,alt)*smoothstep(0.60,0.80,broad.y);
    let flow=0.5+0.5*sin(bowl*0.045+soft3(vec3f(q/1900.,0.8))*14.);
    var base=mix(rock,vec3f(0.80,0.85,0.92),snow);
    base=mix(base,mix(vec3f(0.30,0.40,0.47),vec3f(0.72,0.80,0.86),flow),ice*0.85);
    let white=max(snow,ice);
    let ndl=dot(n,KEY);
    var lit=0.;
    if(ndl>0.) { lit=rangeShadow(p+n*8.,KEY)*ndl; }
    lit*=cloudShade(p);
    let sheen=pow(sat(dot(reflect(rd,n),KEY)),14.)*white*0.35;
    let hollow=mix(1.,0.45,sat(bowl/700.));
    let amb=(SKYC*(0.55+0.45*n.y)+LOWC*(0.5-0.35*n.y))*hollow;
    // Snow lets a little light through where it curls over a ridge.
    let wrap=white*0.10*sat(dot(broad,KEY)+0.35);
    return base*(KEYC*(lit+wrap*cloudShade(p))+amb)+KEYC*lit*sheen;
}

// ---------------------------------------------------------------- cloud
fn cloud(p:vec3f,rich:bool)->f32 {
    let base=g.p[3].x; let top=g.p[3].y; let drift=g.p[3].z;
    let alt=p.y+g.p[0].x+drop_(p);
    let q0=p.xz+vec2f(drift*420.,drift*130.);
    let big=tex3(vec3f(q0/31000.,0.13+drift*0.002)); let roll=big.b;
    // Turned and warped, so the tile never lines up with the view.
    let q=vec2f(q0.x*0.788-q0.y*0.616,q0.x*0.616+q0.y*0.788)+(big.gb-0.5)*7000.;
    let h=(alt-base)/(top-base+(roll-0.5)*2600.);
    if(h<0. || h>1.) { return 0.; }
    let profile=smoothstep(0.,0.12,h)*smoothstep(1.,0.50,h);
    let shape=tex3(vec3f(q.x,alt*1.25+drift*26.,q.y)/7600.);
    let field=shape.r*0.62+shape.g*0.38+(roll-0.5)*0.7;
    let cover=g.p[0].w;
    var d=field*mix(0.75,1.,profile)-(1.-cover*profile);
    if(d<=0.) { return 0.; }
    if(rich) {
        let e=tex3(vec3f(q.x+drift*30.,alt*1.1+drift*60.,q.y)/1250.);
        d-=(1.-e.g)*0.30*(1.-sat(d*1.6))+(1.-e.b)*0.10;
    }
    return sat(d*2.6);
}
fn cloudShade(p:vec3f)->f32 {
    if(KEY.y<=0.01) { return 0.; }
    let alt=p.y+g.p[0].x+drop_(p); let mid=mix(g.p[3].x,g.p[3].y,0.55);
    if(alt>mid) { return 1.; }
    let q=p+KEY*((mid-alt)/max(KEY.y,0.08));
    return mix(1.,0.10,smoothstep(0.05,0.5,cloud(q,false)));
}
struct Veil { glow:vec3f, clear:f32, depth:f32 }
fn marchCloud(ro:vec3f,rd:vec3f,limit:f32,dither:f32)->Veil {
    let low=g.p[3].x-g.p[0].x; let high=g.p[3].y-g.p[0].x+1100.;
    // Enter and leave the shell, bent with the Earth: y + r^2/2R = level.
    var t0=0.; var t1=limit;
    let k=(1.-rd.y*rd.y)/(2.*EARTH);
    let dh=rd.y*rd.y-4.*k*(ro.y-high); let dl=rd.y*rd.y-4.*k*(ro.y-low);
    if(ro.y>high) {
        if(dh<0. || rd.y>0.) { return Veil(vec3f(0.),1.,limit); }
        t0=(-rd.y-sqrt(dh))/(2.*k);
        if(dl>0.) { t1=min(t1,(-rd.y-sqrt(dl))/(2.*k)); } else { t1=min(t1,(-rd.y+sqrt(dh))/(2.*k)); }
    } else if(ro.y<low) {
        t0=(-rd.y+sqrt(max(dl,0.)))/(2.*k); t1=min(t1,(-rd.y+sqrt(max(dh,0.)))/(2.*k));
    } else {
        t1=min(t1,(-rd.y+sqrt(max(dh,0.)))/(2.*k));
        if(rd.y<0. && dl>0.) { t1=min(t1,(-rd.y-sqrt(dl))/(2.*k)); }
    }
    t1=min(t1,140000.);
    if(t0>=t1) { return Veil(vec3f(0.),1.,limit); }
    let inside=ro.y>low && ro.y<high;
    let c=dot(rd,KEY);
    let phase=hg(c,0.72)*0.55+hg(c,0.25)*0.35+hg(c,-0.25)*0.25;
    var t=t0+dither*(14.+0.010*t0); var clear=1.; var glow=vec3f(0.); var depth=0.; var weight=0.0001;
    var empty=0.;
    for(var i=0;i<92;i+=1) {
        if(t>t1 || clear<0.012) { break; }
        let p=ro+rd*t;
        var d=cloud(p,true);
        // Torn vapour whips past while we are inside.
        if(inside && t<260.) { d*=0.25+1.5*smoothstep(0.38,0.66,soft3(vec3f(p.x/34.,(p.y+g.p[0].x)/95.,p.z/34.))*0.6+soft3(vec3f(p.x/9.,(p.y+g.p[0].x)/40.,p.z/9.))*0.4); }
        var dt=16.+0.0085*min(t,9000.)+0.0045*max(t-9000.,0.); if(inside && t<900.) { dt=6.+0.05*t; }
        if(d>0.003) {
            empty=0.;
            var tau=0.; var s=45.;
            for(var j=0;j<4;j+=1) { tau+=cloud(p+KEY*s*(0.7+0.6*dither),j<2)*s; s*=2.3; }
            tau*=0.011;
            let alt=p.y+g.p[0].x+drop_(p);
            let up=sat((alt-g.p[3].x)/(g.p[3].y-g.p[3].x));
            let direct=exp(-tau)*phase*6.2+exp(-tau*0.22)*0.42+exp(-tau*0.06)*0.10;
            let powder=1.-0.65*exp(-d*7.);
            let l=KEYC*direct*powder+SKYC*(0.22+0.9*up*up)+LOWC*0.18;
            let sigma=d*0.020;
            let a=1.-exp(-sigma*dt);
            glow+=clear*a*l*0.92; depth+=clear*a*t; weight+=clear*a; clear*=1.-a;
        } else { empty+=1.; dt*=1.+min(empty,5.)*(0.30+0.30*dither); }
        t+=dt;
    }
    return Veil(glow,clear*smoothstep(0.010,0.06,clear),depth/weight);
}

// ---------------------------------------------------------------- escarpment and sea
fn coast(p:vec3f)->f32 {
    // Positive inland. A headland on our left swings round into a far wall.
    let near=-p.x-34.+0.25*p.z+46.*sin(p.z/190.+0.6)+17.*sin(p.z/67.);
    let far=dot(p.xz-vec2f(-700.,-1500.),vec2f(-0.40,-0.916))+150.*sin(p.x/520.+1.)+55.*sin(p.x/173.);
    return smax(near,far,260.);
}
fn folded(p:vec3f)->f32 {
    // Bed number at a point on the face, bent by the same folds we saw forming.
    let w=p.x*0.8-p.z*0.6;
    return p.y+g.p[0].x+70.*sin(w/310.+p.y/420.)+26.*sin(w/97.+1.3+p.y/160.)+w*0.09;
}
fn cliffTop(p:vec3f,e:f32)->f32 {
    let q=mapped(p.xz)*3.2;
    let h=textureSampleLevel(heights,tile,q/SPAN+vec2f(0.61,0.47),5,0.).r;
    let grow=smoothstep(0.,900.,g.p[0].x);
    let far=smoothstep(300.,2600.,length(p.xz));
    return -1.2+(soft3(vec3f(p.xz/240.,0.2))-0.62)*16.*smoothstep(20.,160.,length(p.xz))
        +far*(0.06*soft(e,80.)+h*0.17*smoothstep(40.,1500.,e))*(0.30+0.9*grow);
}
fn cliff(p:vec3f)->vec2f {
    var e=coast(p);
    if(p.y>900.) { return vec2f(p.y-600.,e); }
    // Tiers: no detail can reach further than these margins, so far rays stay cheap.
    if(e<-175.) { return vec2f((-e-152.)*0.72,e); }
    let big=soft3(vec3f(p.x,p.y*0.25,p.z)/760.)-0.5;
    if(e+big*190.<-75.) { return vec2f((-e-big*190.-56.)*0.70,e+big*190.); }
    let s=folded(p); let mid=soft3(vec3f(p.x,p.y*0.35,p.z)/210.)-0.5;
    let ledge=fine3(vec3f(0.3,s/240.,0.6))-0.5;
    // Detail finer than a pixel is not worth asking for.
    var ledge2=0.; var small=0.;
    if(dot(p.xz,p.xz)<1.2e7) { ledge2=fine3(vec3f(0.7,s/62.,0.2))-0.5; small=soft3(p/64.)-0.5; }
    e+=big*190.+mid*62.+ledge*22.+ledge2*7.+small*15.-0.10*(p.y+g.p[0].x*0.4);
    if(e<-12.) { return vec2f(-e*0.62,e); }
    return vec2f(max(-e*0.62,(p.y-cliffTop(p,e))*0.8),e);
}
fn pour(p:vec3f)->f32 {
    // Where the drained sea still runs off the edge. Broad sheets thin to threads.
    let w=p.x*0.8-p.z*0.6;
    let a=soft3(vec3f(w/1300.,0.21,0.43)); let b=soft3(vec3f(w/240.,0.83,0.13));
    let c=soft3(vec3f(w/70.,0.4,0.9));
    let need=mix(0.70,0.36,g.p[3].w);
    return smoothstep(need,need+0.07,a*0.5+b*0.34+c*0.16);
}
fn seaNormal(p:vec3f,t:f32)->vec3f {
    let a=T*0.05; let k=1./(1.+t/2600.);
    let x=soft3(vec3f(p.x/260.+a,p.z/260.,a))-soft3(vec3f(p.x/260.+a+0.02,p.z/260.,a));
    let z=soft3(vec3f(p.x/260.+a,p.z/260.,a))-soft3(vec3f(p.x/260.+a,p.z/260.+0.02,a));
    let q=vec3f(p.x/34.,p.z/34.,a*4.);
    let x2=soft3(q)-soft3(q+vec3f(0.02,0.,0.)); let z2=soft3(q)-soft3(q+vec3f(0.,0.02,0.));
    return unit(vec3f((x*2.2+x2*2.0)*k,1.,(z*2.2+z2*2.0)*k));
}
fn skyLight(rd:vec3f)->vec3f {
    // Cheap reflected sky: cloud underside with the bright gap below it.
    let glow=pow(sat(dot(rd,KEY)),5.);
    let gap=exp(-sq((rd.y-0.09)/0.12));
    return SKYC*0.8+LOWC*gap*1.5+KEYC*glow*0.30;
}
struct Land { colour:vec3f, t:f32, mist:f32 }
fn escarpment(ro:vec3f,rd:vec3f,dither:f32)->Land {
    let sea=-g.p[0].x;
    if(rd.y>0.30) { return Land(vec3f(-1.),1e6,0.); }
    var limit=26000.;
    if(rd.y<-0.0005) { limit=min(limit,(sea-ro.y)/rd.y); }
    var t=9.+dither*2.; var mist=0.; var hit=false; var e=0.;
    for(var i=0;i<104;i+=1) {
        let p=ro+rd*t; let c=cliff(p); e=c.y;
        if(c.x<0.0011*t+0.05) { hit=true; break; }
        let dt=max(c.x*0.86,0.011*t+0.8);
        // Spray hangs where water falls and where it lands.
        let wall=exp(-max(-c.y-20.,0.)/(110.+0.03*t)); let up=p.y-sea;
        let thick=(wall*0.0021*exp(-up/70.)*exp(-t/2600.)+0.00010*exp(-up/30.)*exp(-t/900.))*g.p[3].w*smoothstep(60.,-30.,p.y);
        if(thick>0.00004) {
            let turned=vec2f(p.x*0.77-p.z*0.64,p.x*0.64+p.z*0.77);
            let billow=soft3(vec3f(turned.x/460.,p.y/300.-T*0.05,turned.y/460.+T*0.02));
            let billow2=soft3(vec3f(turned.y/117.,p.y/90.-T*0.16,turned.x/117.));
            mist+=min(dt,limit-t)*thick*sat(billow*2.4+billow2-1.05)*1.5;
        }
        t+=dt; if(t>limit) { break; }
    }
    if(hit) {
        let p=ro+rd*t; let h=max(0.6,t*0.0016);
        let c=cliff(p).x;
        let n=unit(vec3f(cliff(p+vec3f(h,0.,0.)).x-c,cliff(p+vec3f(0.,h,0.)).x-c,cliff(p+vec3f(0.,0.,h)).x-c));
        let s=folded(p); let grain=soft3(p/38.); let coarse=soft3(p/170.);
        var rock=strataColour(s/34.)*(0.45+0.85*grain)*(0.6+0.7*coarse);
        // Fresh from the sea: black where it runs, green where it lived.
        rock=mix(rock*0.42,vec3f(0.020,0.032,0.018),0.45*smoothstep(0.45,0.7,coarse)*sat(n.y+0.5));
        let deep=cliffTop(p,e)-p.y;
        let w=p.x*0.8-p.z*0.6;
        let fall=pour(p)*smoothstep(-2.,8.,deep);
        let speed=T*62.;
        let thread=soft3(vec3f(w/46.,(p.y+speed)/330.,0.4)); let thread2=soft3(vec3f(w/15.,(p.y+speed*1.15)/120.,0.8));
        let foam=fall*smoothstep(0.30,0.62,thread*0.6+thread2*0.5+0.10*exp(-deep/60.));
        var lit=0.;
        let ndl=dot(n,KEY);
        if(ndl>0.) {
            lit=ndl; var q=4.;
            for(var i=0;i<14;i+=1) { let d=cliff(p+n*2.+KEY*q).x; lit=min(lit,ndl*sat(0.5+d/(0.05*q+1.))); q+=max(d*0.8,6.+q*0.25); }
        }
        let gloss=pow(sat(dot(unit(KEY-rd),n)),42.)*1.6;
        var col=rock*(KEYC*lit+SKYC*(0.6+0.4*n.y)+LOWC*0.45)+KEYC*lit*gloss*0.16;
        let through=0.35+0.5*sat(dot(rd,KEY));
        col=mix(col,vec3f(0.86,0.92,0.95)*(KEYC*(lit*0.50+through*0.20)*(0.55+0.9*thread2)+SKYC*1.0+LOWC*0.4),foam*0.94);
        return Land(col,t,mist);
    }
    if(rd.y<-0.0005 && limit<25999.) {
        let p=ro+rd*limit; let n=seaNormal(p,limit);
        let v=-rd; let f=0.02+0.98*pow(1.-sat(dot(n,v)),5.)*0.75;
        let r=reflect(rd,n); let shore=coast(p);
        let churn=soft3(vec3f(p.x/140.+T*0.03,p.z/140.,T*0.05)); let lace=soft3(vec3f(p.x/29.,p.z/29.+T*0.1,T*0.08));
        let foam=sat(exp(-max(-shore-50.,0.)/170.)*g.p[3].w*1.5+0.10)*smoothstep(0.42,0.66,churn*0.6+lace*0.5);
        var col=vec3f(0.006,0.030,0.034)*(SKYC*2.+KEYC*0.4)+skyLight(vec3f(r.x,abs(r.y),r.z))*f;
        let half_=unit(KEY+v); col+=KEYC*pow(sat(dot(n,half_)),260.)*9.*f*4.;
        col=mix(col,vec3f(0.55,0.72,0.76)*(KEYC*0.09+SKYC*0.8),foam);
        return Land(col,limit,mist);
    }
    return Land(vec3f(-1.),1e6,mist);
}
fn strataColour(s:f32)->vec3f {
    // Same order of beds as the descent.
    let k=fract(s*0.125)*8.; let i=u32(k);
    let c=array<vec3f,8>(vec3f(0.30,0.27,0.20),vec3f(0.46,0.32,0.15),vec3f(0.17,0.18,0.17),vec3f(0.42,0.17,0.085),
        vec3f(0.58,0.50,0.36),vec3f(0.12,0.14,0.16),vec3f(0.36,0.24,0.14),vec3f(0.28,0.31,0.30));
    return mix(c[i],c[(i+1u)%8u],smoothstep(0.86,1.,fract(k)));
}

// ---------------------------------------------------------------- the slab we ride
fn bed(p:vec3f,edge:f32,y0:f32,y1:f32,r:f32)->f32 {
    let q=vec2f(edge,abs(p.y-(y0+y1)*0.5)-(y1-y0)*0.5)+r;
    return length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.)-r;
}
fn blocks(x:f32)->f32 {
    // Stepped noise with short ramps: broken edges without tears in the distance field.
    let i=floor(x); let f=smoothstep(0.24,0.76,x-i);
    return mix(fract(i*0.618034),fract((i+1.)*0.618034),f)-0.5;
}
// Everything the bedding plane still holds: our disc, two smaller ones, two lengths of the
// same stem and a hairline that runs through stone and fossil alike. q is in disc radii,
// x right and y toward the lens. Returns height above the stone, how much is fossil, petals.
fn piece(q:vec2f,at:vec2f,size:f32,turn:f32,cover:vec2f,keep:f32)->vec3f {
    let o=(q-at)/size; if(dot(o,o)>1.7) { return vec3f(0.); }
    let c=cos(turn); let s=sin(turn); let u=vec2f(c*o.x-s*o.y,-(s*o.x+c*o.y));
    // Stone still laps over one side.
    let lap=smoothstep(keep-0.10,keep+0.10,dot(o,cover)+(soft3(vec3f(o*0.55,size))-0.5)*0.62);
    let mask=(1.-smoothstep(0.93,1.01,discReach(u)))*(1.-lap); let disc=starDisc(u);
    return vec3f((-0.036+disc.x*0.128)*size*mask-0.030*size*exp(-sq((discReach(u)-1.)/0.035))*(1.-lap),mask,disc.y*mask);
}
fn stem(q:vec2f,at:vec2f,along:vec2f,half_:f32,wide:f32)->vec3f {
    let o=q-at; let s=dot(o,along); let c=dot(o,vec2f(-along.y,along.x))+0.05*sin(s*1.6);
    let w=wide*(1.+0.06*sin(s*5.1)); if(abs(s)>half_*1.2 || abs(c)>w*1.3) { return vec3f(0.); }
    let ends=1.-smoothstep(half_*0.90,half_,abs(s)+(soft3(vec3f(q*0.6,0.4))-0.5)*0.7);
    let round_=sqrt(max(1.-sq(c/w),0.)); let joint=abs(fract(s/(wide*0.62)+0.08*sin(c*9.))-0.5);
    let mask=ends*smoothstep(0.05,0.30,round_);
    return vec3f((round_*0.42*w-0.16*w-0.10*w*smoothstep(0.16,0.02,joint)*round_)*mask,mask*0.9,smoothstep(0.05,0.2,joint)*mask*0.6);
}
fn fossil(q:vec2f)->vec3f {
    var f=piece(q,vec2f(0.),1.,0.262,vec2f(0.64,0.77),0.80);
    if(dot(q,q)>1.) {
        f+=piece(q,vec2f(3.45,-1.30),0.54,1.9,vec2f(0.8,-0.6),0.42);
        f+=piece(q,vec2f(-2.35,1.78),0.38,0.7,vec2f(-0.6,0.8),0.50);
        f+=stem(q,vec2f(-3.85,-1.05),vec2f(0.90,-0.436),1.15,0.27);
        f+=stem(q,vec2f(2.75,1.72),vec2f(0.94,0.342),0.80,0.22);
    }
    let line=q.y-0.50+0.36*q.x+(soft3(vec3f(q.x*0.16,0.3,0.6))-0.5)*1.5+(soft3(vec3f(q.x*0.9,0.7,0.2))-0.5)*0.16;
    f.x-=0.022*exp(-sq(line/0.016));
    return f;
}
fn slab(p:vec3f,fine:bool)->f32 {
    let far=length(p.xz);
    let a=soft3(vec3f(p.x/9.,0.13,p.z/9.))-0.5; let b=soft3(vec3f(p.x/2.3,p.y/7.,p.z/2.3))-0.5;
    // Broken along two joint sets, so the lip steps instead of waving.
    let jx=p.x*0.93+p.z*0.36; let step_=blocks(jx/0.86+a*3.);
    let lip=-p.z-3.1-0.18*p.x+a*2.2+step_*0.85+b*0.55;
    var d=bed(p,lip,-0.34,0.,0.035);
    d=min(d,bed(p,lip-0.34+b*0.5+step_*0.3,-0.80,-0.37,0.05));
    d=min(d,bed(p,lip-0.16-b*0.6,-1.15,-0.83,0.04));
    d=min(d,bed(p,lip-0.75+b*0.8-step_*0.5,-2.1,-1.18,0.07));
    d=min(d,bed(p,lip-1.3+b*1.2,-5.0,-2.14,0.09));
    // Two higher beds survive on the left and one low one on the right.
    let jz=p.z*0.93-p.x*0.36; let chip=blocks(jz/0.7+a*4.);
    let up=p.x+2.15+0.30*p.z*0.5+b*0.8+chip*0.55;
    d=min(d,bed(p,max(up,lip+0.35),0.015,0.27,0.03));
    d=min(d,bed(p,max(up+0.62-step_*0.3,lip+0.9),0.285,0.64,0.045));
    let right=-p.x+2.5-0.55*p.z*0.4+b*0.9+chip*0.6;
    d=min(d,bed(p,max(right,lip+0.55),0.015,0.19,0.03));
    if(d<0.35) {
        // Joints, pitting and grit. Quiet around the star.
        let near=length(p.xz-g.p[6].xy); let calm=smoothstep(0.03,0.30,near);
        let c1=abs(fract(jx/1.72+a*1.5)-0.5)*1.72; let c2=abs(fract(jz/2.6+0.31+b*0.25)-0.5)*2.6;
        let crack=max(exp(-sq(c1/0.012)),exp(-sq(c2/0.010)));
        d+=crack*0.035*calm;
        d+=(soft3(vec3f(p.x,p.y*1.5,p.z)/1.35)-0.5)*0.060*mix(0.25,1.,calm);
        d+=(soft3(vec3f(p.x,p.y*1.05,p.z)/0.33)-0.5)*0.015*mix(0.35,1.,calm);
        if(fine) {
            d+=(soft3(p/0.085)-0.5)*0.0055*mix(0.5,1.,calm);
            d+=(soft3(p/0.021)-0.5)*0.0017;
            let far_=length(p.xz-g.p[6].xy)/0.0125;
            if(far_<16.) {
                // The bedding plane is worn level with what it holds.
                let level=p.y+(soft3(p/0.061)-0.5)*0.0017+(soft3(p/0.0170)-0.5)*0.00036+(fine3(p/0.019)-0.5)*0.00011;
                d=mix(level,d,smoothstep(3.,15.,far_));
                if(far_<7.5) { d-=fossil((p.xz-g.p[6].xy)/0.0125).x*0.0125; }
            }
        }
    }
    return d;
}
fn slabNormal(p:vec3f,e:f32)->vec3f {
    let k=vec2f(1.,-1.);
    return unit(k.xyy*slab(p+k.xyy*e,true)+k.yyx*slab(p+k.yyx*e,true)+k.yxy*slab(p+k.yxy*e,true)+k.xxx*slab(p+k.xxx*e,true));
}
fn marchSlab(ro:vec3f,rd:vec3f)->f32 {
    var t=0.02;
    if(ro.y>0.72) { if(rd.y>-0.01) { return -1.; } t=max(t,(0.70-ro.y)/rd.y); if(t>13.) { return -1.; } }
    for(var i=0;i<150;i+=1) {
        let p=ro+rd*t; let d=slab(p,true);
        if(d<0.00035*t+0.00004) { return t; }
        // Broken edges change faster than distance does, so step carefully there.
        t+=d*select(0.62,0.34,p.z<-2.3 || p.x<-1.6 || p.x>2.1); if(t>13. || p.z<-6.8 || p.y<-5.2 || (p.y>1.2 && rd.y>0.)) { break; }
    }
    return -1.;
}
fn film(p:vec3f)->vec3f {
    // Seawater leaving over the lip: x,z slope and foam.
    let f=vec3f(p.x*1.5,p.z*0.42+T*1.45,p.y*0.8+T*0.12);
    let a=tex3(f*0.52); let b=tex3(f*1.7+0.3);
    let x=soft3(f*0.52+vec3f(0.02,0.,0.))-a.b+(soft3(f*1.7+vec3f(0.32,0.3,0.3))-b.b)*0.7;
    let z=soft3(f*0.52+vec3f(0.,0.02,0.))-a.b+(soft3(f*1.7+vec3f(0.3,0.32,0.3))-b.b)*0.7;
    let c=tex3(f*vec3f(4.4,2.2,2.)+0.7);
    return vec3f(x,z,smoothstep(0.56,0.66,a.b*0.42+b.b*0.36+c.b*0.26));
}
fn slabColour(p:vec3f,rd:vec3f,t:f32)->vec3f {
    let e=max(0.0011*t,0.00012);
    var n=slabNormal(p,e);
    let wet=g.p[4].x; let frost=g.p[4].y;
    let a=soft3(p/0.9); let b=soft3(p/0.17); let c=soft3(p/0.034);
    var rock=mix(vec3f(0.120,0.122,0.124),vec3f(0.30,0.285,0.255),smoothstep(0.35,0.68,a*0.6+b*0.4));
    rock=mix(rock,strataColour(p.y*5.+0.4*a+3.2)*0.75,smoothstep(0.75,0.35,n.y)*0.65);
    rock*=0.62+0.8*c*0.6+0.35*b;
    // Shell hash: pale crumbs of other lives.
    let g1=floor(p.xz/0.055); let crumb=hash(g1); let off=fract(p.xz/0.055)-0.5-(vec2f(hash(g1+3.),hash(g1+7.))-0.5)*0.5;
    rock=mix(rock,vec3f(0.42,0.39,0.33),(1.-smoothstep(0.08,0.14,length(off*vec2f(1.,1.+2.*crumb))))*step(0.80,crumb)*0.7*sat(n.y));
    let q=(p.xz-g.p[6].xy)/0.0125; let r=length(q); var held=vec3f(0.);
    if(r<7.5) { held=fossil(q); }
    let on=held.y; let near_=1.-smoothstep(18.,34.,r);
    if(near_>0.) {
        // Fine grey limestone, full of broken shell.
        let m=soft3(p/0.028); let id=floor(p.xz/0.0031); let k=hash(id);
        let o=fract(p.xz/0.0031)-0.5-(vec2f(hash(id+2.),hash(id+6.))-0.5)*0.5; let w=k*40.;
        let u=vec2f(o.x*cos(w)-o.y*sin(w),(o.x*sin(w)+o.y*cos(w))*(1.6+2.*k));
        var grey=mix(vec3f(0.056,0.081,0.122),vec3f(0.100,0.140,0.198),smoothstep(0.30,0.70,m))*(0.62+0.76*soft3(p/0.0062));
        grey=mix(grey,vec3f(0.20,0.235,0.275),step(0.74,k)*(1.-smoothstep(0.14,0.24,length(u)))*0.75);
        rock=mix(rock,grey,near_);
    }
    rock=mix(rock,mix(vec3f(0.150,0.172,0.190),vec3f(0.500,0.540,0.545),held.z)*(0.74+0.52*soft3(p/0.0075)),on);
    // Occlusion from the slab itself.
    var ao=1.; for(var i=1;i<5;i+=1) { let h=0.018*f32(i*i)*(0.3+min(t,1.)); ao-=max(h-slab(p+n*h,false),0.)*0.55/(h*4.)*1.4; }
    ao=clamp(ao,0.12,1.);
    // Frost first in the cracks and on what faces the sky. Wind keeps the star's bed barer.
    let edge_=0.45+1.1*soft3(vec3f(p.xz/0.31,0.15));
    // The wind has scoured one patch. Snow holds on in tatters round its edge.
    let tatter=(edge_-1.)*0.12+(soft3(vec3f(p.xz/0.115+3.,0.4))-0.5)*0.22+(soft3(vec3f(p.xz/0.034,0.8))-0.5)*0.115+(soft3(vec3f(p.xz/0.0125,0.2))-0.5)*0.05;
    let bare=smoothstep(0.016,-0.016,length((p.xz-g.p[6].xy)*vec2f(0.72,1.))-0.185+tatter);
    let low=smoothstep(0.0012,-0.0016,p.y)*bare;
    let hold=sat(n.y*1.25-0.2)*0.55+0.62*b+0.36*a+0.22*c;
    var hoar=smoothstep(1.28-0.36*frost,1.44-0.34*frost,hold+(1.-ao)*0.45+0.30*(soft3(vec3f(p.xz/0.62,0.35))-0.5))*smoothstep(0.,0.25,frost);
    // Two rotated scales, so no tile of the noise can be seen repeating.
    let turned=vec2f(p.x*0.80-p.z*0.60,p.x*0.60+p.z*0.80);
    let feather=soft3(vec3f(turned*9.3,0.4))*0.42+soft3(vec3f(p.xz*31.,0.62))*0.33+fine3(vec3f(turned*118.,0.7))*0.25;
    // Beside the fossil it only holds in grooves and in a few sheltered patches.
    let groove=smoothstep(0.004,-0.040,held.x)*smoothstep(7.,5.,r);
    hoar=mix(hoar,smoothstep(0.590,0.71,feather+0.085*groove+low*0.03+(1.-ao)*0.20)*0.78*frost,bare);
    rock=mix(rock*(1.-0.66*wet),vec3f(0.74,0.80,0.88),hoar);
    let ndl=dot(n,KEY); var lit=0.;
    if(ndl>0. && KEY.y>-0.03) {
        var s=0.004+0.004*t; lit=1.; let l=unit(vec3f(KEY.x,max(KEY.y,0.055),KEY.z));
        for(var i=0;i<26;i+=1) { let d=slab(p+n*0.0015+l*s,s<0.12); lit=min(lit,sat(0.5+d/(0.07*s+0.0006))); if(lit<0.02) { break; } s+=clamp(d*0.9,0.004+s*0.12,0.5); if(s>5.) { break; } }
        lit*=ndl;
    }
    let shadeCloud=cloudShade(vec3f(0.,2.,0.));
    var col=rock*(KEYC*lit*shadeCloud+(SKYC*(0.5+0.5*n.y)+LOWC*(0.55-0.25*n.y))*ao);
    // Ice crystals catch the light one at a time.
    let grain_=p/0.00085; let cell=floor(grain_); let o=length(fract(grain_)-0.5);
    let tilt=unit(n+(vec3f(h3(cell+3.),h3(cell+5.),h3(cell+9.))-0.5)*1.1);
    let spark=step(0.93,h3(cell))*hoar*smoothstep(0.42,0.10,o)*smoothstep(1.2,0.25,t);
    col+=KEYC*spark*pow(sat(dot(unit(KEY-rd),tilt)),18.)*2.;
    let dawn=select(0.,g.p[6].z,g.p[0].x>8000.);
    if(dawn>0.001) {
        // The first ray of the day comes in almost flat and finds the relief.
        let l=unit(vec3f(-0.62,0.27,-0.74)); let nl=dot(n,l); var s=0.0006; var see=1.;
        for(var i=0;i<30;i+=1) { let d=slab(p+n*0.0002+l*s,true); see=min(see,sat(0.5+d/(0.05*s+0.00012))); if(see<0.02) { break; } s+=clamp(d*0.8,0.0004+s*0.10,0.3); if(s>2.) { break; } }
        // It arrives as a streak between two far ridges, then slowly opens.
        let off=p.xz-g.p[6].xy; let across=dot(off,unit(vec3f(-l.z,0.,l.x)).xz)+0.006*sin(dot(off,l.xz)*24.);
        let ahead=dot(off,unit(vec3f(l.x,0.,l.z)).xz); let front=g.p[3].w;
        let wide=0.012+0.036*dawn+0.055*max(ahead,0.);
        let streak=exp(-pow(abs(across)/wide,3.))*smoothstep(front-0.05-0.06*max(front,0.),front+0.10+0.16*max(front,0.),ahead)+0.05*smoothstep(0.3,1.,dawn);
        let warm=vec3f(1.,0.57,0.26)*(0.42+0.58*dawn)*smoothstep(0.,0.03,dawn)*streak;
        col+=rock*warm*sat(nl)*see*8.0;
        col+=warm*pow(sat(dot(n,unit(l-rd))),40.)*see*0.12;
        col+=warm*spark*pow(sat(dot(unit(l-rd),tilt)),14.)*5.*see;
    }
    if(wet>0.01) {
        let w=film(p); let flat_=sat(n.y*1.6-0.45);
        let m=unit(n+vec3f(w.x,0.,w.y)*3.2*flat_*wet);
        let fr=0.025+0.975*pow(1.-sat(dot(m,-rd)),5.);
        let re=reflect(rd,m);
        col=mix(col,skyLight(unit(vec3f(re.x,abs(re.y),re.z)))*1.15,fr*wet*0.85);
        col+=KEYC*pow(sat(dot(m,unit(KEY-rd))),220.)*5.*wet*shadeCloud*sat(lit*4.+0.15);
        let sheet=w.z*flat_*smoothstep(0.30,1.,wet)*(0.15+0.85*smoothstep(-1.6,-3.4,p.z));
        col=mix(col,vec3f(0.62,0.70,0.72)*(KEYC*0.30+SKYC+LOWC*0.5),sheet*0.42);
    }
    return col;
}

// ---------------------------------------------------------------- under the surface
fn under(ro:vec3f,rd:vec3f,dither:f32)->vec3f {
    let depth=-g.p[0].x-ro.y;   // Metres of water over the lens.
    let hit=marchSlab(ro,rd); let rise=T*2.2+g.p[0].x*0.08;
    let day=exp(-depth*0.055);
    let deep=vec3f(0.002,0.016,0.020)+vec3f(0.008,0.095,0.098)*day;
    var col=deep*(0.10+0.90*sat(rd.y*1.25+0.38));
    // The surface from below, bright inside the window.
    if(rd.y>0.02) {
        let t=depth/rd.y; let q=ro.xz+rd.xz*t;
        let w=soft3(vec3f(q/9.,T*0.10))*0.6+soft3(vec3f(q/2.6,T*0.23))*0.4;
        let window=smoothstep(0.35,0.86,rd.y+(w-0.5)*0.9);
        let crest=1.-abs(soft3(vec3f(q/5.5+w*0.35,T*0.16))*2.-1.);
        col+=vec3f(0.26,0.80,0.76)*exp(-t*0.040)*(0.10+1.5*window*smoothstep(0.42,0.60,w)+3.2*window*pow(crest,14.));
        let sunSpot=pow(sat(dot(rd,unit(vec3f(0.34,0.86,-0.38)))),26.);
        col+=vec3f(1.,0.92,0.70)*sunSpot*exp(-t*0.018)*(0.8+2.6*pow(crest,5.));
    }
    // Shafts, bubbles and silt streaming down past us as the rock goes up.
    for(var i=0;i<14;i+=1) {
        let t=(f32(i)+dither)*1.05+0.25; if(hit>0. && t>hit) { break; }
        let p=ro+rd*t;
        let s=p.xz-vec2f(0.42,-0.7)*(p.y-2.);
        let shaft=smoothstep(0.50,0.72,soft3(vec3f(s/4.6,T*0.07)));
        col+=vec3f(0.035,0.115,0.105)*shaft*day*exp(-t*0.13)*1.15;
        let cloud_=tex3(vec3f(p.x/3.4,p.y/4.6+rise*0.62,p.z/3.4)); let puff=tex3(vec3f(p.x/1.1,p.y/1.7+rise*1.2,p.z/1.1));
        let froth=smoothstep(0.55,0.80,cloud_.b*0.62+puff.b*0.46+0.16*smoothstep(-8.,0.,g.p[0].x));
        col=mix(col,vec3f(0.24,0.50,0.49)*(0.05+0.42*day),froth*0.11);
    }
    for(var i=0;i<5;i+=1) {
        let k=1.6+f32(i)*1.25; let t=k; if(hit>0. && t>hit) { break; }
        let p=ro+rd*t; let c=vec2f(p.x*0.92+p.z*0.2+sin(p.y*3.+f32(i))*0.05,p.y+rise*1.8+f32(i)*3.7)/0.20;
        let id=floor(c); let r=hash(id+f32(i)*17.); let o=fract(c)-0.5-(vec2f(hash(id+2.),hash(id+4.))-0.5)*0.6;
        let size=0.012+0.055*r*r; let l=length(o);
        let ring=smoothstep(size,size*0.86,l)*(0.25+0.75*smoothstep(size*0.45,size*0.95,l));
        col+=ring*step(0.45,r)*vec3f(0.42,0.80,0.76)*(0.10+day*1.3)*exp(-t*0.10);
    }
    if(hit>0.) {
        let p=ro+rd*hit; let n=slabNormal(p,0.004*hit+0.001);
        let web=1.-abs(soft3(vec3f(p.xz/1.9,T*0.3))*2.-1.);
        let c=vec3f(0.05,0.075,0.07)*(0.5+soft3(p/0.6))*(deep*7.*sat(n.y+0.3)+vec3f(0.2,0.75,0.70)*day*pow(web,9.)*sat(n.y)*2.6);
        col=mix(col,c,exp(-hit*0.16));
    }
    return col;
}

// ---------------------------------------------------------------- everything
fn frameLight()->FrameLight {
    let A=max(g.p[0].x,0.);
    return FrameLight(air(A,unit(vec3f(0.25,0.9,0.1)),1e9,14,0.5).glow,air(A,unit(vec3f(g.p[1].x,0.10,g.p[1].z)),1e9,14,0.5).glow);
}
fn sky(ro:vec3f,rd0:vec3f)->vec3f {
    T=g.eye.w+(jitter2(7.).x-0.5)*0.0175/g.p[7].y; var rd=rd0; let j=jitter2(2.); let A=g.p[0].x;
    let mountains=g.p[0].z>0.5;
    // The waterline crosses the lens itself, top to bottom, as we come up.
    let screen=(seed/g.res.xy-0.5)*vec2f(2.,-2.);
    let slosh=0.050*sin(screen.x*3.1+T*9.)+0.030*sin(screen.x*7.3-T*13.)+(soft3(vec3f(screen.x*0.9,T*0.8,0.3))-0.5)*0.16;
    let level=(A+ro.y)*2.6-slosh+screen.y*0.55;
    if(level<0. && A<0.) { return surge(under(ro,rd,j.x)+vec3f(0.10,0.34,0.31)*exp(level*9.),g.p[5].z); }
    let wetLens=g.p[4].z*step(A,2000.);
    if(wetLens>0.001) {
        // Water sheeting down the glass bends everything behind it.
        let run=vec3f(screen.x*0.80,screen.y*0.20+T*0.85,T*0.15);
        let h=soft3(run*0.62)*0.66+soft3(run*vec3f(2.1,1.4,1.)*0.9)*0.34;
        let hx=soft3((run+vec3f(0.03,0.,0.))*0.62)*0.66+soft3((run+vec3f(0.03,0.,0.))*vec3f(2.1,1.4,1.)*0.9)*0.34;
        let hy=soft3((run+vec3f(0.,0.03,0.))*0.62)*0.66+soft3((run+vec3f(0.,0.03,0.))*vec3f(2.1,1.4,1.)*0.9)*0.34;
        let film_=smoothstep(0.62-0.42*wetLens,0.70-0.30*wetLens,h+0.10);
        rd=unit(rd+(vec3f(1.,0.,0.)*(hx-h)+vec3f(0.,1.,0.)*(hy-h))*film_*wetLens*0.9);
    }
    // Light for this instant.
    let raw=sunThrough(max(A,0.)*0.001,g.p[1].y+0.012)*g.p[1].w*0.34;
    let sunC=mix(raw,vec3f(1.,0.58,0.30)*dot(raw,vec3f(0.42,0.42,0.16)),0.45*smoothstep(0.22,0.0,g.p[1].y));
    let moonC=vec3f(0.034,0.046,0.066)*g.p[2].w;
    if(dot(sunC,vec3f(1.))>dot(moonC,vec3f(1.))) { KEY=g.p[1].xyz; KEYC=sunC; } else { KEY=g.p[2].xyz; KEYC=moonC; }
    let zenith=FRAME.a; let rim=FRAME.b;
    let above=zenith*2.6+rim*0.20+moonC*0.35;
    SKYC=mix(above,vec3f(0.80,0.98,1.16)*dot(above,vec3f(0.30,0.45,0.25)),0.42); LOWC=rim*0.55+KEYC*0.05+moonC*0.1;
    // One number carries the storm's light through the change of world inside it.
    let storm=g.p[5].y; let shroud=smoothstep(0.18,0.72,4.*storm*(1.-storm));
    let slate=mix(SKYC,vec3f(0.74,0.98,1.06)*dot(SKYC,vec3f(0.3333)),0.7)*0.50; SKYC=mix(SKYC,slate,storm); LOWC*=1.-0.55*storm;
    if(mountains) { PIN=layerHeight(vec2f(0.5)); }

    let foot=marchSlab(ro,rd);
    var col=vec3f(0.); var t=1e6; var mist=0.;
    if(foot>0.) { col=slabColour(ro+rd*foot,rd,foot); t=foot; }
    else if(shroud<0.985) {
        var hit=false;
        if(mountains) {
            t=marchRange(ro,rd,170000.);
            if(t>0.) { col=rangeColour(ro+rd*t,rd,t); hit=true; }
        } else {
            let land=escarpment(ro,rd,j.y); mist=land.mist;
            if(land.colour.x>=0.) { col=land.colour; t=land.t; hit=true; }
        }
        if(!hit) {
            t=1e6;
            let view=air(max(A,0.),rd,1e9,18,0.5);
            col=view.glow*mix(1.,mix(0.30,0.03,smoothstep(0.0,0.20,rd.y))*(0.16+0.84*pow(sat(dot(rd,KEY)),4.)),storm)+stars(rd)*view.clear*smoothstep(0.02,0.0002,dot(zenith,vec3f(0.33)))*0.075;
            if(mountains) {
                // High air: darker overhead, warmer and less green along the rim.
                let band=exp(-abs(rd.y+0.07)/0.10)*smoothstep(0.42,0.10,g.p[1].y);
                col*=mix(vec3f(1.),vec3f(1.13,0.90,0.86),band)*mix(1.,0.66,smoothstep(0.02,0.50,rd.y));
            }
            let c=dot(rd,g.p[1].xyz);
            // Sun: a small disc inside a lens glare, not a white coin.
            let off=acos(clamp(c,-1.,1.));
            col+=(sunC*0.6+vec3f(1.,0.93,0.82)*dot(sunC,vec3f(0.14)))*(smoothstep(0.0100,0.0072,off)*60.+0.80*exp(-off/0.017)+0.13*exp(-off/0.085))*view.clear*(1.-0.65*storm);
            let m=dot(rd,g.p[2].xyz);
            col+=vec3f(0.9,0.95,1.)*g.p[2].w*(smoothstep(0.99990,0.99993,m)*0.9+pow(sat(m),900.)*0.03);
        } else {
            let view=air(max(A,0.),rd,t,7,j.x);
            col=col*view.clear+view.glow*mix(1.,0.05+0.10*pow(sat(dot(rd,KEY)),4.),storm);
        }
    }
    var veil=Veil(vec3f(0.),1.,1.);
    if(shroud<0.985) { veil=marchCloud(ro,rd,min(t,200000.),j.x); }
    if(veil.clear<0.999) {
        let view=air(max(A,0.),rd,veil.depth,5,j.x);
        let calm_=col*veil.clear+veil.glow*view.clear+view.glow*(1.-veil.clear);
        {
            // Storm: slate above, a burning strip where the deck ends.
            let strip=exp(-sq(max(rd.y,0.)/0.10))*(0.06+0.94*pow(sat(dot(rd,KEY)),5.));
            col=col*veil.clear+veil.glow*(vec3f(0.050,0.080,0.102)+vec3f(0.56,0.33,0.14)*strip)+view.glow*0.10*(1.-veil.clear);
            col=mix(calm_,col,storm);
        }
    }
    // Inside the storm: folds of dark and light rushing down, one flash behind them.
    let low=g.p[3].x-A; let high=g.p[3].y-A;
    let close=select(shroud,shroud*0.45*smoothstep(0.5,6.,t),t<14.);
    col=mix(col,SKYC*0.62+LOWC*0.25+KEYC*0.035,close);
    let within=max(smoothstep(220.,-160.,low)*smoothstep(-60.,520.,high)*(1.-veil.clear),close);
    if(within>0.001) {
        // Three depths of torn cloud, the near ones faster, then rain.
        var shape=0.; let dir=vec3f(rd.x*0.92-rd.z*0.39,rd.y,rd.x*0.39+rd.z*0.92);
        for(var i=0;i<3;i+=1) {
            let f=f32(i); let z=1.+1.15*f; let run=A*(0.0011+0.0010*f);
            let q=vec3f(dir.x*z*0.62+f*0.31,dir.y*z*0.46+run,dir.z*z*0.62);
            let roll=soft3(q)*0.50+soft3(q*vec3f(2.3,1.7,2.3)+0.4)*0.28+soft3(q*vec3f(6.1,3.6,6.1)+0.7)*0.15+soft3(q*vec3f(15.,7.,15.)+0.2)*0.07;
            // A nearer bank hides the one behind it and carries its own light and dark.
            let here=smoothstep(0.44,0.53,soft3(q*0.8+f*0.27)); shape=mix(shape,smoothstep(0.38,0.66,roll),select(here,1.,i==0));
        }
        var rain=0.; let lens=(seed/g.res.xy-0.5)*vec2f(2.,1.);
        for(var i=0;i<4;i+=1) {
            let f=f32(i); let w=0.010+0.007*f; let v=vec2f((lens.x+lens.y*0.10+f*0.23)/w,(lens.y-T*(5.2+0.9*f))/(0.55+0.25*f)); let id=floor(v);
            rain+=step(0.80,hash(id+f*13.))*smoothstep(0.17,0.03,abs(fract(v.x)-0.5))*smoothstep(0.,0.3,fract(v.y))*smoothstep(1.,0.6,fract(v.y))*(0.5-0.08*f);
        }
        let grey_=SKYC*0.75+KEYC*0.05;
        // The last of the storm thins into broader, softer folds.
        let q=vec3f(rd.x*1.5,rd.y*1.15+A*0.0021,rd.z*1.5); let calm=smoothstep(53.85,54.25,T);
        let broad=smoothstep(0.30,0.70,soft3(q*0.33)*0.62+soft3(vec3f(q.x*2.2,q.y*1.2,q.z*2.2)*0.55)*0.38);
        let streak=soft3(vec3f(rd.x*9.,rd.y*0.9+A*0.010,rd.z*9.)*0.5);
        col*=mix(1.,mix(0.07+1.40*shape*shape,0.16+1.25*broad*broad+0.22*(streak-0.45),calm),within);
        col+=grey_*rain*within*storm*(1.-calm)*0.42;
        shape=mix(shape,broad,calm);
        let bolt=unit(vec3f(-0.42,0.20,-0.90)); let seen=pow(sat(dot(rd,bolt)),9.);
        col+=vec3f(0.62,0.74,1.0)*g.p[6].z*within*(seen*1.5+0.10)*(0.25+1.2*shape);
    }
    if(mist>0.) {
        let c=dot(rd,KEY); let a=1.-exp(-mist);
        col=mix(col,KEYC*(hg(c,0.66)*1.5+0.025)+SKYC*0.60+LOWC*0.2,a);
    }
    if(storm>0.) {
        // Storm grade: slate and teal in the shade, gold where the sun gets in.
        let y=dot(col,vec3f(0.2126,0.7152,0.0722));
        let split=mix(vec3f(0.66,0.96,1.12),vec3f(1.10,0.97,0.80),smoothstep(0.10,0.75,y));
        col=mix(col,col*split*pow(max(y,1e-4)/0.42,0.55)*0.78,storm);
    }
    // Spindrift: thin snow running over the rock toward the edge.
    let wind=(g.p[4].z*0.75+g.p[4].y*0.35)*step(2000.,A);
    if(wind>0.01) {
        let cap=min(t,7.); var a=0.;
        for(var i=0;i<9;i+=1) {
            let s=(f32(i)+j.y)*0.62+0.12; if(s>cap) { break; }
            let p=ro+rd*s; let h=p.y; if(h<-0.7 || h>1.) { continue; }
            let q=vec3f(p.x*0.55+T*1.5,h*2.1-T*0.12,p.z*0.24+T*0.55);
            a+=smoothstep(0.52,0.80,soft3(q*0.62)*0.6+soft3(q*2.3)*0.42)*exp(-max(h,0.)*4.2)*0.62;
        }
        col=mix(col,KEYC*(0.25+hg(dot(rd,KEY),0.55)*3.)+SKYC*0.9+LOWC*0.7,(1.-exp(-a*0.34))*wind);
    }
    return surge(col,g.p[5].z);
}
