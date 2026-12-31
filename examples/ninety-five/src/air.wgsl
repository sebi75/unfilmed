// Everything that is not solid: sky, Earth, haze and shafts, steam, fire, dust, cloud.
@group(0) @binding(1) var mapA:texture_depth_2d;
@group(0) @binding(2) var pcf:sampler_comparison;
@group(0) @binding(4) var volume:texture_3d<f32>;
@group(0) @binding(5) var tile:sampler;
@group(0) @binding(6) var mapB:texture_depth_2d;
@group(0) @binding(8) var depth:texture_depth_2d;
fn tex3(p:vec3f)->vec4f { return textureSampleLevel(volume,tile,p,0.); }
fn soft3(p:vec3f)->f32 { return tex3(p).b; }
fn hg(c:f32,k:f32)->f32 { let b=1.+k*k-2.*k*c; return (1.-k*k)/(4.*PI*b*sqrt(b)); }
struct Quad { @builtin(position) pos:vec4f, @location(0) uv:vec2f }
@vertex fn full(@builtin(vertex_index) i:u32)->Quad {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u)); return Quad(vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),1.,1.),uv);
}
var<private> pix:vec2f;
fn dice(k:f32)->f32 {
    var v=vec3u(vec2u(pix),u32(g.res.z)*16u+u32(k))*1664525u+1013904223u;
    v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>vec3u(16u); v.x+=v.y*v.z;
    return fract(f32(v.x>>8u)/16777216.+g.cam.z*0.61803399);
}
fn mapped(map:texture_depth_2d,m:mat4x4f,outside:f32,p:vec3f)->f32 {
    let c=m*vec4f(p,1.); let uv=c.xy*vec2f(0.5,-0.5)+0.5; let z=c.z;
    if(any(uv<vec2f(0.)) || any(uv>vec2f(1.)) || z<=0. || z>=1.) { return outside; }
    return textureSampleCompareLevel(map,pcf,uv,z);
}

