// Everything solid. Linear light: 0.18 is middle grey, 1 is bright, 4 and up are emitters.
@group(0) @binding(1) var mapA:texture_depth_2d;
@group(0) @binding(2) var pcf:sampler_comparison;
@group(0) @binding(3) var digits:texture_2d_array<f32>;
@group(0) @binding(4) var volume:texture_3d<f32>;
@group(0) @binding(5) var tile:sampler;
@group(0) @binding(6) var mapB:texture_depth_2d;
@group(0) @binding(7) var<uniform> parts:array<mat4x4f,64>;
@group(0) @binding(8) var depth:texture_depth_2d;
fn tex3(p:vec3f)->vec4f { return textureSampleLevel(volume,tile,p,0.); }
fn soft3(p:vec3f)->f32 { return tex3(p).b; }
fn fine3(p:vec3f)->f32 { return tex3(p).a; }

struct Vertex { @location(0) p:vec3f, @location(1) n:vec4f, @location(2) tint:vec4f, @location(3) uv:vec2f, @location(4) part:u32 }
struct Varying {
    @builtin(position) @invariant pos:vec4f,
    @location(0) p:vec3f, @location(1) n:vec3f, @location(2) tint:vec3f, @location(3) uv:vec2f,
    @location(4) @interpolate(flat) mat:u32, @location(5) q:vec3f, @location(6) @interpolate(flat) part:u32,
}
fn place(a:Vertex)->vec3f { return (parts[a.part&255u]*vec4f(a.p,1.)).xyz; }
@vertex fn shadow_a(a:Vertex)->@builtin(position) vec4f { return g.sunA*vec4f(place(a),1.); }
@vertex fn shadow_b(a:Vertex)->@builtin(position) vec4f { return g.sunB*vec4f(place(a),1.); }
@vertex fn scene(a:Vertex)->Varying {
    let p=place(a);
    return Varying(g.vp*vec4f(p,1.),p,(parts[a.part&255u]*vec4f(a.n.xyz,0.)).xyz,a.tint.rgb,a.uv,u32(round(a.tint.a*255.)),a.p,a.part);
}

fn lit(map:texture_depth_2d,m:mat4x4f,l:vec4f,outside:f32,p:vec3f,n:vec3f)->f32 {
    let c=dot(n,l.xyz); let facing=select(-n,n,c>=0.);
    let clip=m*vec4f(p+facing*l.w*(0.3+1.1*(1.-abs(c))),1.);
    let uv=clip.xy*vec2f(0.5,-0.5)/clip.w+0.5; let z=clip.z/clip.w-0.00002;
    if(any(uv<vec2f(0.)) || any(uv>vec2f(1.)) || z<=0. || z>=1.) { return outside; }
    let t=1./vec2f(textureDimensions(map)); var v=0.;
    for(var y=-1;y<=1;y+=1) { for(var x=-1;x<=1;x+=1) {
        v+=textureSampleCompareLevel(map,pcf,uv+vec2f(f32(x),f32(y))*t*0.8,z)*select(1.,2.,x==0)*select(1.,2.,y==0);
    } }
    return v/16.;
}

fn viewDepth(d:f32)->f32 { let n=g.cam.x; let f=g.cam.y; return n*f/(f-d*(f-n)); }
fn occlusion(pix:vec2f,p:vec3f,n:vec3f)->f32 {
    // Screen-space ambient occlusion against the depth prepass, at two reaches.
    let zv=dot(p-g.eye.xyz,unit((g.inv*vec4f(0.,0.,0.5,1.)).xyz/(g.inv*vec4f(0.,0.,0.5,1.)).w-g.eye.xyz));
    let turn=hash(pix+g.cam.z*vec2f(17.3,5.1)+g.res.z*3.7)*6.2832; let pixels=g.res.y*0.5/(g.res.w*zv);
    var sum=0.; var w=0.;
    for(var i=0;i<8;i+=1) {
        let u=(f32(i)+hash(pix.yx+f32(i)*7.1+g.cam.z*3.3))/8.; let a=turn+f32(i)*2.39996;
        let reach=mix(0.05,select(0.5,2.6,(i&1)==0),u); let r=min(reach*pixels,g.res.y*0.22);
        let q=pix+vec2f(cos(a),sin(a))*r;
        if(any(q<vec2f(1.)) || any(q>g.res.xy-2.)) { continue; }
        let d=textureLoad(depth,vec2i(q),0); if(d>=1.) { w+=1.; continue; }
        let h=g.inv*vec4f(q/g.res.xy*vec2f(2.,-2.)+vec2f(-1.,1.),d,1.); let v=h.xyz/h.w-p; let l=length(v);
        let c=dot(v,n)/max(l,1e-4)-0.06;
        sum+=sat(c*1.35)*sat(1.6-l/reach*0.8); w+=1.;
    }
    return 1.-g.p[0].w*sat(sum/max(w,1.)*1.9);
}

fn shaft(p:vec3f)->f32 {
    // One missing pane, seen from underneath: a band of sun with a soft, broken edge.
    if(g.p[15].w<=0.) { return 1.; }
    let m=unit(cross(g.lightB.xyz,vec3f(1.,0.,0.22))); let d=abs(dot(p-g.p[13].xyz,m)); let w=g.p[15].w;
    return smoothstep(w+0.035,w-0.035,d+0.03*sin(p.x*3.1));
}
struct Mat { base:vec3f, n:vec3f, rough:f32, metal:f32, glow:vec3f, open:f32 }

fn dustColour()->vec3f { return vec3f(0.225,0.192,0.152); }

