// Furnace, crystal and wafer. Local seconds.
fn of_rx(p:vec3f,angle:f32)->vec3f {
    let c=cos(angle); let s=sin(angle); return vec3f(p.x,c*p.y-s*p.z,s*p.y+c*p.z);
}
fn of_ry(p:vec3f,angle:f32)->vec3f {
    let c=cos(angle); let s=sin(angle); return vec3f(c*p.x+s*p.z,p.y,-s*p.x+c*p.z);
}
fn of_growth(t:f32)->f32 { return smoothstep(3.95,7.25,t); }
fn of_lift(t:f32)->f32 { return 0.79*smoothstep(7.25,7.9,t); }
fn of_tilt(t:f32)->f32 { return -PI*0.5*smoothstep(7.6,8.95,t); }
fn of_spin(t:f32)->f32 { return 0.38*max(min(t,8.1)-3.85,0.); }
fn of_top(t:f32)->f32 {
    if(t<3.95) { return mix(3.,0.36,smoothstep(2.95,3.85,t)); }
    return 0.36+4.8*of_growth(t)+of_lift(t);
}
fn of_boulePoint(p:vec3f,t:f32)->vec3f {
    let top=of_top(t); let height=max(0.002,4.8*of_growth(t));
    let radius=mix(0.058,1.,smoothstep(3.98,4.97,t));
    let local=vec3f(p.x*radius,(p.y-1.)*height,p.z*radius);
    return vec3f(0.,top,0.)+of_rx(of_ry(local,of_spin(t)),of_tilt(t));
}
fn of_waferCenter(t:f32)->vec3f {
    if(t<10.08) { return of_boulePoint(vec3f(0.),t); }
    let u=smoothstep(10.08,11.45,t);
    return mix(vec3f(0.,5.95,4.8),vec3f(8.,1.33,4.8),u)
        +vec3f(0.,0.65,1.15)*sin(PI*u);
}
fn of_waferTurn(p:vec3f,t:f32)->vec3f {
    let u=smoothstep(10.08,11.45,t);
    let pitch=mix(PI+of_tilt(t),0.,u)+0.12*sin(PI*u);
    return of_rx(of_ry(p,of_spin(t)*(1.-u)),pitch);
}
fn of_forkTurn(p:vec3f,t:f32)->vec3f {
    return of_waferTurn(p,max(t,8.95));
}
fn of_forkCenter(t:f32)->vec3f {
    let engage=smoothstep(8.10,9.60,t);
    let center=mix(vec3f(4.7,2.5,3.6),of_waferCenter(max(t,8.95)),engage);
    let withdraw=smoothstep(11.58,12.18,t);
    return center+vec3f(2.8*withdraw,0.36*smoothstep(11.46,11.65,t),1.5*withdraw);
}
fn of_wrist(t:f32)->vec3f {
    return of_forkCenter(t)+of_forkTurn(vec3f(0.,0.10,-0.94),t);
}
fn of_elbow(t:f32)->vec3f {
    let start=vec3f(4.4,1.,2.4); let delta=of_wrist(t)-start;
    let axis=unit(delta);
    let bend=unit(vec3f(0.,1.,0.)-axis*axis.y);
    return start+delta*0.5+bend*sqrt(max(0.01,4.2*4.2-dot(delta,delta)*0.25));
}
fn of_armPoint(p:vec3f,a:vec3f,b:vec3f)->vec3f {
    let axis=b-a; let along=unit(axis); let side=unit(cross(along,vec3f(0.,0.,1.)));
    let depth=unit(cross(side,along));
    return a+side*p.x+axis*p.y+depth*p.z;
}
fn of_armNormal(n:vec3f,a:vec3f,b:vec3f)->vec3f {
    let axis=unit(b-a); let side=unit(cross(axis,vec3f(0.,0.,1.)));
    return unit(side*n.x+axis*n.y/max(length(b-a),0.001)+cross(side,axis)*n.z);
}
fn of_scan(t:f32)->f32 {
    return mix(1.25,-1.25,smoothstep(11.65,13.50,t));
}
fn of_power(t:f32)->f32 {
    return smoothstep(11.62,11.78,t)*(1.-smoothstep(13.40,13.60,t));
}
fn of_written(q:vec2f,t:f32)->f32 {
    return smoothstep(of_scan(t)-0.025,of_scan(t)+0.025,q.y)*smoothstep(11.65,11.72,t);
}
// The wire, rollers, reflected line and throw-off share this carriage travel.
fn of_wireY(t:f32)->f32 { return 7.10-2.30*smoothstep(9.05,10.04,t); }
fn of_chord(t:f32)->f32 {
    return sqrt(max(0.,sq(1.005)-sq(of_wireY(t)-5.95)));
}
fn of_touch(t:f32)->f32 {
    return 1.-smoothstep(0.94,1.005,abs(of_wireY(t)-5.95));
}
fn of_swarfAge(seed:f32,t:f32)->f32 {
    // Each fleck is released once, at a different point along the cut.
    return (t-(9.195+0.695*hash(vec2f(seed*419.,7.))))/0.145;
}
fn of_hero(t:f32)->vec3f { return vec3f(0.,3.30-2.94*smoothstep(0.48,2.62,t),0.); }
fn of_dust(seed:f32,t:f32)->vec3f {
    let phase=fract(seed*17.71+t*0.27);
    let angle=seed*723.1;
    let radius=0.24+1.7*hash(vec2f(seed*91.,6.));
    var center=vec3f(cos(angle)*radius,5.2-phase*phase*6.3,sin(angle)*radius-0.7);
    // Preserve the first grain's silhouette; secondary glints are behind it.
    if(abs(center.x)<0.24 && abs(center.y-3.3)<0.4 && center.z> -0.2) { center.z-=0.8; }
    return center-vec3f(0.,14.*smoothstep(2.1,2.95,t),0.);
}