// ---------------------------------------------------------------- sky and Earth, in the world frame
const EARTH:f32=4.2e6;
const BR=vec3f(0.0058,0.0135,0.0331);
const BM:f32=0.0036;
const BO=vec3f(0.00030,0.00050,0.00003);
fn chapman(X:f32,mu:f32)->f32 {
    // Grazing path, after C. Schueler, in scale heights.
    let c=sqrt(X*1.5707963); if(mu>=0.) { return c/((c-1.)*mu+1.); }
    let s=sqrt(max(1.-mu*mu,0.)); let x0=X*s; let c0=sqrt(max(x0,0.01)*1.5707963);
    return 2.*c0*exp(min(X-x0,60.))-c/((c-1.)*(-mu)+1.);
}
fn sunThrough(h:f32,mu:f32)->vec3f {
    let r=EARTH*0.001;
    let a=exp(-h/8.)*8.*chapman((r+h)/8.,mu); let b=exp(-h/1.2)*1.2*chapman((r+h)/1.2,mu);
    let o=14.*chapman((r+25.)/14.,mu)*exp(-max(h-25.,0.)/14.);
    return exp(-min(BR*a+vec3f(BM*1.1*b)+BO*o,vec3f(60.)));
}
struct Air { glow:vec3f, clear:vec3f }
fn atmosphere(h0:f32,rd:vec3f,range:f32,dither:f32)->Air {
    let sun=g.p[1].xyz; let c=dot(rd,sun); let pr=0.0596831*(1.+c*c); let pm=hg(c,0.76)*0.92+hg(c,0.2)*0.08;
    let R=EARTH*0.001; var start=0.; let top=75.;
    // From above the air, begin where the ray enters it.
    let b=(R+h0)*rd.y; let disc=b*b-(sq(R+h0)-sq(R+top));
    if(h0>top) { if(disc<=0. || b>0.) { return Air(vec3f(0.),vec3f(1.)); } start=-b-sqrt(disc); }
    var far=min(range*0.001,start+1600.); if(disc>0.) { far=min(far,-b+sqrt(disc)); }
    var od=vec3f(0.); var glow=vec3f(0.); var last=start; let n=14;
    let deep=smoothstep(8.,40.,h0);
    for(var i=0;i<n;i+=1) {
        let u=(f32(i)+1.)/f32(n); let t1=start+(far-start)*mix(u*u,u,deep); let dt=t1-last; let t=mix(last,t1,dither); last=t1;
        let h=max(sqrt(sq(R+h0)+t*t+2.*t*(R+h0)*rd.y)-R,0.);
        let dr=exp(-h/8.); let dm=exp(-h/1.2); let dz=max(1.-abs(h-25.)/14.,0.);
        let ext=BR*dr+vec3f(BM*1.1*dm)+BO*dz; let tr=exp(-(od+ext*dt*0.5));
        let mu=(sun.y*(R+h0)+t*dot(rd,sun))/(R+h);
        let light=sunThrough(h,mu);
        glow+=tr*dt*(light*(BR*dr*pr+vec3f(BM*dm*pm))+(light*0.05+vec3f(0.006,0.010,0.020)*smoothstep(-0.26,0.02,mu))*(BR*dr+vec3f(BM*dm)));
        od+=ext*dt;
    }
    return Air(glow*g.p[1].w,exp(-od));
}
fn stars(rd:vec3f)->vec3f {
    // Direction cells on a cube, turning slowly with the clock of the film.
    let a=g.p[2].w*0.35; let r=vec3f(rd.x*cos(a)-rd.y*sin(a),rd.x*sin(a)+rd.y*cos(a),rd.z);
    var c=vec3f(0.); let m=abs(r); var uv=r.yz/r.x; var face=0.; if(m.y>m.x && m.y>m.z) { uv=r.xz/r.y; face=3.; } else if(m.z>m.x) { uv=r.xy/r.z; face=6.; }
    face+=step(0.,select(select(r.z,r.y,face==3.),r.x,face==0.));
    for(var k=0;k<3;k+=1) {
        let fk=f32(k); let q=uv*(46.+fk*47.); let id=floor(q)+face*313.+fk*97.; let h=hash(id); if(h<0.90) { continue; }
        let o=q-floor(q)-0.5-(vec2f(hash(id+5.),hash(id+9.))-0.5)*0.6; let size=0.024+0.016*fk; let w=hash(id+2.);
        c+=exp(-dot(o,o)/(size*size))*pow((h-0.88)/0.12,5.)*(7.-1.6*fk)*mix(vec3f(0.7,0.84,1.2),vec3f(1.25,0.95,0.72),w);
    }
    let band=dot(r,unit(vec3f(0.3,0.5,0.75))); let d=soft3(r*0.9+0.2);
    c+=exp(-sq(band/0.22))*smoothstep(0.35,0.7,d*0.6+soft3(r*2.7)*0.5)*vec3f(0.05,0.056,0.075);
    return c;
}
fn cloudSheet(q0:vec2f,at:f32)->f32 {
    // Weather systems first, then fields inside them, then the ragged edge. Turned, so the tile never shows.
    let w=g.p[2].w; let q=vec2f(q0.x*0.80-q0.y*0.60,q0.x*0.60+q0.y*0.80);
    let sys=tex3(vec3f(q/310000.+0.13,at)).b*0.62+tex3(vec3f(q.yx/97000.+w*0.01,at+0.2)).b*0.38;
    let warp=(tex3(vec3f(q/41000.,at+0.5)).gb-0.5)*4200.; let r=q+warp;
    let a=tex3(vec3f(r/33000.,at+0.1)); let b=tex3(vec3f(r.y/9100.,r.x/14000.,at+0.3)); let c=tex3(vec3f(r/2700.,at+0.6));
    return smoothstep(0.0,0.34,(sys-0.47)*1.9+(a.b-0.5)*0.85+(b.g-0.55)*0.42+(c.g-0.55)*0.20);
}
// ---- the steppe, close enough to see: low swells, clods, ruts, scrub, salt. Metres, world frame.
fn relief(q:vec2f,near:f32)->f32 {
    return 1.5*soft3(vec3f(q/71.,0.21))+0.55*soft3(vec3f(q.yx/19.,0.63))+near*(0.26*soft3(vec3f(q/5.3,0.4))+0.10*tex3(vec3f(q/2.1,0.8)).g);
}
fn rut(q:vec2f,at:f32,bend:f32)->f32 { let d=abs(abs(q.y-at-bend*sin(q.x/53.+at)-1.2*sin(q.x/17.))-0.85); return smoothstep(0.34,0.10,d); }
fn steppe(q:vec2f,t:f32,sun:vec3f,day:vec3f,sky:vec3f)->vec3f {
    let near=1./(1.+sq(t/190.)); let e=0.35+t*0.004; let h=relief(q,near);
    let n=unit(vec3f(h-relief(q+vec2f(e,0.),near),e,h-relief(q+vec2f(0.,e),near)));
    // Raking light: what stands between this point and the sun.
    let flat_=unit(vec3f(sun.x,0.,sun.z)).xz; let slope=max(sun.y,0.02)/max(length(sun.xz),0.1); var lit_=1.;
    for(var i=0;i<4;i+=1) { let s=array<f32,4>(1.2,3.,7.,16.)[i]*(1.+t*0.002); lit_=min(lit_,1.-smoothstep(-0.05,0.16,relief(q+flat_*s,near)-h-s*slope)); }
    let big=soft3(vec3f(q/233.,0.35)); let mid=soft3(vec3f(q/37.,0.71)); let clump=tex3(vec3f(q/9.,0.5)).g; let fine=tex3(vec3f(q/2.9,0.15)).a; let grit=tex3(vec3f(q/0.83,0.55)).a;
    var c=mix(vec3f(0.125,0.103,0.078),vec3f(0.215,0.184,0.138),big*0.5+mid*0.5)*(0.72+0.38*fine*near+0.25*grit*near+0.28*(1.-near));
    let grass=smoothstep(0.46,0.66,clump*0.5+mid*0.35+big*0.25); c=mix(c,mix(vec3f(0.225,0.186,0.122),vec3f(0.088,0.083,0.060),smoothstep(0.35,0.7,fine))*(0.6+0.7*clump),grass*0.8);
    // Salt, or old snow, in the hollows.
    let salt=smoothstep(0.60,0.68,big*0.55+(1.-mid)*0.30+0.20*clump+0.08*(fine-0.5)-0.03*h); c=mix(c,vec3f(0.50,0.49,0.47)*(0.72+0.4*fine),salt*0.85*(1.-grass*0.7));
    let wheel=max(max(rut(q,17.,1.6),rut(q,-21.,2.3)),rut(vec2f(q.y,q.x+0.35*q.y),-310.,3.)); c*=1.-0.45*wheel*near;
    // Ballast thrown out from the track.
    let shoulder=smoothstep(15.,7.,abs(q.y)+5.*(mid-0.5)+2.*(fine-0.5))*step(q.x,-80.); c=mix(c,vec3f(0.135,0.122,0.105)*(0.55+0.9*grit),shoulder*0.85);
    return c*(day/PI*2.6/max(sun.y,0.06)*sat(dot(n,sun))*lit_*0.80+sky*(0.75+0.35*n.y));
}
fn hazeLight(rd:vec3f)->vec3f {
    let sun=g.p[1].xyz; let c=dot(rd,sun); return sunThrough(0.05,sun.y+0.035)*g.p[1].w*(0.016+0.085*hg(c,0.62)+0.012*hg(c,0.0))+g.p[10].rgb*0.42;
}
fn heaven(ro:vec3f,rd:vec3f,dither:f32)->vec3f {
    let alt=max(ro.y+6.,1.); let sun=g.p[1].xyz; let R=EARTH;
    let b=(R+alt)*rd.y; let disc=b*b-alt*(2.*R+alt); var t=1e9; if(disc>0. && b<0.) { t=alt*(2.*R+alt)/(-b+sqrt(disc)); }
    var c=vec3f(0.); let air=atmosphere(alt*0.001,rd,t,dither);
    if(t<1e8) {
        let p=ro+rd*t; let up=unit(vec3f(p.x,R,p.z)); let day=sunThrough(0.,dot(up,sun))*g.p[1].w*sat(dot(up,sun)+0.02);
        let sky=g.p[10].rgb*1.2+vec3f(0.0016,0.0022,0.0036)*g.p[2].y; let twi=select(0.,g.p[9].x,g.p[3].x>0. || g.p[2].x>2000.); let moon=vec3f(0.040,0.058,0.098)*g.p[2].y+vec3f(0.050,0.105,0.230)*twi;
        let n1=soft3(vec3f(p.xz/5200.,0.2)); let n2=soft3(vec3f(p.xz/610.,0.6)); let n3=soft3(vec3f(p.xz/47.,0.4)); let near=1./(1.+t/900.);
        var land=mix(vec3f(0.135,0.105,0.062),vec3f(0.21,0.175,0.115),n1)*(0.55+0.5*n2+0.45*n3*near+0.2*(1.-near));
        land=mix(land,vec3f(0.075,0.078,0.040),smoothstep(0.52,0.66,n2*0.6+n1*0.4)*0.6);
        // The track from the hall and a couple of dirt roads, seen from height.
        let road=smoothstep(9.,5.,abs(p.z))*step(p.x,-80.)*step(-560.,p.x)+smoothstep(7.,3.,abs(p.x+640.+90.*sin(p.z/700.)))+smoothstep(7.,3.,abs(p.z-900.-160.*sin(p.x/900.)));
        land=mix(land,vec3f(0.24,0.21,0.165),sat(road)*0.6);
        c=land*(day/PI*2.6+sky+moon*0.8);
        let wild=select(0.,g.p[9].y,alt<70.); if(wild>0.) { c=mix(c,steppe(p.xz,t,sun,day,sky),wild*(1.-smoothstep(2500.,9000.,t)*0.6)); }
        // Firelight and floodlight spilling over the ground round the pad.
        let away=length(p-vec3f(-486.,-6.,0.)); let fire=length(p-ro-(g.s2w*vec4f(-46.,0.,0.,0.)).xyz);
        c+=land*g.colA.rgb*0.32*1.9/(1.+sq(fire/17.))*step(0.,g.p[3].x);
        c+=land*vec3f(1.,0.93,0.8)*(g.p[11].w*0.12*exp(-away/110.)+g.p[12].w*0.12*exp(-away/160.));
        // Far lights of people who are asleep.
        let q=mat2x2f(0.82,0.57,-0.57,0.82)*p.xz/900.; let id=floor(q); let o=(fract(q)-0.5)*900.-(vec2f(hash(id),hash(id+7.))-0.5)*760.; let town=sq(smoothstep(0.60,0.80,soft3(vec3f(p.xz/52000.,0.77))*0.75+soft3(vec3f(p.xz/9000.,0.3))*0.3));
        c+=g.p[2].y*pow(hash(id+3.),5.)*town*vec3f(1.,0.60,0.27)*exp(-dot(o,o)/sq(16.+t*0.0009))*3.*smoothstep(500.,2500.,away)*smoothstep(150000.,30000.,t);
        // Broken cloud between us and the ground.
        if(alt>1300.) {
            let s=(1200.-alt)/rd.y; let k=cloudSheet((ro+rd*max(s,0.)).xz,0.21)*smoothstep(1300.,1700.,alt);
            let w=ro+rd*s; let glow=g.p[12].rgb*9./(1.+sq(length(w-ro)/900.));
            c=mix(c,vec3f(0.80)*(day/PI*2.2+sky*1.5+moon+glow),k*0.92);
        }
        // Blue air between us and all of it.
        c=mix(c,vec3f(0.016,0.040,0.100)*twi*1.3,(1.-exp(-min(alt,9000.)/4200.))*0.55*step(0.001,twi));
    } else {
        c+=stars(rd)*g.p[2].y;
        // High thin cloud seen from below by day, racing when the clock does.
        if(rd.y>0.01 && alt<8000.) { let q=(ro+rd*((8500.-alt)/(rd.y+0.03))).xz+g.p[2].w*vec2f(9000.,2600.); let k=smoothstep(0.46,0.80,tex3(vec3f(q/52000.,0.4)).b*0.7+tex3(vec3f(q.x/7000.,q.y/21000.,0.7)).b*0.36);
            let l=sunThrough(8.,sun.y+0.05)*g.p[1].w; let f=hg(dot(rd,sun),0.62)*2.4+0.10; c+=k*(l*f*0.42+g.p[10].rgb*0.8)*smoothstep(0.01,0.12,rd.y); }
    }
    c=c*air.clear+air.glow;
    if(g.p[9].y>0. && alt<70. && t>1e8) {
        // Low bare hills a day's walk away, each fainter than the last, and the haze they stand in.
        let hz=hazeLight(rd); let az=atan2(rd.z,-rd.x)+2.; var s=c;
        s=mix(s,hz,0.92*exp(-max(rd.y,0.)*24.));
        for(var i=0;i<3;i+=1) { let k=f32(i); let top=(0.034-0.0085*k)*smoothstep(0.30,0.68,soft3(vec3f(az*(0.55+0.4*k)+k*0.37,0.3+k*0.2,0.5)))+0.0022*soft3(vec3f(az*4.3,k*0.3,0.2));
            s=mix(s,hz*(0.90-0.085*k)+vec3f(0.006,0.008,0.014),smoothstep(0.0007,-0.0007,rd.y-top)*(0.45+0.17*k)); }
        c=mix(c,s,g.p[9].y);
    }
    // The same haze takes the far ground, so there is no line where the two meet.
    if(g.p[9].y>0. && alt<70. && t<1e8) { c=mix(c,hazeLight(rd),g.p[9].y*(1.-exp(-t/1300.))); }
    // The sun, and the glare it makes in a lens once it clears the edge of the world.
    let away=length(rd-sun); if(away<0.6 && dot(rd,sun)>0.) {
        let h=alt*0.001; let through=pow(sunThrough(h,sun.y),vec3f(0.42)); let risen=smoothstep(0.,1.,luma(through)*1.3);
        let ang=atan2(rd.y-sun.y,dot(rd-sun,unit(cross(sun,vec3f(0.,1.,0.))))); let ray=0.55+0.45*pow(abs(cos(ang*3.+0.5)),18.)+0.25*pow(abs(cos(ang*7.+1.1)),30.);
        let seen=select(1.,0.,t<1e8 && away>0.);
        c+=through*g.p[1].w*(seen*2.4*smoothstep(0.0125,0.0095,away)+risen*mix(0.,1.,g.p[2].y)*(0.55*exp(-away/0.011)+0.085*ray*exp(-away/0.055)+0.012*exp(-away/0.20))*smoothstep(0.6,0.15,away));
    }
    return c;
}
@fragment fn sky(a:Quad)->@location(0) vec4f {
    pix=a.pos.xy; let h=g.inv*vec4f((a.uv-0.5)*vec2f(2.,-2.),0.5,1.); let rd=unit(h.xyz/h.w-g.eye.xyz);
    var c=vec3f(0.);
    if(g.p[2].z<1.) { c=vec3f(0.86,0.95,1.05)*g.p[10].w*1.9*(1.-g.p[2].z); }
    if(g.p[2].z>0.) { c+=g.p[2].z*heaven((g.s2w*vec4f(g.eye.xyz,1.)).xyz,unit((g.s2w*vec4f(rd,0.)).xyz),dice(1.)); }
    return vec4f(clamp(c*g.lens.z,vec3f(0.),vec3f(60000.)),1.);
}