// ---------------------------------------------------------------- the skin
struct Cell { uv:vec2f, id:vec2f, f:vec2f, size:f32, axis:f32, a:vec3f, b:vec3f }
fn cell(p:vec3f,n:vec3f,size:f32)->Cell {
    // Tiles are laid in flat patches. The seams fall where one face takes over from the next.
    let m=abs(n); var c:Cell; c.size=size;
    if(m.y>m.z*0.92 && m.y>m.x*0.75) { c.uv=p.xz; c.axis=select(3.,0.,n.y>0.); c.a=vec3f(1.,0.,0.); c.b=vec3f(0.,0.,1.); }
    else if(m.z>m.x*0.8) { c.uv=p.xy; c.axis=select(4.,1.,n.z>0.); c.a=vec3f(1.,0.,0.); c.b=vec3f(0.,1.,0.); }
    else { c.uv=p.zy; c.axis=2.; c.a=vec3f(0.,0.,1.); c.b=vec3f(0.,1.,0.); }
    let q=c.uv/size+vec2f(0.37,0.13)*c.axis;
    let row=floor(q.y); let x=q.x+0.5*fract(row*0.5)*2.*step(0.5,fract(c.axis*0.31+0.2));
    c.id=vec2f(floor(x),row)+c.axis*131.; c.f=fract(vec2f(x,q.y)); return c;
}
fn digit(d:i32,q:vec2f)->f32 {
    if(any(q<vec2f(0.)) || any(q>vec2f(1.))) { return 0.3; }
    return textureSampleLevel(digits,tile,vec2f(q.x,1.-q.y)*0.98+0.01,d,0.).r;
}
fn number(c:Cell,px:f32)->f32 {
    // Six figures along the lower edge of the tile, stencilled by hand, long faded.
    let h=0.105; let q=(c.f-vec2f(0.10,0.09))/vec2f(h*0.74,h); let k=floor(q.x);
    if(q.y<0. || q.y>1. || k<0. || k>6.) { return 0.; }
    if(k==3.) { return smoothstep(0.02,-0.02,max(abs(fract(q.x)-0.5)-0.24,abs(q.y-0.5)-0.05)); }
    let v=i32(floor(hash(c.id*vec2f(1.31,2.17)+k*9.7)*9.99));
    let soften=max(px/(c.size*h),0.015);
    let broken=smoothstep(0.30,0.46,fine3(vec3f(c.uv*23.,0.6))*0.5+fine3(vec3f(c.uv*7.,0.2))*0.5+0.10*hash(c.id+77.));
    return broken*smoothstep(soften,-soften,digit(v,vec2f(fract(q.x),q.y)))*(1.-sat(soften*2.2-0.6));
}
fn tearAt(p:vec3f)->f32 {
    // When the wind takes the dust off this point: nose first, in sheets, ragged at every size.
    let s=-p.x;
    let big=soft3(vec3f(p.x*0.045,p.y*0.10,p.z*0.10)+0.31); let mid=soft3(vec3f(p.x*0.16,p.y*0.42,p.z*0.42)); let fine=tex3(p*0.9).g;
    return max(0.12+0.62*sat(s/32.)+(big-0.5)*1.15+(mid-0.5)*0.55+(fine-0.5)*0.16,0.05+0.05*mid);
}
struct Dust { cover:f32, lip:f32, bump:vec3f, thick:f32 }
fn dustOn(p:vec3f,n:vec3f,gap:f32,px:f32)->Dust {
    let up=n.y; var d:Dust;
    let coarse=soft3(p*vec3f(0.11,0.19,0.19)+0.2); let clump=soft3(p*1.3+0.7); let speck=fine3(p*3.1);
    // It settles on top, films the flanks and runs where rain came in.
    let run=soft3(vec3f(p.x*1.9,p.y*0.10,p.z*0.9)); let flank=1.-abs(up);
    d.thick=0.13+0.80*smoothstep(-0.10,0.75,up)+0.30*(coarse-0.5)-flank*0.40*smoothstep(0.48,0.68,run)+0.20*(clump-0.5);
    d.thick+=gap*0.20*sat(up);
    // Someone once wiped the cockpit glass surround and a patch of tiles with a sleeve.
    let q=p-vec3f(-3.35,0.55,1.15); let sweep=q.x*0.6+q.z*0.8; let across=length(q-vec3f(0.6,0.,0.8)*sweep);
    let wipe=smoothstep(0.24,0.10,across+0.09*(clump-0.5)+0.05*(speck-0.5))*smoothstep(0.62,0.45,abs(sweep))*step(0.,up);
    d.thick*=1.-0.86*wipe;
    let k=g.p[4].x; let t=tearAt(p); let gone=smoothstep(-0.015,0.035,k-t);
    d.lip=smoothstep(0.075,0.,abs(k-t+0.012))*step(0.001,k);
    d.cover=min(sat(d.thick*1.15)*(0.90+0.2*(speck-0.5)),0.90);
    d.cover=mix(d.cover,(0.05+0.42*gap)*smoothstep(1.35,0.9,k),gone);
    let e=0.012; let a=soft3(p*2.3); let b=fine3(p*5.7);
    d.bump=vec3f(soft3(p*2.3+vec3f(e,0.,0.))-a,soft3(p*2.3+vec3f(0.,e,0.))-a,soft3(p*2.3+vec3f(0.,0.,e))-a)*3.0
        +vec3f(fine3(p*5.7+vec3f(e,0.,0.))-b,fine3(p*5.7+vec3f(0.,e,0.))-b,fine3(p*5.7+vec3f(0.,0.,e))-b)*1.1*sat(1.-px*90.);
    if(px<0.0009) {
        // Close enough to see that it is powder: grains, clots, a few fibres.
        let q=vec3f(p.x*0.80+p.z*0.60,p.y,p.z*0.80-p.x*0.60); let h=0.0016; let k=sat(1.4-px*1500.);
        let c0=fine3(q*17.); let c1=fine3(q*47.);
        d.bump=d.bump*(1.-0.6*k)+k*(vec3f(fine3(q*17.+vec3f(h*17.,0.,0.))-c0,fine3(q*17.+vec3f(0.,h*17.,0.))-c0,fine3(q*17.+vec3f(0.,0.,h*17.))-c0)*1.3
            +vec3f(fine3(q*47.+vec3f(h*30.,0.,0.))-c1,fine3(q*47.+vec3f(0.,h*30.,0.))-c1,fine3(q*47.+vec3f(0.,0.,h*30.))-c1)*0.9);
        d.cover=sat(d.cover+k*(c0*0.6+c1*0.5-0.55)*0.45*smoothstep(0.02,0.35,d.cover));
    }
    return d;
}
fn hullMat(a:Varying,n0:vec3f,px:f32)->Mat {
    let p=a.q; let body=(a.part&512u)==0u; let s=a.uv.x; let th=abs(a.uv.y);
    // Which covering: black tile, white tile, quilted blanket on the back, carbon at the tip.
    let blanket=body && s>8.6 && th<1.75 || !body && n0.y>-0.2 && abs(n0.y)<0.93 && p.y>2.0;
    let size=select(0.205,0.62,blanket); let c=cell(p,n0,size);
    // Judge the colour at the middle of the tile so the edge between colours is stepped.
    let pc=p+c.a*(0.5-c.f.x)*size+c.b*(0.5-c.f.y)*size;
    let r1=hash(c.id*1.7+3.); let r2=hash(c.id*2.3+11.); let r3=hash(c.id+29.); let r4=hash(c.id*3.1+47.);
    var dark=0.;
    if(body) {
        let sc=-pc.x; let edge=midy(clamp(sc,0.,34.))-0.30+0.55*smoothstep(4.5,0.,sc);
        dark=step(pc.y,edge);
        // Round the windscreen, and an apron of black running down to the nose.
        let w=sc-4.75; let zc=abs(pc.z);
        if(pc.y>0. && sc>3.62 && sc<6.05 && zc<2.05-0.25*w) { dark=1.; }
        if(sc<1.15) { dark=1.; }
    } else { dark=step(n0.y,-0.15); let w=pc; if(w.y<2. && n0.y>0. && r4<0.0) { dark=1.; } }
    let gapw=select(0.0021,0.0035,blanket)*(0.7+0.7*r2);
    let e=min(min(c.f.x,1.-c.f.x),min(c.f.y,1.-c.f.y))*size;
    let gap=mix(sat((gapw-e)/max(px,0.0004)+0.5),4.*gapw/size,sat(px/size*2.5));
    // Tile faces: slightly proud, slightly crooked, rounded shoulders.
    var t=(vec2f(r1,r2)-0.5)*select(0.020,0.05,blanket);
    let side=(c.f-0.5)*2.; let soft=select(0.011,0.20,blanket);
    let d2=vec2f(min(c.f.x,1.-c.f.x),min(c.f.y,1.-c.f.y))*size;
    t+=sign(side)*pow(1.-min(d2/soft,vec2f(1.)),vec2f(2.))*select(0.85,0.55,blanket)*sat(1.3-px/soft*1.3);
    if(blanket) { let st=sin(c.f*size*2.*PI/0.052); t+=vec2f(cos(c.f.x*size*2.*PI/0.052),cos(c.f.y*size*2.*PI/0.052))*0.10*sat(1.-px*60.); }
    var n=unit(n0+c.a*t.x+c.b*t.y);
    let mott=soft3(p*1.7+r3); let grain=fine3(p*7.3);
    var base=mix(vec3f(0.80,0.795,0.775),vec3f(0.68,0.67,0.64),r1*r1)*(0.90+0.16*mott);
    if(r3>0.93) { base*=vec3f(0.80,0.78,0.73); }
    base=mix(base,mix(vec3f(0.026,0.027,0.030),vec3f(0.062,0.061,0.060),r2*r2)*(0.8+0.5*mott),dark);
    var rough=mix(mix(0.62,0.85,r2),mix(0.26,0.50,r1),dark);
    if(body && s<0.95) { base=vec3f(0.085,0.082,0.080)*(0.7+0.6*mott); rough=0.55; n=n0; }
    // Chips at corners show pale silica.
    let corner=length(min(c.f,1.-c.f))*size; let nick=fine3(p*3.7+0.2)*0.6+fine3(p*11.3)*0.4; let chip=smoothstep(0.0025,-0.0015,corner-0.030*step(0.86,r4)*(nick-0.28)-0.006*step(0.74,fine3(p*1.9)))*step(0.30,nick);
    if(!blanket) { base=mix(base,vec3f(0.62,0.58,0.50),chip*0.8); rough=mix(rough,0.9,chip); }
    let ink=select(number(c,px),0.,blanket)*smoothstep(0.34,0.72,mott*0.55+0.35*soft3(p*9.)+0.30*r1+0.05)*(0.35+0.65*r4);
    base=mix(base,mix(vec3f(0.07,0.08,0.10),vec3f(0.60,0.57,0.47),dark),ink*0.62);
    // Old water marks run down from the seams.
    let streak=smoothstep(0.52,0.75,soft3(vec3f(p.x*2.7,p.y*0.16,p.z*2.7)))*(1.-abs(n0.y));
    base*=1.-0.28*streak*(1.-dark);
    let close=sat(1.5-px*2600.)*(1.-f32(blanket));
    if(close>0.) {
        let t2=c.uv+r1*7.; let q3=vec3f(t2.x*0.83+t2.y*0.56,t2.y*0.83-t2.x*0.56,r3); let pit=smoothstep(0.80,0.90,fine3(q3*21.))+0.6*smoothstep(0.84,0.92,fine3(q3*43.+0.3));
        let s1=abs(soft3(vec3f(q3.x*1.1,q3.y*7.,r2))-0.5); let s2=abs(soft3(vec3f(q3.y*1.3+q3.x*0.7,q3.x*9.,r1))-0.5); let scratch=(smoothstep(0.006,0.,s1)+smoothstep(0.004,0.,s2))*smoothstep(0.5,0.62,soft3(q3*1.7+0.4));
        base=mix(base,base*0.30,pit*close*0.8); base=mix(base,vec3f(0.23,0.22,0.20),scratch*close*0.45); rough=mix(rough,0.8,max(pit,scratch)*close*0.6);
        n=unit(n+(c.a*(fine3(q3*21.+vec3f(0.05,0.,0.))-fine3(q3*21.))+c.b*(fine3(q3*21.+vec3f(0.,0.05,0.))-fine3(q3*21.)))*0.30*close);
        base*=1.-0.22*close*(fine3(q3*3.3)-0.35);
    }
    var d=dustOn(p,n0,gap,px);
    // Powder lies along the lower lip of each tile and packs the joint under it.
    d.cover=max(d.cover,close*dark*0.8*smoothstep(0.022,0.0,c.f.y*size-0.004*soft3(p*7.))*(0.35+0.9*soft3(p*3.3)));
    // On the black flanks it is only a film, and rain has cut through it to the glaze.
    let film=dark*smoothstep(0.35,0.0,n0.y); let washed=smoothstep(0.40,0.60,soft3(vec3f(p.x*3.3,p.y*0.22,p.z*2.1))+0.22*(mott-0.5));
    d.cover*=1.-film*(0.45+0.40*washed)*smoothstep(0.0,0.03,c.f.y*size);
    base=mix(base*(1.-0.93*gap),dustColour()*(0.72+0.55*mott)*(0.88+0.24*grain)*(0.90+0.20*r1)*(1.-0.42*gap),d.cover*(1.-0.45*gap*(1.-d.thick*0.5)));
    n=unit(mix(n,unit(n0+(n-n0)*0.62-d.bump*0.5),sat(d.cover*1.15)));
    // The torn edge of a sheet stands up and catches the light.
    base=mix(base,vec3f(0.46,0.39,0.30),d.lip*0.75); n=unit(n+vec3f(0.9,0.,0.)*d.lip);
    rough=mix(rough,0.95,d.cover);
    // Frost: heaviest low on the flank, where the tanks are, following the seams.
    let f=g.p[4].y*smoothstep(0.52,0.92,soft3(p*vec3f(0.10,0.22,0.22)+0.6)*0.60+tex3(p*0.9).g*0.22+fine3(p*4.3)*0.16+0.34*smoothstep(8.,17.,-p.x)-0.16*smoothstep(0.2,1.,n0.y)-0.16+0.05*gap);
    base=mix(base,vec3f(0.60,0.65,0.70)*(0.75+0.35*grain),f*0.75); rough=mix(rough,0.5,f);
    n=unit(n+(vec3f(grain,fine3(p*8.1+0.3),fine3(p*7.7+0.6))-0.5)*0.30*f);
    return Mat(base,n,rough,0.,vec3f(0.),1.-0.85*gap*(1.-d.cover*0.6));
}