fn windPose(a:Vertex)->Pose {
    let material=u32(round(a.tint.a*255.)); let t=g.eye.w;
    var p=a.p; var n=unit(a.n.xyz);
    if(material==9u) {
        let dissolve=1.-smoothstep(1.92,2.52,t);
        p=of_rx(of_ry(p,0.15+t*1.05),0.2+t*0.72)*max(0.001,dissolve)+of_hero(t);
        n=of_rx(of_ry(n,0.15+t*1.05),0.2+t*0.72);
        if(t>2.62) { p.y-=100.; }
    } else if(material==10u) {
        let spin=a.uv.x*93.+t*(1.4+3.*a.uv.x);
        p=of_rx(of_ry(p,spin),spin*0.7)+of_dust(a.uv.x,t);
        n=of_rx(of_ry(n,spin),spin*0.7);
    } else if(material==11u) {
        let seed=a.uv.x; let age=fract(seed*13.7+t*0.63);
        let angle=seed*613.; let radial=age*(0.7+2.*hash(vec2f(seed,3.)));
        if(seed<0.7) {
            p*=max(0.01,1.-age); p.y*=2.2;
            p+=vec3f(cos(angle)*radial,0.37+age*3.2-age*age*2.3,sin(angle)*radial);
            if(t<1.55 || t>3.4) { p.y-=100.; }
        } else {
            let life=of_swarfAge(seed,t);
            let u=sat(life);
            let birth=t-0.145*u;
            let side=select(-1.,1.,sin(angle)>0.);
            let speed=0.13+0.23*hash(vec2f(seed*107.,3.));
            let flare=smoothstep(0.,0.11,u)*(1.-smoothstep(0.35,1.,u));
            p*=1.45*flare*of_touch(birth);
            p.x*=1.8;
            p+=vec3f(side*(of_chord(birth)+speed*u),
                of_wireY(birth)+0.055*sin(angle*3.)*u-0.21*u*u,4.745+0.15*u);
        }
    } else if(material==12u) {
        let power=smoothstep(1.18,1.95,t)*(1.-smoothstep(2.52,2.92,t));
        let radial=1.+0.08*sin(p.y*24.-t*19.)+0.035*sin(p.y*71.-t*37.);
        p.x*=radial*max(power,0.001); p.z*=radial*max(power,0.001);
        if(t<1.18 || t>2.92) { p.y-=100.; }
    } else if(material==6u) {
        let r=length(p.xz); let safeR=max(r,0.02);
        let amplitude=mix(0.018,0.005,smoothstep(2.8,3.8,t));
        let phase=r*17.-t*4.1; let edge=1.-smoothstep(2.15,2.4,r);
        p.y+=amplitude*sin(phase)*edge;
        let slope=amplitude*17.*cos(phase)*edge;
        n=unit(vec3f(-p.x/safeR*slope,1.,-p.z/safeR*slope));
    } else if(material==7u) {
        let radius=mix(0.058,1.,smoothstep(3.98,4.97,t));
        n=unit(vec3f(n.x/radius,n.y/max(0.002,4.8*of_growth(t)),n.z/radius));
        p=of_boulePoint(p,t); n=of_rx(of_ry(n,of_spin(t)),of_tilt(t));
        if(t<3.95) { p.y-=100.; }
    } else if(material==8u) {
        let radius=mix(0.058,1.,smoothstep(3.98,4.97,t));
        p.x*=radius; p.z*=radius;
        n=unit(vec3f(n.x/radius,n.y,n.z/radius));
        p.y+=0.008*sin(atan2(p.z,p.x)*13.-t*3.);
        if(t<3.82 || t>7.55) { p.y-=100.; }
    } else if(material==13u || material==14u) {
        if(material==14u) {
            let close=1.-smoothstep(3.78,4.12,t);
            p.x*=1.+close*0.5; p.z*=1.+close*0.5;
            n=unit(vec3f(n.x/(1.+close*0.5),n.y,n.z/(1.+close*0.5)));
        }
        p=vec3f(0.,of_top(t),0.)+of_rx(of_ry(p,of_spin(t)),of_tilt(t));
        n=of_rx(of_ry(n,of_spin(t)),of_tilt(t));
        if(t<2.85) { p.y-=100.; }
    } else if(material==26u) {
        p.y+=of_top(t);
        if(t<2.85) { p.y-=100.; }
    } else if(material>=15u && material<=19u) {
        if(material>=16u && material<=18u) {
            // Keep unexposed traces inside the slice. Coplanar collapsed
            // pads used to leave broken horizontal lines on the saw face.
            let etched=of_written((a.uv-vec2f(0.5))*3.4,t);
            p.y=mix(-0.0015+0.04*p.y,0.00012+p.y,etched);
        }
        if(t<7.25) {
            let radius=mix(0.058,1.,smoothstep(3.98,4.97,t));
            p.x*=radius; p.z*=radius;
            n=unit(vec3f(n.x/radius,n.y,n.z/radius));
        }
        p=of_waferTurn(p,t)+of_waferCenter(t); n=of_waferTurn(n,t);
        if(t<3.95) { p.y-=100.; }
    } else if(material==20u || material==28u) {
        p.y+=of_wireY(t)-7.10;
    } else if(material==21u) {
        p=of_forkTurn(p,t)+of_forkCenter(t); n=of_forkTurn(n,t);
    } else if(material==22u || material==23u) {
        // Crossbar is already behind the subject when the dive begins.
        p+=vec3f(8.,0.,4.8+of_scan(t));
    } else if(material==24u) {
        let start=vec3f(4.4,1.,2.4); let end=of_elbow(t);
        p=of_armPoint(p,start,end); n=of_armNormal(n,start,end);
    } else if(material==25u) {
        let start=of_elbow(t); let end=of_wrist(t);
        p=of_armPoint(p,start,end); n=of_armNormal(n,start,end);
    }
    return Pose(p,unit(n));
}