// ---------------------------------------------------------------- volumes, in the ship frame
struct Veil { glow:vec3f, clear:f32 }
fn beam(p:vec3f,a:vec4f,b:vec4f)->f32 {
    if(a.w<=0.) { return 0.; } let v=p-a.xyz; let d2=dot(v,v); let c=dot(v/sqrt(d2),b.xyz); let r=acos(min(c,1.))/b.w;
    return a.w*(smoothstep(1.,0.6,r)+0.03*smoothstep(3.5,0.8,r))/(d2+0.3);
}
fn room(ro:vec3f,rd:vec3f,range:f32)->Veil {
    // Haze, and the light that only shows because of it.
    let inside=g.p[0].z; let far=min(range,mix(420.,140.,inside)); let n=30; var glow=vec3f(0.); var clear=1.; let j=dice(2.);
    let pa=hg(dot(rd,g.lightA.xyz),0.62)*0.75+hg(dot(rd,g.lightA.xyz),-0.1)*0.35; let pb=hg(dot(rd,g.lightB.xyz),0.55)*0.8+0.02;
    var last=0.;
    for(var i=0;i<n;i+=1) {
        let u=(f32(i)+1.)/f32(n); let t1=far*pow(u,1.45); let dt=t1-last; let t=last+dt*j; last=t1; let p=ro+rd*t; let w=(g.s2w*vec4f(p,1.)).xyz;
        let hall=w.x>-82.5 && abs(w.z)<34. && w.y<74.; var d=select(g.p[0].y*exp(-max(w.y+6.,0.)/240.),g.p[0].x,hall);
        if(d<=0.) { continue; }
        // Dust hangs in slow veils, thicker low down.
        let q=w*0.021+vec3f(g.eye.w*0.0022,-g.eye.w*0.0012,0.); d*=0.42+1.15*soft3(q)*(0.6+0.8*soft3(q*3.7+0.4)); if(hall) { d*=1.+0.7*exp(-(w.y+6.)/9.); }
        let sa=mapped(mapA,g.sunA,g.colA.w,p); let sb=mapped(mapB,g.sunB,g.colB.w,p);
        var l=g.colA.rgb*along(p)*sa*pa+g.colB.rgb*sb*pb+(g.p[10].rgb*0.7+g.p[11].rgb*0.3)*0.30;
        l+=g.p[12].rgb*exp(-abs(w.x+82.)/38.)*0.5*inside;
        if(inside>0. && g.p[15].y>0.) { l+=LAMPC*pendant(w,vec3f(0.,1.,0.),0.)*24.; }
        l+=vec3f(1.,0.92,0.78)*(beam(w,g.p[6],g.p[7])+beam(w,g.p[8],g.p[9]))*0.30;
        let a=1.-exp(-d*dt); glow+=clear*a*l; clear*=1.-a;
    }
    return Veil(glow,clear);
}