// ---------------------------------------------------------------- hall materials
fn steelMat(a:Varying,n0:vec3f,px:f32)->Mat {
    let p=a.q; let big=soft3(p*0.13+0.4); let mid=soft3(p*0.61); let fine=soft3(p*2.7); let speck=fine3(p*6.);
    var rust=smoothstep(0.50,0.66,big*0.45+mid*0.35+fine*0.28);
    var base=a.tint*(0.70+0.6*fine); let rusty=mix(vec3f(0.155,0.062,0.026),vec3f(0.27,0.125,0.052),fine)*(0.55+0.8*speck);
    if((a.part&256u)!=0u) {
        // Open bar grating: dark slots between bright worn bars.
        let q=fract(p.xz/vec2f(0.10,0.034)); let bar=max(smoothstep(0.42,0.36,abs(q.y-0.5)*1.0+0.12),smoothstep(0.44,0.40,abs(q.x-0.5)))*0.+max(step(0.66,q.y),step(0.90,q.x));
        let k=mix(bar,0.42,sat(px*28.)); base=mix(vec3f(0.012),base*1.4,k); rust*=k;
    }
    base=mix(base,rusty,rust*0.85);
    base*=1.-0.35*smoothstep(0.5,0.7,soft3(vec3f(p.x*1.3,p.y*0.08,p.z*1.3)));
    let lie=smoothstep(0.35,0.9,n0.y)*0.75*(0.5+0.8*mid); base=mix(base,dustColour()*0.8,lie);
    let n=unit(n0+(vec3f(speck,fine3(p*6.4+0.3),fine3(p*5.7+0.6))-0.5)*0.18*(0.4+rust));
    return Mat(base,n,mix(0.48,0.9,max(rust,lie)),0.,vec3f(0.),1.);
}
fn sole(q:vec2f)->vec2f {
    // One boot print, toe towards +x. Returns depth and tread. Metres.
    let ball=pow(pow(abs(q.x-0.050)/0.108,2.6)+pow(abs(q.y)/0.051,2.6),1./2.6); let heel=pow(pow(abs(q.x+0.105)/0.046,3.)+pow(abs(q.y-0.002)/0.038,3.),1./3.);
    let waist=max(abs(q.x+0.03)-0.06,abs(q.y)-0.037)/0.045+1.;
    let d=min(min(ball,heel),waist); let tread=smoothstep(0.2,0.45,abs(fract(q.x*46.+abs(q.y)*14.)-0.5)*2.);
    return vec2f(smoothstep(1.16,0.86,d),tread*step(d,0.90));
}
fn prints(p:vec3f)->vec3f {
    // Many visits, one route: in from the dark, up to the nose, and back. x = mark, y = tread, z = soft wear.
    var mark=0.; var tread=0.; var wear=0.;
    for(var i=0;i<19;i+=1) {
        let f=f32(i); let back=f32(i&1); let drift=(hash(vec2f(f,3.1))-0.5)*(0.7+1.9*hash(vec2f(f,6.4))); let u=sat((30.-p.x)/29.);
        let line=drift*(1.-u*0.45)+1.1*sin(p.x*0.15+f*0.9)*(1.-u*0.6); let off=p.z-line; if(abs(off)>0.42) { continue; }
        wear+=smoothstep(0.30,0.,abs(off))*0.085;
        let stride=0.66+0.12*hash(vec2f(f,8.)); let walk=p.x/stride+hash(vec2f(f,1.7));
        for(var j=0;j<2;j+=1) {
            let k=floor(walk)+f32(j); let left=select(-1.,1.,fract(k*0.5)>0.25);
            var q=vec2f((walk-k)*stride+0.05*(hash(vec2f(k,f+2.))-0.5),off-left*0.10-0.04*(hash(vec2f(k,f))-0.5));
            let a=0.14*left+(hash(vec2f(k,f+5.))-0.5)*0.24; q=vec2f(q.x*cos(a)-q.y*sin(a),q.x*sin(a)+q.y*cos(a));
            if(back<0.5) { q.x=-q.x; }
            let m=sole(q); let fresh=0.40+0.60*hash(vec2f(f,21.)); if(m.x*fresh>mark) { mark=m.x*fresh; tread=m.y; }
        }
    }
    return vec3f(mark,tread,min(wear,0.6))*smoothstep(0.9,1.8,p.x);
}
fn floorMat(a:Varying,n0:vec3f,px:f32)->Mat {
    let p=a.q; let big=soft3(vec3f(p.xz*0.021,0.3)); let mid=soft3(vec3f(p.xz*0.12,0.6)); let fine=soft3(vec3f(p.xz*0.83,0.1)); let speck=fine3(vec3f(p.xz*4.1,0.7));
    let slab=fract(p.xz/vec2f(4.9,4.86)); let joint=sat((0.012-min(min(slab.x,1.-slab.x),min(slab.y,1.-slab.y))*4.9)/max(px,0.002)+0.5);
    var base=vec3f(0.150,0.143,0.132)*(0.55+0.55*mid+0.45*fine)*(0.85+0.3*speck);
    base*=1.-0.55*smoothstep(0.50,0.66,soft3(vec3f(p.zx*0.057,0.9)));
    let crack=smoothstep(0.018,0.,abs(soft3(vec3f(p.xz*0.11,0.42))-0.5))*smoothstep(0.45,0.6,mid);
    base*=1.-0.6*max(joint,crack);
    let grit=fine3(vec3f(p.xz*13.,0.4)); let near=sat(1.35-length(a.p-g.eye.xyz)*g.res.w*2./g.res.y*330.); base*=1.+near*((grit-0.5)*0.9+(fine3(vec3f(p.zx*31.,0.8))-0.5)*0.7);
    let stone=smoothstep(0.76,0.82,fine3(vec3f(p.xz*1.9,0.15)))*near; base=mix(base,vec3f(0.19,0.17,0.145)*(0.5+speck),stone*0.8);
    // Thirty years of dust, thinner where water stands.
    let k=big*0.62+mid*0.38; let dry=smoothstep(1.,4.5,max(abs(p.z)-1.6,-p.x)); let wet=smoothstep(0.525,0.565,k)*dry;
    let damp=smoothstep(0.46,0.54,k)*dry; let dust=(1.-damp)*(0.62+0.5*(fine-0.3));
    let e=0.007; var n=unit(n0+vec3f(speck-0.5,0.,fine3(vec3f(p.xz*4.1+3.3,0.2))-0.5)*0.055);
    var rough=0.88; base=mix(base,dustColour()*(0.75+0.5*fine),dust*0.9);
    if(g.p[15].z>0. && p.x>0.9 && abs(p.z)<3.6) {
        let m=prints(p); let mx=prints(p+vec3f(e,0.,0.)); let mz=prints(p+vec3f(0.,0.,e));
        let h=vec3f(m.x*(1.-0.45*m.y),mx.x*(1.-0.45*mx.y),mz.x*(1.-0.45*mz.y));
        base=mix(mix(base,dustColour()*(0.95+0.35*fine),0.75*g.p[15].z*smoothstep(3.6,2.2,abs(p.z))),vec3f(0.036,0.034,0.032)*(0.6+0.8*speck),sat(m.x*(0.66+0.30*m.y)*(0.72+0.5*fine)+m.z*0.60)*g.p[15].z);
        n=unit(n+vec3f(h.y-h.x,0.,h.z-h.x)*0.26*g.p[15].z);
    }
    base*=mix(1.,0.42,damp*(1.-wet)); rough=mix(rough,0.35,damp);
    let ripple=(vec2f(soft3(vec3f(p.xz*0.9,g.eye.w*0.13)),soft3(vec3f(p.zx*0.9,g.eye.w*0.12)))-0.5)*0.012;
    n=unit(mix(n,vec3f(ripple.x,1.,ripple.y),wet)); base=mix(base,vec3f(0.012,0.013,0.012),wet); rough=mix(rough,0.035,wet);
    return Mat(base,n,rough,0.,vec3f(0.),1.-0.6*crack);
}
fn wallMat(a:Varying,n0:vec3f,px:f32)->Mat {
    let p=a.q; let along=select(p.x,p.z,abs(n0.x)>0.5); let flat_=abs(n0.y)>0.5;
    let w=along/0.21*2.*PI; let k=sat(1.-px*9.); let t=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),abs(n0.x)>0.5);
    let n=unit(n0+t*cos(w)*0.75*k); let mid=soft3(p*0.23+0.1); let fine=soft3(p*1.7);
    let run=soft3(vec3f(along*1.1,p.y*0.035,0.5)); let rust=smoothstep(0.52,0.70,run*0.7+mid*0.4);
    var base=a.tint*(0.6+0.6*fine); base=mix(base,mix(vec3f(0.12,0.05,0.022),vec3f(0.23,0.11,0.05),fine),rust*0.8);
    return Mat(base*(1.-0.30*k*(0.5-0.5*sin(w))),n,0.72,0.,vec3f(0.),1.);
}
fn groundMat(a:Varying,n0:vec3f,px:f32)->Mat {
    let p=a.q; let q=p-vec3f(-486.,-6.,0.); let mid=soft3(p*0.06+0.3); let fine=soft3(p*0.41); let speck=fine3(p*2.3);
    var base=a.tint*0.62*(0.5+0.35*mid+0.45*fine)*(0.8+0.4*speck);
    let slab=fract(p.xz/5.); let joint=sat((0.02-min(min(slab.x,1.-slab.x),min(slab.y,1.-slab.y))*5.)/max(px,0.004)+0.5)*step(0.5,n0.y);
    base*=1.-0.6*joint;
    // Scorched round the flame hole, oily along the roads, painted lines.
    let r=length(q.xz); base=mix(base,vec3f(0.028,0.025,0.022),smoothstep(17.,4.,r+6.*(mid-0.5)+3.*(fine-0.5))*0.9);
    base*=1.-0.35*smoothstep(0.40,0.75,soft3(vec3f(p.xz*0.021,0.8))*0.7+fine*0.3);
    let ring=abs(r-52.); if(n0.y>0.5) { let line=sat((0.10-abs(ring-3.4))/max(px,0.02)+0.5); base=mix(base,vec3f(0.50,0.47,0.40),line*0.6*smoothstep(0.35,0.55,fine)); base*=1.-0.35*smoothstep(3.6,2.6,ring); }
    let edge=smoothstep(105.,135.,r)*step(0.5,n0.y); base=mix(base,vec3f(0.17,0.135,0.085)*(0.5+0.9*fine),edge*smoothstep(0.35,0.6,mid+0.4*edge));
    return Mat(base,unit(n0+(vec3f(speck,0.5,fine3(p*2.1+0.4))-0.5)*0.16),0.86,0.,vec3f(0.),1.);
}