fn of_line(coord:f32,pitch:f32,width:f32,foot:f32)->f32 {
    let distance=abs(fract(coord/pitch+0.5)-0.5)*pitch;
    let drawn=1.-smoothstep(width,width+max(foot,0.00001),distance);
    return mix(drawn,sat(2.*width/pitch),smoothstep(pitch*0.32,pitch*0.85,foot));
}
fn of_box(q:vec2f,size:vec2f,width:f32,foot:f32)->f32 {
    let distance=abs(max(abs(q.x)-size.x,abs(q.y)-size.y));
    return 1.-smoothstep(width,width+max(foot,0.00001),distance);
}

// The next exposure has a single 1.94-wide die. Register its reflected
// softbox, scribe streets and stacked transverse rails to our .198-wide die.
// Surface coordinates keep the marking sharp through pupil and shutter samples.
fn of_blueSteel(q:vec2f,foot:f32,v:vec3f,t:f32)->vec3f {
    let scale=1.94/0.198;
    let d=q*scale;
    let aa=clamp(foot*scale,0.0001,0.016);
    let cell=floor(d/0.12);
    let panel=d-(cell+0.5)*0.12;
    let pad=1.-smoothstep(0.048,0.053+aa,max(abs(panel.x),abs(panel.y)));
    let streets=max(of_line(d.x,0.12,0.0018,aa),of_line(d.y,0.12,0.0018,aa));
    let variation=hash(cell);
    let lands=of_line(panel.x+0.038,0.025,0.0018,aa)
        *(1.-smoothstep(0.033,0.042+aa,abs(panel.y)))*pad;
    let rail=of_line(d.y-0.012,0.21,0.023,aa)
        *(1.-smoothstep(0.86,0.89,abs(d.x)));
    let bus=of_line(d.y-0.015,0.21,0.0018,aa)*rail;
    let bankX=abs(fract((abs(d.x)-0.255)/0.248+0.5)-0.5)*0.248;
    let bankZ=abs(fract((d.y+0.82)/0.147+0.5)-0.5)*0.147;
    let bank=(1.-smoothstep(0.083,0.093+aa,bankX))*(1.-smoothstep(0.046,0.055+aa,bankZ))
        *smoothstep(0.14,0.17,abs(d.x))*(1.-smoothstep(0.83,0.85,abs(d.x)));
    let cuts=of_line(bankZ,0.0172,0.0012,aa)*bank;
    let brush=noise(vec3f(d.x*42.,d.y*124.,3.7))-0.5;
    let tooth=noise(vec3f(d.x*103.,d.y*66.,6.1))-0.5;
    let micro=1.-smoothstep(0.007,0.016,aa);
    let glint=(brush*0.75+tooth*0.5)*micro;
    let facet=0.68+pad*(0.12+0.26*variation)-0.20*lands-0.17*bank
        +0.24*cuts-0.23*rail+0.36*bus+glint;
    let rd=reflect(-v,vec3f(0.,1.,0.));
    let sweep=1.-smoothstep(14.46,14.94,t);
    let strip=exp(-sq((rd.x+0.175+0.09*sweep+0.022*glint)/0.135));
    let silver=vec3f(0.70,0.84,1.02)*strip*max(0.08,facet);
    let oxide=vec3f(0.013,0.033,0.065)*(0.72+0.32*pad+0.22*variation);
    let grid=vec3f(0.009,0.066,0.125)*streets*(1.-0.69*rail);
    return oxide+silver+grid+vec3f(0.009,0.021,0.034)*(lands+cuts+bus);
}

fn of_circuitSky(rd:vec3f)->vec3f {
    let halo=pow(sat(dot(rd,unit(vec3f(-0.35,0.55,-0.70)))),10.);
    return vec3f(0.0015,0.0030,0.0055)+vec3f(0.006,0.011,0.018)*halo;
}