const PAD=vec3f(-486.,-6.,0.);
// Where the steam first gets out: x and z from the flame hole, delay in seconds, final size.
const BURST=array<vec4f,16>(vec4f(0.,0.,0.,10.),vec4f(4.,6.,0.05,11.),vec4f(-5.,-6.,0.08,11.),vec4f(6.,15.,0.02,13.),vec4f(-7.,21.,0.06,15.),vec4f(6.,30.,0.17,16.),vec4f(-5.,38.,0.27,18.),
    vec4f(-2.,-15.,0.06,12.),vec4f(6.,-24.,0.18,14.),vec4f(-7.,-32.,0.33,15.),vec4f(1.,-42.,0.50,17.),vec4f(15.,4.,0.24,12.),vec4f(17.,-9.,0.42,13.),vec4f(-15.,-3.,0.20,12.),vec4f(-18.,10.,0.38,14.),vec4f(12.,13.,0.31,12.));
fn steam(w:vec3f,rich:bool)->f32 {
    if(w.y<-13.) { return 0.; }
    // The cloud the engines throw off the pad: two rolling lobes out of the trench, then a column.
    let q=w-PAD; let t=g.p[3].x; let up=g.p[3].y; let grow=1.-exp(-t*0.62);
    let L=vec3f(9.+46.*grow*grow,5.+25.*grow*grow+max(up,0.)*2.0,13.+84.*grow); let r=length(vec3f(q.x/L.x,max(q.y+3.,0.)/L.y,q.z/L.z));
    var edge=1.-r; let col=max(up,0.);
    if(col>0.) {
        // Trail left standing in the air under the ship.
        let top=g.p[2].x-34.; let age=sat((top-q.y)/max(top,1.)); let rad=5.+min(col,3.)*5.*age+4.*age; let y=q.y;
        let trail=(1.-length(q.xz)/rad)*smoothstep(top,top-30.,y); edge=max(edge,trail*0.75-1.2*(1.-smoothstep(0.,1.6,up)));
    }
    if(t<6. && q.y<44.) {
        // Separate bursts, each from its own place at its own moment, that swell into one another.
        let wob=tex3(vec3f(q.x,q.y*0.6-t*7.,q.z)/23.); let big=tex3(vec3f(q.x+t*3.,q.y-t*4.,q.z)/47.); let bent=q+(big.rgb-vec3f(0.45,0.55,0.5))*vec3f(9.,5.,9.);
        var sum=0.;
        for(var i=0;i<16;i+=1) {
            let b=BURST[i]; let u=t-b.z; if(u<=0.) { continue; } let puff=1.-exp(-u*1.9);
            let out=unit(vec3f(b.x,6.,b.y)); let c=vec3f(b.x,2.5,b.y)+out*vec3f(1.,0.9,1.)*8.*puff;
            let v=1.-length((bent-c)*vec3f(1.,1.15,1.))/(0.4+b.w*puff); sum+=exp(6.*max(v,-1.6));
        }
        if(sum>0.) { edge=max(edge,log(sum)/6.*0.80+(wob.g-0.60)*0.62-0.08-0.45*smoothstep(1.9,3.8,t)); }
    }
    // The trench itself stays dark. Only what has climbed out of it catches the light, so its walls never cut the cloud.
    if(t<6.) { edge-=0.9*smoothstep(1.2,-4.,q.y)*smoothstep(6.,11.,abs(q.z))*(1.-smoothstep(2.5,5.,t)); }
    // Leave the jet itself open.
    edge=min(edge,(length(q.xz)-3.2)*0.35);
    if(edge<-0.34) { return 0.; }
    // The texture travels outward with the cloud and rolls upward at its rim.
    // As the ship gathers speed the smoke we pass gets longer in step with it, and softer, so it streaks and never strobes.
    let k=g.p[8].y; let tall=max(q.y-20.,0.); let y=mix(q.y,min(q.y,20.)+14.*log(1.+tall/14.),k);
    let s=(0.40+0.62*grow)*mix(1.,1.55,k); let v=vec3f(q.x,y,q.z)/s; let n=tex3(vec3f(v.x,v.y-t*5.*(1.-k),v.z)/61.); var d=edge*1.5+(n.r*0.85+n.g*0.55-0.68)*mix(1.25,1.02,k)+0.02*k;
    if(rich) {
        // Fine structure only bites into the cloud. It never makes crumbs outside it.
        let m=tex3(vec3f(v.x,v.y-t*8.,v.z)/17.3); let f=tex3(q/6.1-vec3f(0.,t*0.5,0.)); d+=((m.g-0.55)*0.66+(f.g-0.5)*0.32)*smoothstep(-0.10,0.24,d)*(1.-0.80*k);
    }
    return sat((d-1.1*g.p[8].z)*mix(3.0,1.5,k));
}
fn jet(p:vec3f)->vec3f {
    // The flame. Three clear blue-white cores that merge, burn yellow and tear at the edge.
    let d=-37.2-p.x; if(d<0.) { return vec3f(0.); } let L=g.p[3].w; if(d>L) { return vec3f(0.); }
    let flow=vec3f(d/19.-g.p[14].y*9.,p.y/5.5,p.z/5.5); let n=tex3(flow*0.5); let f=tex3(flow*vec3f(1.3,1.7,1.7)+0.3);
    let thin=smoothstep(350.,16000.,g.p[2].x); let merged=2.55+d*(0.052+0.34*thin*thin*sqrt(sat(d/40.))); let q=length(p.yz-vec2f(0.05,0.))/merged; let rag=((n.g-0.5)*0.7+(f.g-0.5)*0.45)*(1.-0.8*thin);
    var body=mix(smoothstep(1.05,0.30,q+rag*smoothstep(0.,14.,d)),exp(-q*q*3.2),thin); let tail=smoothstep(L,L*0.35,d);
    var core=0.; let c0=length(p.yz-vec2f(1.35,0.)); let c1=length(vec2f(p.y+0.55,abs(p.z)-1.42)); let c=min(c0,c1); let w=1.08+d*0.03;
    let diamond=0.55+0.75*pow(0.5+0.5*cos(d*1.75),5.)*exp(-d/11.); core=exp(-sq(c/(w*0.62))*1.4)*diamond*exp(-d/20.);
    let rays=tex3(vec3f(atan2(p.z,p.y)*0.8,d*0.012-g.p[14].y*0.7,0.5)); body*=mix(1.,0.62+0.75*smoothstep(0.30,0.80,rays.b*0.75+n.b*0.25),thin);
    let hot=mix(vec3f(1.,0.55,0.17),vec3f(1.,0.80,0.46),body*body);
    return g.p[3].z*tail*(hot*body*body*(1.3+2.1*exp(-d/26.))*mix(1.,0.045,sqrt(thin))+vec3f(0.82,0.90,1.12)*core*9.);
}
fn fireAt(w:vec3f)->vec3f {
    // Light from the flame reaching a point in the smoke: from under the ship, and from where it strikes the pad.
    let a=(g.s2w*vec4f(-48.,0.,0.,1.)).xyz; let da=w-a; let hit=exp(-max(g.p[2].x-20.,0.)/90.); let db=w-(PAD+vec3f(0.,2.,0.));
    return mix(0.44,1.,smoothstep(0.,1.5,g.p[3].x))*g.p[12].rgb*(26./(1.+dot(da,da)/120.)+hit*34./(1.+dot(vec3f(db.x,db.y,db.z*0.45),vec3f(db.x,db.y,db.z*0.45))/120.));
}
fn below(ro:vec3f,rd:vec3f,range:f32)->Veil {
    // Fire and steam behind the ship, from fourteen metres out to a kilometre.
    let far=min(range,1100.); let near=9.; if(far<=near) { return Veil(vec3f(0.),1.); }
    var glow=vec3f(0.); var clear=1.; let n=46; let j=dice(3.); var last=near; let k=log(far/near);
    let cb=dot(rd,g.lightB.xyz); let ab=hg(cb,0.4)*1.2+0.05; let wide=g.p[2].x<900.;
    for(var i=0;i<n;i+=1) {
        let t1=near*exp(k*(f32(i)+1.)/f32(n)); let dt=t1-last; let t=last+dt*j; last=t1; let p=ro+rd*t;
        glow+=clear*jet(p)*dt;
        if(!wide) { continue; }
        let w=(g.s2w*vec4f(p,1.)).xyz; var d=steam(w,t<240.);
        // Lit haze between the billows, so the gaps are never black against them.
        let near_=length(w.xz-PAD.xz); d+=g.p[8].y*(1.-g.p[8].z)*0.016*smoothstep(330.,30.,near_)*(1.-d); if(d<=0.) { continue; }
        // Two looks towards the fire, one towards the floods.
        let gap=mix((g.s2w*vec4f(-46.,0.,0.,1.)).xyz,PAD+vec3f(0.,3.,0.),0.75*exp(-max(g.p[2].x-10.,0.)/40.))-w; let dist=length(gap); let to=gap/dist;
        let s1=steam(w+to*min(3.5,dist*0.16)*(0.6+0.8*j),false); let s2=steam(w+to*min(13.,dist*0.42)*(0.6+0.8*j),false);
        let tau=(s1*3.0+s2*8.)*mix(0.52,0.35,g.p[8].y); let deep=exp(-tau*vec3f(0.85,1.02,1.22)); let lb=(g.s2w*vec4f(g.lightB.xyz,0.)).xyz; let sb=exp(-steam(w+lb*7.,false)*1.7);
        var l=fireAt(w)*mix(1.,0.62,g.p[8].y)*(deep+vec3f(0.022,0.013,0.008))+g.colB.rgb*sb*ab*0.55*smoothstep(80.,20.,length(w-PAD))+g.p[10].rgb*(0.35+0.95*g.p[8].y)*(0.3+0.7*(1.-d));
        let a=1.-exp(-d*0.26*dt); glow+=clear*a*l*0.85; clear*=1.-a; if(clear<0.01) { break; }
    }
    if(g.p[2].x>500.) {
        // From high up the pad is only a bank of lit smoke, getting smaller.
        let o=(g.s2w*vec4f(ro,1.)).xyz; let v=(g.s2w*vec4f(rd,0.)).xyz; if(v.y<-0.05 && (o.y-20.)/-v.y<range) {
            let q=o.xz+v.xz*((o.y-20.)/-v.y)-PAD.xz; let m=tex3(vec3f(q/420.,0.3)); let r=length(q*vec2f(1.35,0.8));
            let k=smoothstep(0.,0.35,1.-r/230.+(m.r-0.35)*0.9+(m.g-0.5)*0.5)*smoothstep(500.,900.,g.p[2].x);
            let lit_=vec3f(1.,0.60,0.27)*(1.6*exp(-r/70.)+0.30)*(0.35+0.9*m.g)+vec3f(0.05,0.09,0.16);
            glow+=clear*k*lit_*0.55; clear*=1.-k*0.96;
        }
    }
    return Veil(glow,clear);
}
fn close(ro:vec3f,rd:vec3f,range:f32)->Veil {
    // Within reach of the skin: frost vapour, thirty years of dust, the shock cloud, torn cloud.
    let far=min(range,24.); var glow=vec3f(0.); var clear=1.; let n=34; let j=dice(4.); var last=0.25;
    let ca=dot(rd,g.lightA.xyz); let cb=dot(rd,g.lightB.xyz); let pa=hg(ca,0.60)*0.9+hg(ca,0.0)*0.45; let pb=hg(cb,0.45)*0.9+hg(cb,-0.2)*0.3; let T=g.p[14].y;
    for(var i=0;i<n;i+=1) {
        let u=(f32(i)+1.)/f32(n); let t1=0.25+(far-0.25)*pow(u,1.35); let dt=t1-last; let t=last+dt*j; last=t1; if(dt<=0.) { break; }
        let p=ro+rd*t; let e=skin(p); if(e<-0.05) { continue; } var white=0.; var tan_=0.;
        if(g.p[14].w>0.) {
            // Cold air slides down the hull, towards the ground, in ropes.
            let f=tex3(vec3f((p.x+T*2.6)*0.085,p.y*0.20,p.z*0.20)); let h=tex3(vec3f((p.x+T*4.2)*0.31,p.y*0.62,p.z*0.62));
            white+=g.p[14].w*exp(-e/0.85)*smoothstep(0.50,0.86,f.r*0.55+f.b*0.45+h.g*0.30-0.02*e)*1.5*smoothstep(1.5,5.,-p.x);
        }
        if(g.p[14].x>0. && e<9.) {
            // Dust leaves where the torn front is passing, then streams aft in curtains.
            let flow=g.p[8].x; let q=vec3f(p.x+flow,p.y,p.z); let far_=sat(-p.x/34.);
            let a=tex3(vec3f(q.x*0.052,q.y*0.21,q.z*0.21)); let b=tex3(vec3f(q.x*0.17,q.y*0.55,q.z*0.55)+0.37); let c=tex3(vec3f(q.x*0.50,q.y*1.5,q.z*1.5)+0.11);
            let reach=0.55+3.6*far_+1.2*a.b; let sheet=smoothstep(0.50,0.80,a.g*0.52+b.g*0.36+c.g*0.20+0.10*exp(-e*2.5));
            tan_+=g.p[14].x*sheet*exp(-e/reach)*(0.6+1.5*exp(-e*3.));
        }
        if(g.p[4].w>0.) {
            // Air squeezed past the speed of sound: a cone of cloud, sharp in front, ragged behind.
            let s=-p.x; let u_=g.eye.w-62.; let front=8.2+1.05*e+0.25*sin(u_*7.); let back=s-front; let rag=tex3(vec3f((s-u_*9.)*0.030,p.y*0.075,p.z*0.075)); let ray=tex3(vec3f(atan2(p.z,p.y)*1.1,s*0.016-u_*0.22,0.4));
            white+=g.p[4].w*smoothstep(0.,0.5,back)*exp(-max(back,0.)/(2.6+3.*rag.b))*smoothstep(11.,3.,e)*(0.15+0.9*rag.r+0.8*ray.b)*0.40;
        }
        if(g.p[14].z>0.) {
            let w=(g.s2w*vec4f(p,1.)).xyz; let m=tex3(w*vec3f(0.021,0.0085,0.021)); let v=tex3(w*vec3f(0.083,0.026,0.083)+0.3);
            white+=g.p[14].z*smoothstep(0.50,0.72,m.b*0.55+v.b*0.45)*0.40;
        }
        let s=white+tan_; if(s<0.001) { continue; }
        let sa=mapped(mapA,g.sunA,g.colA.w,p); let sb=mapped(mapB,g.sunB,g.colB.w,p);
        let tint=mix(vec3f(0.95),vec3f(0.78,0.61,0.43),tan_/s);
        let l=g.colA.rgb*along(p)*sa*pa*mix(0.34,0.62,tan_/s)+g.colB.rgb*sb*pb+(g.p[10].rgb+g.p[11].rgb)*0.40+g.p[12].rgb*0.22*along(p);
        let a=1.-exp(-s*dt); glow+=clear*a*l*tint; clear*=1.-a; if(clear<0.01) { break; }
    }
    return Veil(glow,clear);
}
@fragment fn air(a:Quad)->@location(0) vec4f {
    pix=a.pos.xy; let d=textureLoad(depth,vec2i(a.pos.xy),0); let h=g.inv*vec4f((a.uv-0.5)*vec2f(2.,-2.),select(d,0.5,d>=1.),1.); let v=h.xyz/h.w-g.eye.xyz;
    let ro=g.eye.xyz; let rd=unit(v); var range=select(length(v),1e6,d>=1.);
    if(d>=1. && g.p[2].z>0.5) { let y=(g.s2w*vec4f(ro,1.)).y+6.; let dy=(g.s2w*vec4f(rd,0.)).y; if(dy<-0.0001) { range=min(range,-y/dy); } }
    var glow=vec3f(0.); var clear=1.;
    if(g.p[14].x+g.p[14].z+g.p[14].w+g.p[4].w>0.) { let c=close(ro,rd,range); glow+=c.glow; clear*=c.clear; }
    if(g.p[0].x+g.p[0].y>0.) { let c=room(ro,rd,range); glow+=clear*c.glow; clear*=c.clear; }
    if(g.p[9].y>0. && g.p[3].x<0.) {
        // Dust running across the track, knee high, in long loose ropes.
        let o=(g.s2w*vec4f(ro,1.)).xyz; let v=(g.s2w*vec4f(rd,0.)).xyz; let hz=hazeLight(v); let T=g.eye.w;
        for(var i=3;i>=0;i-=1) { let up=0.25+0.55*f32(i); let s=(o.y+6.-up)/-v.y; if(v.y>-0.0005 || s<2. || s>range+1.5) { continue; }
            let q=o.xz+v.xz*s; if(q.x>-86.) { continue; } let m=vec2f(q.x*0.94+q.y*0.34,q.y*0.94-q.x*0.34); let a=tex3(vec3f(m.x/17.+0.2*f32(i),(m.y-T*15.)/95.,0.3+T*0.05)); let b=tex3(vec3f(m.x/5.3,(m.y-T*19.)/33.,0.7+0.2*f32(i))); let big=soft3(vec3f(q.x/140.,(q.y-T*12.)/210.,0.15));
            let k=g.p[9].y*smoothstep(0.50,0.80,a.b*0.62+b.b*0.40+0.45*(big-0.5))*(0.34-0.06*f32(i))/(1.+s/900.); glow+=clear*k*hz*1.35; clear*=1.-k; }
    }
    if(g.p[3].x>0.) { let c=below(ro,rd,range); glow+=clear*c.glow; clear*=c.clear; }
    return vec4f(clamp(glow*g.lens.z,vec3f(0.),vec3f(60000.)),clear);
}