// ---------------------------------------------------------------- what surfaces reflect
fn hallEnv(o:vec3f,r:vec3f,rough:f32)->vec3f {
    // Glazed bands overhead and in both side walls, seen from o along r. Hall frame.
    var c=mix(g.p[11].rgb*0.6,g.p[10].rgb*0.55,smoothstep(-0.4,0.6,r.y));
    let ty=(74.-o.y)/max(r.y,0.02); let tz=(34.*sign(r.z)-o.z)/(abs(r.z)+1e-3)*sign(r.z); let blur=0.25+rough*5.;
    if(r.y>0.02 && ty<abs(tz)) {
        let q=o+r*ty; let b=blur*(1.+ty*0.02);
        let band=smoothstep(3.4+b,3.4-b*0.6,abs(abs(q.z)-12.6))+smoothstep(1.9+b,1.9-b*0.6,abs(q.z));
        let grid=0.35+1.1*smoothstep(0.35,0.65,soft3(vec3f(q.x*0.06,0.3,q.z*0.06)));
        c+=band*grid*vec3f(0.95,1.0,1.02)*g.p[10].w*smoothstep(90.,40.,abs(q.x+20.));
    } else if(abs(r.z)>1e-3) {
        let t=abs(tz); let q=o+r*t; let bay=abs(fract((q.x+82.)/8.4286)-0.5)*8.4286; let b=blur*(0.6+t*0.012);
        let win=smoothstep(2.2+b,2.2-b*0.6,bay)*smoothstep(5.-b*2.,5.+b,q.y)*smoothstep(63.+b,63.-b,q.y)*(1.-smoothstep(1.5+b,1.5-b*.5,abs(q.y-34.5)));
        c+=win*vec3f(0.95,1.,1.05)*g.p[10].w*0.55;
    }
    return c;
}
fn openEnv(r:vec3f,rough:f32)->vec3f {
    // Outside: sky above, ground below, a soft sun, the floods, the fire under us. r in the world.
    let hz=exp(-abs(r.y)*mix(9.,2.5,rough)); var c=mix(g.p[11].rgb,g.p[10].rgb,smoothstep(-0.12-rough*0.3,0.12+rough*0.3,r.y));
    c+=g.p[10].rgb*hz*0.9;
    let s=max(dot(r,g.p[1].xyz),0.); c+=vec3f(1.,0.62,0.32)*g.p[1].w*0.05*pow(s,mix(60.,6.,rough));
    let v=(g.w2s*vec4f(r,0.)).xyz; let aft=sat(-v.x*0.7+0.3); c+=g.p[12].rgb*(0.25*aft+3.*pow(aft,mix(14.,3.,rough)));
    for(var i=0;i<8;i+=1) { let a=0.42+f32(i)*0.7854; let d=unit(vec3f(cos(a)*66.,34.-min(g.p[2].x+30.,400.),sin(a)*66.)); c+=vec3f(1.,0.97,0.90)*g.p[11].w*1.6*pow(sat(dot(r,d)),mix(900.,24.,rough)); }
    return c;
}
fn blocked(p:vec3f,r:vec3f)->f32 {
    // Is the ship in the way of this reflection? Its underside is black.
    var t=0.6; for(var i=0;i<16;i+=1) { let q=p+r*t; let d=min(skin(q),max(max(abs(q.y+1.4)-0.5,q.x+14.),max(-q.x-33.,abs(q.z)-0.62*(-q.x-9.)))); if(d<0.06) { return 1.; } t+=max(d*0.8,0.15); if(t>40.) { break; } }
    return 0.;
}
fn environment(p:vec3f,r:vec3f,rough:f32)->vec3f {
    let rw=(g.s2w*vec4f(r,0.)).xyz; let inside=g.p[0].z;
    var c=vec3f(0.); if(inside>0.) { c+=inside*hallEnv((g.s2w*vec4f(p,1.)).xyz,rw,rough); } if(inside<1.) { c+=(1.-inside)*openEnv(rw,rough); }
    return c;
}
fn ambient(p:vec3f,n:vec3f)->vec3f {
    let w=(g.s2w*vec4f(n,0.)).xyz; let inside=g.p[0].z;
    var c=mix(g.p[11].rgb,g.p[10].rgb,0.5+0.5*w.y);
    c+=inside*g.p[10].rgb*0.55*abs(w.z);
    // Daylight from the opening doors, felt more the nearer you are to them.
    c+=g.p[12].rgb*sq(sat(0.5-0.5*n.x))*1.15;
    return c;
}
fn ggx(n:vec3f,v:vec3f,l:vec3f,rough:f32,f0:vec3f)->vec3f {
    let h=unit(v+l); let a=max(rough*rough,0.004); let nh=sat(dot(n,h)); let nl=sat(dot(n,l)); let nv=max(dot(n,v),0.03);
    let d=a*a/(PI*sq(nh*nh*(a*a-1.)+1.)); let k=(rough+1.)*(rough+1.)/8.;
    let vis=0.25/((nl*(1.-k)+k)*(nv*(1.-k)+k)); return (f0+(1.-f0)*pow(1.-sat(dot(v,h)),5.))*min(d*vis*nl,40.);
}
fn torch(p:vec3f,n:vec3f,a:vec4f,b:vec4f)->f32 {
    if(a.w<=0.) { return 0.; } let v=a.xyz-p; let d2=dot(v,v); let l=v/sqrt(d2);
    let c=dot(-l,b.xyz); let r=acos(min(c,1.))/b.w; let ring=0.75+0.35*smoothstep(0.5,0.85,r);
    return a.w*sat(dot(n,l))*(smoothstep(1.,0.72,r)*ring+0.05*smoothstep(3.,0.8,r))/(d2+0.4);
}
fn lampGlow(id:f32)->f32 {
    if(id<0.5) { return g.p[5].x; } if(id<1.5) { return g.p[5].y; } if(id<2.5) { return g.p[5].z; }
    if(id<10.) { return smoothstep(0.,0.06,g.p[5].w-(id-3.)/5.)*0.8; } if(id<20.5) { return g.p[11].w*26.; } if(id<21.5) { return g.p[12].w*9.; } return strike(i32(id-21.5))*14.;
}
fn cabinLight(p:vec3f,n:vec3f)->vec3f {
    var c=vec3f(0.); let z=vec3f(0.48,0.20,0.77); // the three lamps, just proud of the panel
    for(var i=0;i<3;i+=1) { let v=vec3f(-4.60,0.725,z[i])-p; let d2=dot(v,v); c+=vec3f(1.,0.40,0.065)*g.p[5][i]*sat(dot(n,v)/sqrt(d2)*0.6+0.4)/(d2*9.+0.09); }
    let v=vec3f(-5.7,0.35,0.)-p; c+=vec3f(1.,0.62,0.32)*g.p[5].w*0.30*sat(dot(n,unit(v))*0.5+0.5)/(dot(v,v)+0.5);
    return c;
}