fn of_handoff(color:vec3f,a:Varying,v:vec3f,foot:f32)->vec3f {
    let t=g.eye.w;
    let q=a.p.xz-vec2f(8.,4.8);
    let extent=max(abs(q.x),abs(q.y));
    // Protect the actual beveled die, pads and core, including the corners.
    // No lens change, screen-space matte or scaling of the chosen square.
    if(a.mat>=16u && a.mat<=18u && extent<0.105) {
        let delay=0.105*sat(q.x/0.198+0.5);
        let develop=smoothstep(14.46+delay,14.835+delay,t);
        return mix(color,of_blueSteel(q,foot,v,t),develop);
    }
    let distanceToDie=length(max(abs(q)-vec2f(0.099),vec2f(0.)));
    // A broad penumbra travels inward. The innermost street goes black by
    // 14.875 s, leaving three complete shutter intervals on the circuit sky.
    let delay=0.17*(1.-smoothstep(0.,0.255,distanceToDie));
    let dim=smoothstep(14.46+delay,14.705+delay,t);
    return mix(color,of_circuitSky(-v),dim);
}

fn of_env(rd:vec3f,t:f32)->vec3f {
    let clean=smoothstep(10.4,11.8,t); let cool=smoothstep(14.,359./24.,t);
    let up=sat(rd.y*0.5+0.5);
    var radiance=mix(vec3f(0.003,0.005,0.009),vec3f(0.025,0.04,0.07),up);
    let strip=exp(-sq((rd.x+rd.y*0.24+0.52)/0.13))*smoothstep(-0.3,0.3,rd.y);
    let blade=exp(-sq((rd.x-rd.y*0.15-0.65)/0.032))*smoothstep(-0.5,0.4,rd.y);
    let roof=exp(-sq((rd.y-0.76)/0.13))*exp(-sq((rd.z-0.2)/0.65));
    radiance+=(vec3f(2.2,3.7,5.8)*strip+vec3f(0.5,1.7,3.8)*blade
        +vec3f(1.8,2.3,3.2)*roof)*(1.-cool*0.8);
    radiance+=vec3f(2.4,0.40,0.025)*pow(sat(-rd.y+0.1),1.3)*(1.-clean);
    let card=exp(-sq((rd.x+rd.z*0.68-0.24-0.9*cool)/0.18))*smoothstep(0.08,0.7,rd.y);
    let cleanroom=mix(vec3f(0.11,0.18,0.27),vec3f(0.025,0.075,0.13),cool)*(0.55+0.45*sat(rd.y))
        +vec3f(2.1,3.1,4.2)*card*(1.-0.8*cool);
    return mix(radiance,cleanroom,clean);
}
fn of_brdf(base:vec3f,metal:f32,rough:f32,n:vec3f,v:vec3f,l:vec3f)->vec3f {
    let halfVec=unit(v+l); let nl=sat(dot(n,l)); let nv=max(0.015,dot(n,v));
    let nh=sat(dot(n,halfVec)); let vh=sat(dot(v,halfVec));
    let alpha2=pow(rough,4.); let distribution=alpha2/(PI*sq(nh*nh*(alpha2-1.)+1.)+0.000001);
    let k=sq(rough+1.)*0.125;
    let geometry=(nl/(nl*(1.-k)+k))*(nv/(nv*(1.-k)+k));
    let f0=mix(vec3f(0.042),base,metal); let fresnel=f0+(vec3f(1.)-f0)*pow(1.-vh,5.);
    return ((vec3f(1.)-fresnel)*base*(1.-metal)/PI
        +distribution*geometry*fresnel/max(4.*nl*nv,0.002))*nl;
}

// Rolled steel against a graphite bed. Keep the light pools in world space
// so they skim across the joints during the orbit instead of following the lens.
fn of_bedLight(a:Varying,n:vec3f,v:vec3f,foot:f32,vis:f32,lit:vec3f)->vec3f {
    let p=a.p;
    let extent=max(abs(p.x-3.)/10.,abs(p.z-1.)/8.);
    let rim=1.-smoothstep(0.76,0.994,extent);
    let radius=length(p.xz);
    let occlusion=0.24+0.76*smoothstep(2.68,3.4,radius);
    let coarse=noise(p*vec3f(2.2,1.,1.35));
    let brush=(noise(p*vec3f(28.,3.,2.2))-0.5)*(1.-smoothstep(0.035,0.14,foot));
    let rolling=0.70+0.26*coarse+0.25*brush;
    let reflectance=0.62+1.85*a.tint.g;
    let pool=exp(-sq((p.x+3.35+0.18*p.z)/1.75)-sq((p.z-1.45)/4.1));
    let warm=exp(-max(radius-2.68,0.)*1.35)*sat(n.y+0.25);
    let blue=vec3f(0.014,0.030,0.056)*(0.22+1.2*pool);
    let bounce=blue+vec3f(0.100,0.029,0.005)*warm;
    let glancing=0.6+0.4*pow(1.-sat(dot(n,v)),3.);
    let card=min(lit,vec3f(1.5))*(0.065+0.17*pool)*glancing;
    let finish=(card+bounce)*reflectance*rolling*(0.5+0.5*vis)*occlusion;
    return mix(vec3f(0.002,0.004,0.008),finish,rim);
}

fn of_machineBounce(a:Varying,n:vec3f,v:vec3f,foot:f32,vis:f32)->vec3f {
    let p=a.p;
    let size=length(p.xz);
    let side=select(-1.,1.,p.x>0.);
    let rail=vec3f(side*3.25,clamp(p.y,0.4,6.9),-0.34)-p;
    let rim=pow(1.-sat(dot(n,v)),3.);
    let grazing=sat(dot(n,unit(rail)))*0.68+rim*0.32;
    let lamp=(0.18+grazing)/(1.+dot(rail,rail)*0.30);
    let returnLight=exp(-max(p.y-0.35,0.)*0.54)/(1.+sq(size-2.4)*0.36);
    let grainPos=select(p,vec3f(a.uv,0.),a.mat>=13u);
    let scuff=noise(grainPos*vec3f(7.,1.8,5.));
    let mill=of_line(grainPos.y+grainPos.z*0.06,0.045,0.0035,foot);
    let coat=(0.72+0.3*scuff+0.15*mill)*(0.45+0.55*vis);
    let nickel=vec3f(0.040,0.083,0.14)*lamp;
    let amber=vec3f(0.115,0.036,0.006)*returnLight*(0.38+0.62*sat(-n.y));
    return (nickel+amber+vec3f(0.002,0.004,0.008)*(0.35+rim))*coat;
}

// Evaluate at the actual wire depth for both the unobstructed ends and the
// subsurface streak on the slice. The chord determines both contact glints.
fn of_sawLight(w:vec2f,foot:f32,t:f32)->vec3f {
    let travel=smoothstep(8.77,9.16,t)*(1.-smoothstep(9.94,10.24,t));
    let gap=w.y-of_wireY(t);
    let width=max(0.007,0.70*min(foot,0.018));
    let filament=exp(-sq(gap/width))*(0.007/width);
    let chord=of_chord(t);
    let progress=smoothstep(9.17,9.92,t);
    let sweep=w.x-mix(-0.93,0.93,progress)*chord;
    let glint=exp(-sq(sweep/0.079));
    let nip=exp(-sq((abs(w.x)-chord)/0.058));
    let teeth=0.82+0.18*sin(53.*w.x-25.*t);
    let contact=of_touch(t);
    let silver=vec3f(1.4,2.15,2.95)*teeth;
    let flash=vec3f(6.0,8.4,10.5)*(glint+0.55*nip)*contact;
    let scatter=vec3f(0.065,0.16,0.30)*exp(-sq(gap/0.034))*(0.36+glint+nip)*contact;
    return ((silver+flash)*filament+scatter)*travel;
}

fn of_sawnEnd(p:vec3f,xy:vec2f,n:vec3f,v:vec3f,foot:f32,t:f32,vis:f32)->vec3f {
    let radius=length(xy);
    let ring=of_line(radius,0.020,0.0011,foot);
    let milling=(noise(vec3f(xy.x*6.,xy.y*64.,1.9))-0.5)
        *(1.-smoothstep(0.009,0.027,foot));
    let rd=reflect(-v,n);
    // A broad reflected strip and its thin edge travel over the lapped end.
    let axis=rd.x+0.42*rd.y+0.15+0.018*milling+0.003*ring;
    let softbox=exp(-sq(axis/0.095));
    let edge=exp(-sq((axis+0.058)/0.013));
    let rim=exp(-sq((radius-0.991)/max(foot,0.008)));
    let broad=vec3f(0.22,0.31,0.44)*softbox+vec3f(0.18,0.24,0.33)*edge;
    let lower=vec3f(0.15,0.047,0.009)*smoothstep(0.10,0.30,-rd.y);
    let temper=0.94+0.105*ring+0.15*milling;
    var color=(vec3f(0.025,0.041,0.066)+broad+lower)*temper*(0.72+0.28*vis);
    color+=vec3f(0.13,0.23,0.37)*rim*(0.18+softbox);
    if(t>8.77 && t<10.08) {
        let wire=p.xy-v.xy*((p.z-4.74)/max(0.25,v.z));
        let kerf=wire.y-of_wireY(t);
        color*=1.-0.32*exp(-sq((kerf+0.016)/0.012))*of_touch(t);
        color+=of_sawLight(wire,foot,t);
    }
    return color;
}