fn material(a:Varying,n:vec3f,px:f32)->Mat {
    let p=a.q; let fine=soft3(p*1.9); let speck=fine3(p*6.3);
    switch(a.mat) {
        case 0u: { return steelMat(a,n,px); }
        case 1u: { return floorMat(a,n,px); }
        case 2u: { return hullMat(a,n,px); }
        case 3u: {
            // Dirty glass with the day behind it.
            let grime=soft3(p*0.23)*0.45+soft3(vec3f(p.x*1.1,p.y*0.16,p.z*1.1))*0.40+fine3(p*1.7)*0.25;
            return Mat(vec3f(0.03),n,0.5,0.,g.p[10].w*vec3f(0.92,1.,1.03)*a.tint*a.tint*mix(0.22,1.05,smoothstep(0.80,0.30,grime)),1.);
        }
        case 4u: { let stain=0.25+0.5*smoothstep(0.35,0.75,soft3(p*0.31)*0.6+soft3(p*2.3)*0.4); var m=Mat(a.tint*(0.6+0.7*fine),unit(n+(vec3f(speck,fine3(p*6.+0.4),fine3(p*5.8+0.7))-0.5)*0.10),mix(0.34,0.7,stain),0.75*(1.-stain),vec3f(0.),1.);
            let lie=smoothstep(0.2,0.9,n.y)*0.8*step(g.p[4].x,0.3); m.base=mix(m.base,dustColour()*0.8,lie); m.metal*=1.-lie; m.rough=mix(m.rough,0.95,lie);
            if(abs(a.tint.r-0.38)<0.004 && abs(a.tint.b-0.30)<0.006) { let k=a.uv.y/0.017*2.*PI; m.n=unit(m.n+vec3f(0.,-unit(vec3f(0.,p.y,p.z)).z,unit(vec3f(0.,p.y,p.z)).y)*cos(k)*0.55*sat(1.2-px*110.)); m.base*=1.-0.35*sat(1.2-px*110.)*(0.5-0.5*sin(k)); }
            let cold=g.p[4].y*step(0.55,a.tint.r)*0.8; m.base=mix(m.base,vec3f(0.78,0.83,0.88),cold); return m; }
        case 5u,7u: { let dusty=0.45*smoothstep(0.1,0.95,n.y)*(0.5+fine)+0.10*speck; if(a.mat==5u && a.tint.r>0.03) { return Mat(mix(a.tint*(0.55+0.5*speck+0.3*fine3(p*17.)),dustColour()*0.8,dusty),unit(n+(vec3f(speck,fine3(p*9.),fine3(p*13.))-0.5)*0.12),mix(0.52,0.95,dusty),0.,vec3f(0.),1.); } if(a.tint.r<0.01) { return Mat(vec3f(0.002),n,1.,0.,vec3f(0.),0.15); } return Mat(a.tint*(0.6+0.8*fine)+dustColour()*0.35*smoothstep(0.3,1.,n.y),n,0.8,0.,vec3f(0.),1.); }
        case 6u: { if(a.uv.x<2.5) {
                // A moulded amber lens over a filament: hot middle, rings and facets round it.
                let r0=fract(a.uv.x-0.02)/0.4; let level=lampGlow(floor(a.uv.x)+0.1); let ring=0.62+0.38*cos(r0*26.); let facet=0.70+0.30*cos(a.uv.y*18.+floor(r0*4.)*1.57);
                let wire=exp(-sq((r0*sin(a.uv.y)+0.10*sin(r0*cos(a.uv.y)*22.))/0.055))*smoothstep(0.55,0.35,r0);
                let e=vec3f(1.,0.33,0.030)*(1.3+3.0*exp(-r0*r0*3.5))*ring*facet+vec3f(1.,0.62,0.22)*(9.*exp(-r0*r0*16.)+22.*wire);
                return Mat(vec3f(0.16,0.050,0.006),n,0.12,0.,e*level,1.); }
            return Mat(a.tint*0.05,n,0.4,0.,a.tint*a.tint*lampGlow(a.uv.x)*(2.2+3.*sat(dot(n,unit(g.eye.xyz-a.p)))),1.); }
        case 8u: { return Mat(a.tint*(0.5+0.6*fine),n,0.9,0.,vec3f(0.),1.); }
        case 9u: { return Mat(a.tint*(0.7+0.5*fine),unit(n+(speck-0.5)*0.1),0.55,0.,vec3f(0.),1.); }
        case 10u: { return wallMat(a,n,px); }
        case 11u: { return groundMat(a,n,px); }
        case 12u: { return Mat(a.tint*(0.7+0.6*speck),n,0.95,0.,a.tint*g.colB.rgb*g.p[13].w*(0.045+0.20*sat(1.-abs(dot(n,unit(g.eye.xyz-a.p))))),1.); }
        case 14u: { let d=dustOn(p,n,0.,px); let c=mix(a.tint*(0.7+0.7*fine),dustColour()*0.9,sat(d.cover*0.95)); return Mat(c,unit(n-d.bump*0.35*d.cover),mix(0.42,0.95,d.cover),0.,vec3f(0.),1.); }
        default: { return wallMat(a,n,px); }
    }
}
fn shadeAt(a:Varying,m:Mat,v:vec3f,ao:f32)->vec3f {
    let n=m.n; let gn=unit(a.n);
    let sa=lit(mapA,g.sunA,g.lightA,g.colA.w,a.p,gn); let sb=lit(mapB,g.sunB,g.lightB,g.colB.w,a.p,gn)*shaft(a.p);
    let wp=(g.s2w*vec4f(a.p,1.)).xyz; let reach=select(1.,0.035+0.965*smoothstep(52.,14.,length(wp.xz-vec2f(-486.,0.))+0.25*max(-wp.y,0.)),g.p[11].w>0.);
    let f0=mix(vec3f(0.04),m.base,m.metal); let kd=m.base*(1.-m.metal)/PI;
    // Light grazing past a face must not leak through a bent normal.
    let ga=smoothstep(-0.08,0.06,dot(gn,g.lightA.xyz)); let gb=smoothstep(-0.08,0.06,dot(gn,g.lightB.xyz));
    var c=g.colA.rgb*along(a.p)*sa*ga*(kd*sat(dot(n,g.lightA.xyz))+ggx(n,v,g.lightA.xyz,m.rough,f0));
    c+=g.colB.rgb*reach*sb*gb*(kd*sat(dot(n,g.lightB.xyz))+ggx(n,v,g.lightB.xyz,m.rough,f0));
    c*=mix(1.,m.open,0.7);
    if(g.p[3].x>0. && (a.part&255u)!=0u && g.p[2].x<260.) {
        // Firelight on the pad itself: out of the flame hole, out of both ends of the trench, off the smoke above.
        let up_=1.-smoothstep(60.,260.,g.p[2].x); let o=wp-vec3f(-486.,-6.,0.);
        for(var i=0;i<3;i+=1) { let f=vec3f(0.,select(1.5,7.,i==0),select(select(-19.,19.,i==1),0.,i==0))-o; let d2=dot(f,f); let wrap=sat(dot(unit((g.w2s*vec4f(f,0.)).xyz),n)*0.86+0.14);
            c+=m.base*(1.-m.metal*0.6)*g.p[12].rgb*up_*wrap*select(3.4,4.6,i==0)/(1.+d2/24.); }
    }
    let r=reflect(-v,n); var env=environment(a.p,r,m.rough); if(a.mat==1u && m.rough<0.3) { env*=1.-0.97*blocked(a.p,r); }
    let fr=f0+(max(vec3f(1.-m.rough),f0)-f0)*pow(1.-sat(dot(n,v)),5.);
    c+=(m.base*(1.-m.metal)*ambient(a.p,n)+fr*env*mix(1.,0.35,m.rough))*ao*m.open;
    if(g.p[15].y>0.) { let lw=(g.s2w*vec4f(a.p,1.)).xyz; let ln=(g.s2w*vec4f(n,0.)).xyz; c+=(m.base*(1.-m.metal)+0.05)*LAMPC*pendant(lw,ln,1.)*92.*ao; }
    if(g.p[6].w+g.p[8].w>0.) { let w=(g.s2w*vec4f(a.p,1.)).xyz; let wn=(g.s2w*vec4f(n,0.)).xyz; c+=m.base*vec3f(1.,0.93,0.80)*(torch(w,wn,g.p[6],g.p[7])+torch(w,wn,g.p[8],g.p[9])); }
    if((a.mat==9u || a.mat==4u || a.mat==14u || a.mat==6u) && (a.part&255u)==0u && a.q.x<-3.6 && a.q.x>-9. ) { let within=select(smoothstep(0.03,-0.05,skin(a.q)),1.,a.mat==9u); c=c*mix(1.,select(0.7,0.30,a.mat==9u),within)+within*m.base*cabinLight(a.q,n); }
    return c+m.glow;
}
@fragment fn surface(a:Varying)->@location(0) vec4f {
    var n=unit(a.n); let v=unit(g.eye.xyz-a.p); if(dot(n,v)<0. && a.mat!=2u) { n=-n; }
    var b=a; b.n=n; let px=length(a.p-g.eye.xyz)*g.res.w*2./g.res.y/max(sqrt(abs(dot(n,v))),0.25);
    let m=material(b,n,px); let ao=occlusion(a.pos.xy,a.p,n);
    return vec4f(clamp(shadeAt(b,m,v,ao)*g.lens.z,vec3f(0.),vec3f(60000.)),1.);
}
// Cockpit glass. rgb adds, alpha is what still comes through.
@fragment fn glass(a:Varying)->@location(0) vec4f {
    let n=unit(a.n); let v=unit(g.eye.xyz-a.p); let c=sat(dot(n,v)); let p=a.q;
    let clump=soft3(p*1.9+0.3); let speck=fine3(p*6.7); let run=soft3(vec3f(p.x*3.1,p.y*0.35,p.z*3.1));
    // A sleeve has been here: a rough oval rubbed clear, once, a long time ago.
    let q=vec2f(p.z-0.74,(p.y-1.18)*1.25); let oval=length(q)+0.05*(clump-0.5)+0.03*sin(atan2(q.y,q.x)*3.);
    let clear=smoothstep(0.40,0.24,oval); var d=g.p[15].x*(0.74+0.24*clump+0.12*(speck-0.5)+0.10*(soft3(p*0.6)-0.5))*(1.-0.30*smoothstep(0.45,0.75,run));
    d=sat(d*mix(1.,0.16+0.30*smoothstep(0.45,0.62,soft3(vec3f(q.x*3.,q.y*0.7,0.3))),clear));
    let k=g.p[4].x; d*=1.-0.93*smoothstep(-0.02,0.05,k-tearAt(p)*0.6);
    let fres=0.04+0.96*pow(1.-c,5.); let r=reflect(-v,unit(n+(vec3f(clump,run,speck)-0.5)*0.0006));
    let sa=lit(mapA,g.sunA,g.lightA,g.colA.w,a.p,n); let sb=lit(mapB,g.sunB,g.lightB,g.colB.w,a.p,n);
    var o=environment(a.p,r,0.03+0.35*g.p[0].z)*fres*(1.-0.6*d);
    o+=(g.colA.rgb*along(a.p)*sa*ggx(n,v,g.lightA.xyz,0.07,vec3f(0.04))+g.colB.rgb*sb*ggx(n,v,g.lightB.xyz,0.07,vec3f(0.04)))*(1.-d);
    let film=dustColour()*0.9; o+=film*d*(ambient(a.p,n)+(g.colA.rgb*along(a.p)*sa*(abs(dot(n,g.lightA.xyz))+0.15)+g.colB.rgb*sb*abs(dot(n,g.lightB.xyz)))/PI);
    // The lamps glow a little in the film.
    let l=vec3f(-4.55,0.74,0.48)-p; o+=vec3f(1.,0.36,0.050)*(g.p[5].x+g.p[5].y+g.p[5].z)*0.012*(0.10+0.55*d)/(dot(l,l)*3.+0.05);
    return vec4f(clamp(o*g.lens.z,vec3f(0.),vec3f(60000.)),(1.-fres)*(1.-0.9*d));
}