// Finite laser fan, clipped to the first actual opaque hit. No luminous cards.
fn of_laserVolume(ro:vec3f,rd:vec3f,limit:f32)->vec4f {
    let t=g.eye.w; let power=of_power(t);
    if(power<0.001) { return vec4f(0.,0.,0.,1.); }
    let waferY=1.337; let height=2.40-waferY; let scan=4.8+of_scan(t);
    let denominator=rd.z+0.65*rd.y/height;
    if(abs(denominator)<0.001) { return vec4f(0.,0.,0.,1.); }
    let travel=-(ro.z-scan+0.65*(ro.y-waferY)/height)/denominator;
    if(travel<=0. || travel>=limit) { return vec4f(0.,0.,0.,1.); }
    let point=ro+rd*travel; let heightFraction=(point.y-waferY)/height;
    if(heightFraction<0. || heightFraction>1.) { return vec4f(0.,0.,0.,1.); }
    let lineWidth=sqrt(max(0.,1.005*1.005-sq(of_scan(t))));
    let fanWidth=mix(lineWidth,0.10,heightFraction);
    let across=(point.x-8.)/max(fanWidth,0.01);
    let feather=1.-smoothstep(0.82,1.05,abs(across));
    let bundles=0.65+0.35*sq(sin(across*31.));
    let depth=power*feather*0.10/max(abs(denominator),0.24);
    let transmission=exp(-depth);
    return vec4f(vec3f(0.18,4.0,17.)*(1.-transmission)*bundles,transmission);
}
fn of_atmosphere(ro:vec3f,rd:vec3f,limit:f32)->vec4f {
    if(g.eye.w>10.9) { return of_laserVolume(ro,rd,limit); }
    let travel=min(limit,20.); let stride=travel/6.;
    var transmission=1.; var scattering=vec3f(0.);
    for(var i=0;i<6;i+=1) {
        let point=ro+rd*((f32(i)+0.5)*stride); let radial=length(point.xz);
        let inside=(1.-smoothstep(3.5,5.4,radial))*smoothstep(-0.6,0.1,point.y)
            *(1.-smoothstep(6.,8.,point.y));
        let drifting=noise(point*vec3f(1.2,0.8,1.2)+vec3f(g.eye.w*0.12,-g.eye.w*0.21,0.));
        let plume=exp(-sq((radial-1.25)/1.1))*exp(-max(point.y-0.4,0.)*0.53);
        let density=inside*(0.008+0.065*plume)*smoothstep(0.23,0.75,drifting);
        let lamp=point-vec3f(-2.8,7.2,1.2); let axis=unit(vec3f(0.3,-1.,-0.17));
        let along=dot(lamp,axis); let offAxis=length(lamp-axis*along);
        let shaft=exp(-sq(offAxis/max(0.16,0.16+along*0.08)))*step(0.,along);
        let hot=exp(-max(point.y-0.4,0.)*0.8)/(1.+sq(radial-1.4));
        let light=vec3f(1.6,0.27,0.02)*hot+vec3f(0.16,0.5,1.1)*shaft*3.;
        let absorb=exp(-density*stride);
        scattering+=transmission*(1.-absorb)*light; transmission*=absorb;
    }
    return vec4f(scattering,transmission);
}

fn shade(a:Varying,authoredNormal:vec3f,v:vec3f,vis:f32)->vec3f {
    // Derivatives are unconditional. All later material and volume branches are safe.
    let q=(a.uv-vec2f(0.5))*3.4;
    let qfoot=max(length(dpdx(q)),length(dpdy(q)));
    let worldfoot=max(length(dpdx(a.p)),length(dpdy(a.p)));
    let t=g.eye.w; let material=a.mat;
    let clean=smoothstep(10.4,11.8,t); let cooling=smoothstep(14.,359./24.,t);
    let microFade=1.-smoothstep(0.002,0.018,worldfoot);
    var n=authoredNormal;
    if(material==7u) {
        let local=of_ry(of_rx(a.p-vec3f(0.,of_top(t),0.),-of_tilt(t)),-of_spin(t));
        let stria=sin(local.y*430.+sin(local.x*15.));
        let perturb=of_rx(of_ry(vec3f(0.0015,0.006*stria,0.0015),of_spin(t)),of_tilt(t));
        n=unit(n+perturb*microFade);
    } else if(material==1u || material==3u || material==22u || material==28u) {
        n=unit(n+vec3f(0.001,0.003,0.001)*sin(a.p.y*670.+a.p.x*91.)*microFade);
    }
    let reflection=reflect(-v,n); let nv=sat(dot(n,v));
    var base=pow(max(a.tint,vec3f(0.)),vec3f(2.2));
    var metal=0.76; var rough=0.29; var emission=vec3f(0.);
    let machining=of_line(a.p.y+a.p.x*0.13,0.018,0.002,worldfoot);
    if(material==0u || material==24u || material==25u || material==27u) {
        base*=0.72+0.24*noise(a.p*8.); rough=0.42; metal=0.45;
    } else if(material==1u || material==13u || material==14u || material==21u || material==22u || material==26u || material==28u) {
        base*=0.88+0.12*machining; rough=0.25+0.10*machining;
    } else if(material==2u) {
        metal=0.03; rough=0.38; base*=0.93+0.07*noise(a.p*28.);
    } else if(material==3u) {
        metal=0.95; rough=0.25; base*=0.9+0.1*noise(a.p*14.);
    } else if(material==4u || material==5u || material==23u) {
        emission=select(vec3f(1.1,2.8,5.0),vec3f(5.5,1.6,0.3),material==5u);
        if(material==23u) { emission=vec3f(0.3,5.,22.)*(0.035+of_power(t)); }
        rough=0.14;
    } else if(material==6u) {
        let radial=length(a.p.xz);
        let flow=of_ry(vec3f(a.p.x,radial*0.3,a.p.z),t*0.16+0.2*sin(radial*2.-t));
        let turbulence=fbm(flow*2.7+vec3f(0.,t*0.15,0.));
        let calm=smoothstep(2.8,3.7,t);
        let ribbons=pow(sat(1.-abs(sin(radial*19.+turbulence*9.-t*2.))),7.);
        let crust=smoothstep(0.60,0.82,noise(flow*5.2));
        emission=mix(vec3f(0.4,0.028,0.002),vec3f(3.5,0.65,0.05),turbulence)*(1.-0.8*crust);
        emission+=vec3f(4.5,1.9,0.38)*ribbons*(1.-calm*0.8);
        emission=mix(emission,vec3f(0.20,0.045,0.009)+vec3f(0.65,0.14,0.015)*ribbons*0.25,calm);
        base=vec3f(0.25,0.17,0.11); metal=0.96; rough=mix(0.20,0.085,calm);
        let impact=exp(-sq(radial/0.22))*(1.-smoothstep(2.7,3.0,t));
        emission+=vec3f(9.,4.8,1.5)*impact*smoothstep(1.4,2.,t);
    } else if(material==7u) {
        let local=of_rx(a.p-vec3f(0.,of_top(t),0.),-of_tilt(t));
        let growth=of_line(local.y,0.028,0.002,worldfoot);
        base=vec3f(0.24,0.30,0.41)*(0.84+0.16*growth); metal=0.96; rough=0.13+0.035*growth;
        emission=vec3f(2.1,0.23,0.009)*exp(-max(a.p.y-0.37,0.)*5.)*(1.-smoothstep(7.1,7.6,t));
    } else if(material==8u) {
        let ripples=0.8+0.2*sin(atan2(a.p.z,a.p.x)*17.-t*4.);
        emission=vec3f(7.5,3.2,0.8)*ripples*smoothstep(3.8,4.1,t);
        base=vec3f(0.6,0.3,0.1); rough=0.1;
    } else if(material==9u || material==10u) {
        var center=of_dust(a.uv.x,t); var radius=0.025;
        if(material==9u) { center=of_hero(t); radius=0.13; }
        let relative=(a.p-center)/radius;
        let thickness=sqrt(max(0.,1.-dot(relative-v*dot(relative,v),relative-v*dot(relative,v))));
        let feather=noise(relative*6.+vec3f(0.3,0.7,0.4));
        let fissure=pow(sat(1.-abs(sin(relative.y*31.+relative.x*19.+feather*7.))),24.);
        base=vec3f(0.20,0.12,0.038)*(0.6+0.4*feather);
        emission=vec3f(1.8,0.52,0.07)*pow(thickness,2.2)*(0.55+0.45*feather);
        emission+=vec3f(0.3,0.19,0.06)*fissure*thickness;
        if(material==9u) { emission+=vec3f(10.,5.4,1.8)*smoothstep(1.78,2.38,t); }
        metal=0.035; rough=0.065;
    } else if(material==11u) {
        let flicker=0.6+0.4*sin(a.uv.x*723.+t*13.);
        emission=vec3f(5.,1.6,0.15)*flicker;
        if(a.uv.x>=0.7) {
            let life=of_swarfAge(a.uv.x,t);
            let energy=smoothstep(0.,0.11,life)*(1.-smoothstep(0.28,1.,life));
            emission=vec3f(2.6,4.2,6.3)*energy*(0.65+0.35*flicker);
        }
        base=vec3f(0.04); rough=0.5;
    } else if(material==12u) {
        let speed=sin(a.p.y*31.-t*29.+a.p.x*11.);
        emission=vec3f(11.,6.6,2.8)*(0.8+0.2*speed);
        base=vec3f(0.7,0.4,0.16); metal=0.9; rough=0.14;
    } else if(material>=15u && material<=19u) {
        let written=of_written(q,t);
        let phase=dot(q,vec2f(1.75,-0.9))*2.6+nv*9.5+length(q)*1.7;
        let spectrum=0.5+0.5*cos(vec3f(0.,2.0944,4.1888)+phase);
        let reveal=smoothstep(10.08,11.45,t);
        base=mix(vec3f(0.24,0.30,0.41),vec3f(0.11,0.15,0.19)+spectrum*0.32,reveal);
        base=mix(base,vec3f(0.024,0.14,0.19),cooling); metal=0.95; rough=0.11+0.06*cooling;
        let broad=0.78+0.22*sin(q.x*1.2-q.y*0.7+1.);
        emission=(vec3f(0.05,0.08,0.12)+spectrum*0.22)*broad*reveal;
        emission=mix(emission,vec3f(0.003,0.025,0.035)*broad,cooling);
        let cellID=floor((q+vec2f(0.11))/0.22); let cell=q-cellID*0.22;
        let inside=1.-smoothstep(0.093,0.099,max(abs(cell.x),abs(cell.y)));
        let frame=of_box(cell,vec2f(0.087),0.00055,qfoot);
        let core=of_box(cell,vec2f(0.026,0.034),0.00045,qfoot);
        let banks=smoothstep(0.033,0.037,abs(cell.x))*(1.-smoothstep(0.072,0.076,abs(cell.x)));
        let memory=of_line(cell.y,0.0044,0.0003,qfoot)*banks*(1.-smoothstep(0.066,0.074,abs(cell.y)));
        let routes=max(of_line(cell.x,0.0086,0.0002,qfoot)*0.8,
            of_line(cell.y,0.011,0.0002,qfoot)*0.35)*smoothstep(0.039,0.05,abs(cell.y));
        let detail=max(max(frame,core),max(memory,routes))*inside;
        let scribe=max(of_line(q.x+0.11,0.22,0.0005,qfoot),of_line(q.y+0.11,0.22,0.0005,qfoot));
        base=mix(base,base*vec3f(0.42,0.76,0.88)+vec3f(0.006,0.018,0.025),written*0.65);
        base=mix(base,mix(vec3f(0.32,0.21,0.075),vec3f(0.014,0.08,0.11),cooling),detail*written*0.65);
        emission*=1.-detail*written*0.3;
        emission+=written*(vec3f(0.07,0.25,0.35)*detail+vec3f(0.08,0.28,0.42)*scribe);
        let sweep=exp(-sq((q.y-of_scan(t))/max(0.005,qfoot)));
        let scatter=exp(-sq((q.y-of_scan(t))/0.07));
        emission+=(vec3f(1.5,9.,28.)*sweep+vec3f(0.02,0.6,2.4)*scatter)*of_power(t);
        let chosen=(1.-step(0.5,max(abs(cellID.x),abs(cellID.y))))*smoothstep(13.3,14.4,t);
        emission+=chosen*(vec3f(0.15,0.85,1.15)*detail+vec3f(1.1,3.2,4.1)*frame);
        if(material==19u) { base=vec3f(0.46,0.58,0.67); emission=vec3f(0.); rough=0.095; }
        if(material==17u) {
            base=mix(base,vec3f(0.52,0.30,0.07),written); rough=0.2;
            emission=mix(emission,vec3f(0.12,0.36,0.42)*chosen,written);
        }
        if(material==18u) {
            base=mix(base,vec3f(0.018,0.075,0.10),written); rough=0.16; metal=0.65;
            let cells=of_line(q.x,0.003,0.00012,qfoot)*of_line(q.y,0.004,0.00012,qfoot);
            emission=mix(emission,vec3f(0.025,0.09,0.13)+chosen*vec3f(0.06,0.35,0.50)*(0.18+cells),written);
        }
    } else if(material==20u) {
        base=vec3f(0.42,0.52,0.64); metal=0.92; rough=0.14;
        emission=of_sawLight(a.p.xy,worldfoot,t);
    }
    let key=mix(vec3f(1.4,2.0,3.0),vec3f(3.4,4.1,5.2),clean);
    var color=of_brdf(base,metal,rough,n,v,g.light.xyz)*key*vis;
    let f0=mix(vec3f(0.042),base,metal); let fresnel=f0+(vec3f(1.)-f0)*pow(1.-nv,5.);
    color+=of_env(reflection,t)*fresnel*(1.-rough*0.62);
    color+=base*(1.-metal)*(0.025+0.045*sat(n.y));
    let fromMelt=vec3f(a.p.x*0.7,0.36,a.p.z*0.7)-a.p;
    let furnaceFall=1./(0.5+dot(fromMelt,fromMelt)*0.6);
    color+=of_brdf(base,metal,max(rough,0.24),n,v,unit(fromMelt))
        *vec3f(2.5,0.45,0.035)*furnaceFall*(1.-clean);
    if(clean>0.) {
        color+=base*vec3f(0.10,0.15,0.22)*clean;
        let halfLine=sqrt(max(0.,1.005*1.005-sq(of_scan(t))));
        let hit=vec3f(clamp(a.p.x,8.-halfLine,8.+halfLine),1.337,4.8+of_scan(t));
        let fromLine=hit-a.p; let falloff=1./(0.25+dot(fromLine,fromLine)*2.);
        color+=of_brdf(base,metal,max(rough,0.22),n,v,unit(fromLine))
            *vec3f(0.2,5.,18.)*falloff*of_power(t);
    }
    color+=emission;
    if(material==27u && t<10.85) {
        let bed=smoothstep(1.6,2.85,t)*(1.-smoothstep(10.08,10.85,t));
        color=mix(color,of_bedLight(a,n,v,worldfoot,vis,color),bed);
    }
    if(t>2.85 && t<10.85) {
        let fill=smoothstep(2.85,3.8,t)*(1.-smoothstep(10.08,10.85,t));
        if(material<=3u || material==13u || material==14u || material==21u
            || (material>=24u && material<=26u) || material==28u) {
            color+=of_machineBounce(a,n,v,worldfoot,vis)*fill;
        }
        if(material==7u || material==15u) {
            let endNormal=select(of_rx(vec3f(0.,-1.,0.),of_tilt(t)),
                of_waferTurn(vec3f(0.,1.,0.),t),material==15u);
            let endFace=smoothstep(0.86,0.99,dot(n,endNormal));
            let polish=smoothstep(8.12,8.88,t)*(1.-smoothstep(10.08,10.54,t))*endFace;
            if(polish>0.) {
                // Lathe marks belong to the part even as the gripper tips it.
                let local=of_rx(a.p-vec3f(0.,of_top(t),0.),-of_tilt(t));
                let xy=select(local.xz,q,material==15u);
                color=mix(color,of_sawnEnd(a.p,xy,n,v,worldfoot,t,vis),polish);
            }
        }
    }
    let medium=of_atmosphere(g.eye.xyz,-v,length(g.eye.xyz-a.p));
    color=color*medium.w+medium.xyz;
    if(t>14.46) { color=of_handoff(color,a,v,worldfoot); }
    return color;
}
fn backdrop(rd:vec3f)->vec3f {
    // Luminous environment cards light the objects; the camera sees a dark stage.
    let background=vec3f(0.002,0.004,0.008)*(0.6+0.4*sat(rd.y));
    let medium=of_atmosphere(g.eye.xyz,rd,40.);
    return mix(background*medium.w+medium.xyz,of_circuitSky(rd),smoothstep(14.46,14.705,g.eye.w));
}
fn sky(ro:vec3f,rd:vec3f)->vec3f { return backdrop(rd); }
