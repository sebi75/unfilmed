// Boat materials and motion. Materials 80..159. Positions are relative to the boat.

fn yaSat(x:f32)->f32 { return clamp(x,0.,1.); }
fn yaUnit(p:vec3f)->vec3f { return p*inverseSqrt(max(dot(p,p),0.00000001)); }
fn yaLoad(t:f32)->f32 { return smoothstep(21.05,24.35,t); }
fn yaStrain(t:f32)->f32 {
    return sin((t-21.05)*5.6)*smoothstep(21.05,21.6,t)*(1.-smoothstep(23.9,24.6,t));
}
fn yaBreath(t:f32)->f32 {
    return sin(t*2.15)*0.008*smoothstep(19.5,21.0,t);
}
fn yaHip(t:f32)->vec3f {
    let load=yaLoad(t);
    return vec3f(1.42,1.07+0.05*load,1.51+0.17*load+0.012*yaStrain(t));
}
fn yaChest(t:f32)->vec3f {
    let load=yaLoad(t);
    // Fixed torso length, substantial outward hiking, a little shoulder yield
    // as each pressure pulse reaches the rig. Both feet remain hard contacts.
    let lean=vec3f(-0.04-0.08*load,0.57-0.07*load+yaBreath(t),0.42+0.20*load+0.022*yaStrain(t));
    return yaHip(t)+yaUnit(lean)*0.655;
}
// The vest, straps and arm sockets use one shoulder frame. The sailor rotates
// toward the bow to start the pull and opens the chest as the sheet comes in.
fn yaShoulderAxis(up:vec3f,t:f32)->vec3f {
    let twist=0.40-0.14*yaLoad(t)+0.028*yaStrain(t);
    return yaUnit(cross(up,vec3f(sin(twist),0.,cos(twist))));
}
fn yaJaw(chest:vec3f,t:f32)->vec3f {
    return chest+vec3f(-0.055,0.037+0.008*yaLoad(t),-0.028+0.008*yaStrain(t));
}
fn yaHeadPart(tag:u32)->bool {
    return tag==114u || tag==115u || tag==131u || tag==133u || (tag>=137u && tag<=139u);
}
fn yaVestPart(tag:u32)->bool {
    return tag==112u || tag==129u || tag==134u || tag==135u || (tag>=140u && tag<=143u);
}
fn yaHeadFrame(t:f32)->mat3x3f {
    // Chin tucked into the collar on the haul, eyes tracking the bow on takeoff.
    let look=smoothstep(21.4,23.5,t);
    let yaw=1.38+0.17*look;
    let pitch=0.155-0.13*look+0.019*yaStrain(t);
    let back=vec3f(sin(yaw)*cos(pitch),sin(pitch),cos(yaw)*cos(pitch));
    let across=vec3f(cos(yaw),0.,-sin(yaw));
    return mat3x3f(across,cross(back,across),back);
}
fn yaGrip(t:f32,hand:f32)->vec3f {
    let pull=yaLoad(t);
    return vec3f(1.02+0.24*hand,1.28,1.57)+vec3f(0.29,0.16,0.28)*pull
        +vec3f(0.,yaBreath(t)*0.35,0.010*yaStrain(t));
}
// Analytic two-link IK: the feet and sheet are hard contact constraints.
fn yaJoint(a:vec3f,b:vec3f,upper:f32,lower:f32,bend:vec3f)->vec3f {
    let delta=b-a;
    let dist=clamp(length(delta),0.0001,upper+lower-0.0001);
    let axis=yaUnit(delta);
    let along=(upper*upper-lower*lower+dist*dist)/(2.*dist);
    let height=sqrt(max(0.,upper*upper-along*along));
    let radial=yaUnit(bend-axis*dot(bend,axis));
    return a+axis*along+radial*height;
}
fn yaBone(tag:u32,t:f32)->mat2x3f {
    let hip=yaHip(t);
    let chest=yaChest(t);
    let spine=yaUnit(chest-hip);
    let leftHip=hip+vec3f(-0.145,-0.055,0.);
    let rightHip=hip+vec3f(0.145,-0.055,0.);
    let leftAnkle=vec3f(0.83,0.73,1.10);
    let rightAnkle=vec3f(1.84,0.73,1.10);
    let leftKnee=yaJoint(leftHip,leftAnkle,0.445,0.435,vec3f(-0.15,0.7,-1.));
    let rightKnee=yaJoint(rightHip,rightAnkle,0.445,0.435,vec3f(0.15,0.7,-1.));
    let shoulders=mix(hip,chest,0.875);
    let shoulderOffset=yaShoulderAxis(spine,t)*0.186;
    let leftShoulder=shoulders-shoulderOffset;
    let rightShoulder=shoulders+shoulderOffset;
    let leftHand=yaGrip(t,0.);
    let rightHand=yaGrip(t,1.);
    let leftElbow=yaJoint(leftShoulder,leftHand,0.31,0.29,vec3f(-1.,-0.35,0.));
    let rightElbow=yaJoint(rightShoulder,rightHand,0.31,0.29,vec3f(1.,-0.35,0.));
    switch tag {
        case 96u: { return mat2x3f(vec3f(-0.16,0.84,0.84),leftHand); }
        case 102u: { return mat2x3f(leftHand,rightHand); }
        case 100u: { return mat2x3f(rightHand,rightHand+vec3f(0.16,-0.47,0.08)); }
        case 113u: { return mat2x3f(hip-vec3f(0.,0.19,0.),hip+vec3f(0.,0.10,0.)); }
        case 116u: { return mat2x3f(chest-spine*0.105,yaJaw(chest,t)+vec3f(0.029,0.108,0.)); }
        case 117u: { return mat2x3f(leftHip,leftKnee); }
        case 118u: { return mat2x3f(leftKnee,leftAnkle); }
        case 119u: { return mat2x3f(rightHip,rightKnee); }
        case 120u: { return mat2x3f(rightKnee,rightAnkle); }
        case 121u: { return mat2x3f(leftShoulder,leftElbow); }
        case 122u: { return mat2x3f(leftElbow,leftHand); }
        case 123u: { return mat2x3f(rightShoulder,rightElbow); }
        case 124u: { return mat2x3f(rightElbow,rightHand); }
        case 125u: { return mat2x3f(leftHand-vec3f(0.04,0.025,0.03),leftHand+vec3f(0.04,0.025,0.03)); }
        case 126u: { return mat2x3f(rightHand-vec3f(0.04,0.025,0.03),rightHand+vec3f(0.04,0.025,0.03)); }
        case 127u: { return mat2x3f(vec3f(0.83,0.69,1.17),vec3f(0.83,0.69,0.88)); }
        case 128u: { return mat2x3f(vec3f(1.84,0.69,1.17),vec3f(1.84,0.69,0.88)); }
        default: { return mat2x3f(hip,chest); }
    }
}

fn yaClothOffset(p:vec3f,jib:bool,t:f32)->f32 {
    var h=clamp((p.y-1.46)/10.37,0.,1.);
    var root=-1.15+0.4*(p.y-0.64)/11.36;
    if(jib) { h=clamp((p.y-0.87)/8.96,0.,1.); root=-4.45+3.60*h; }
    let chordDistance=max(0.,p.x-root);
    var chord=3.95*(1.-0.65*pow(h,1.55));
    if(jib) { chord=3.03*(1.-h)+0.018; }
    let u=clamp(chordDistance/max(chord,0.02),0.,1.);
    // Pressure moves from foot to head over the entire lift, not one short
    // flutter. The membrane bellies outward as its leech is sheeted inward.
    let captured=smoothstep(21.05+0.55*h,24.10+0.25*h,t);
    let easing=(1.-captured)*0.19;
    let camber=sin(3.14159265*u)*(-0.10+0.30*captured)*(0.35+0.65*sin(3.14159265*h));
    let loading=smoothstep(20.6,21.15,t)*(1.-smoothstep(23.9,24.65,t));
    let pressure=sin((t-21.05)*5.4-h*7.5-u*2.8)*sin(3.14159265*u)
        *(0.065+0.045*(1.-captured))*loading;
    let ripple=sin(t*8.2-h*11.+u*5.)*(0.005+0.018*(1.-captured))*u*u;
    let gust=sin(t*1.7+h*5.1)*0.007*smoothstep(23.8,25.0,t);
    return chordDistance*(easing+gust)+camber+pressure+ripple;
}
fn yaClothPose(p:vec3f,n:vec3f,jib:bool,t:f32)->Pose {
    let epsilon=0.003;
    let dx=(yaClothOffset(p+vec3f(epsilon,0.,0.),jib,t)-yaClothOffset(p-vec3f(epsilon,0.,0.),jib,t))/(2.*epsilon);
    let dy=(yaClothOffset(p+vec3f(0.,epsilon,0.),jib,t)-yaClothOffset(p-vec3f(0.,epsilon,0.),jib,t))/(2.*epsilon);
    return Pose(p+vec3f(0.,0.,yaClothOffset(p,jib,t)),yaUnit(vec3f(n.x-dx*n.z,n.y-dy*n.z,n.z)));
}

fn yaPose(a:Vertex)->Pose {
    let tag=u32(round(a.tint.a*255.));
    let t=g.eye.w;
    // Collapse to one point in both camera and shadow passes: invisible until
    // the winning design has become real. No below-water ghost silhouettes.
    if(t<15.) { return Pose(vec3f(0.,-40.,0.),vec3f(0.,1.,0.)); }
    var p=a.p;
    var n=a.n.xyz;
    if(yaHeadPart(tag)) {
        // Helmet, visor, chinstrap and skin are all authored at physical scale.
        let frame=yaHeadFrame(t);
        p=yaJaw(yaChest(t),t)+frame*p;
        n=frame*n;
    } else if((tag>=112u && tag<=143u) || tag==96u || tag==100u || tag==102u) {
        let bone=yaBone(tag,t);
        let axis=bone[1]-bone[0];
        let extent=max(length(axis),0.0001);
        let along=axis/extent;
        let reference=select(vec3f(0.,0.,1.),vec3f(0.,1.,0.),abs(along.z)>0.93);
        var across=yaUnit(cross(along,reference));
        if(yaVestPart(tag)) { across=yaShoulderAxis(along,t); }
        let depth=cross(across,along);
        if(tag==100u) { p.x+=sin(t*7.5+p.y*6.)*0.017*p.y; }
        p=bone[0]+across*p.x+axis*p.y+depth*p.z;
        n=yaUnit(across*n.x+along*n.y/extent+depth*n.z);
    } else if(tag==87u || tag==88u || (tag>=90u && tag<=93u) || tag==99u) {
        let jib=(tag==88u || tag==92u || tag==99u);
        let posed=yaClothPose(p,n,jib,t);
        p=posed.p; n=posed.n;
        if(tag==93u || tag==99u) {
            let phase=t*19.-a.uv.x*11.+a.p.y*2.;
            p.z+=sin(phase)*0.023*a.uv.x;
            p.y+=cos(phase*0.71)*0.016*a.uv.x;
        }
    } else if(tag==97u || tag==98u || tag==101u) {
        // Rope coordinates from tube() run from endpoint A (u=0) to B (u=1).
        // Vang/purchase move only at the sail end; jib sheets start on the sail.
        let fraction=select(a.uv.x,1.-a.uv.x,tag==98u);
        var end=vec3f(1.920373,1.417,0.28853);
        if(tag==98u) { end=vec3f(-1.402,1.29,0.305); }
        if(tag==101u) { end=vec3f(0.261373,1.365,0.18252); }
        p.z+=yaClothOffset(end,tag==98u,t)*fraction;
    }
    p.y+=lift(t);
    return Pose(p,yaUnit(n));
}

fn yaSegment(p:vec2f,a:vec2f,b:vec2f)->f32 {
    let ab=b-a;
    return length(p-a-ab*clamp(dot(p-a,ab)/max(dot(ab,ab),0.000001),0.,1.));
}
// Original broad, squared racing numerals. Rounded-chamfer zero, angled flag,
// underlined one. No font, decal, logo, or texture asset is involved.
fn yaNumber(p:vec2f)->f32 {
    // Equal 0.10-unit strokes, a 0.21-unit clear inter-glyph gap, aligned caps.
    let q=abs(p-vec2f(0.32,0.5))-vec2f(0.205,0.345);
    let rounded=length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.)-0.060;
    let zero=abs(rounded)-0.050;
    let upright=yaSegment(p,vec2f(1.12,0.095),vec2f(1.12,0.905))-0.050;
    let flag=yaSegment(p,vec2f(0.90,0.735),vec2f(1.12,0.905))-0.050;
    let foot=yaSegment(p,vec2f(0.91,0.095),vec2f(1.31,0.095))-0.050;
    return 1.-smoothstep(-0.005,0.005,min(min(zero,upright),min(flag,foot)));
}
fn yaFresnel(f0:vec3f,cosine:f32)->vec3f {
    let a=pow(1.-clamp(cosine,0.,1.),5.);
    return f0+(vec3f(1.)-f0)*a;
}
// Cheap analytic reflection field: blue hemisphere, broad sky cards, horizon
// and a compact solar reflection. Deliberately never calls ocean/ocSky.
fn yaEnvironment(rd:vec3f,rough:f32)->vec3f {
    let skyMix=smoothstep(-0.08,0.50,rd.y);
    var c=mix(vec3f(0.012,0.070,0.16),vec3f(0.22,0.40,0.68),skyMix);
    let horizon=exp(-abs(rd.y)*mix(34.,8.,rough));
    c+=vec3f(0.43,0.55,0.68)*horizon;
    let strip=pow(max(0.,dot(rd,yaUnit(vec3f(0.2,0.55,0.81)))),mix(60.,5.,rough));
    c+=vec3f(0.65,0.76,0.90)*strip;
    return c;
}
fn yaPbr(base:vec3f,n:vec3f,v:vec3f,vis:f32,roughness:f32,metal:f32,coat:f32)->vec3f {
    let sun=yaUnit(vec3f(-0.47,0.58,-0.68));
    let h=yaUnit(v+sun);
    let ndl=max(dot(n,sun),0.);
    let ndv=max(dot(n,v),0.001);
    let ndh=max(dot(n,h),0.);
    let vdh=max(dot(v,h),0.);
    let alpha=max(0.025,roughness*roughness);
    let aa=alpha*alpha;
    let denominator=ndh*ndh*(aa-1.)+1.;
    let distribution=aa/(3.14159265*denominator*denominator+0.000001);
    let k=(roughness+1.)*(roughness+1.)*0.125;
    let masking=ndv/(ndv*(1.-k)+k)*ndl/(ndl*(1.-k)+k);
    let f0=mix(vec3f(0.045),base,metal);
    let fresnel=yaFresnel(f0,vdh);
    let spec=distribution*masking*fresnel/max(4.*ndv*max(ndl,0.001),0.001);
    let diffuse=base*(1.-metal)*(vec3f(1.)-fresnel)/3.14159265;
    var result=(diffuse+spec)*vec3f(4.8,4.9,5.1)*ndl*vis;
    let reflected=reflect(-v,n);
    result+=yaEnvironment(reflected,roughness)*yaFresnel(f0,ndv)*(1.-roughness*0.52);
    // Broad cool sky fill keeps the camera-facing, backlit rig readable.
    result+=base*(1.-metal)*vec3f(0.30,0.34,0.41)*(0.85+0.45*max(n.y,0.));
    let skyRim=pow(1.-ndv,3.)*(0.25+0.75*smoothstep(-0.3,0.65,reflected.y));
    result+=vec3f(0.12,0.18,0.25)*skyRim*(0.35+0.65*coat);
    // Thin resin layer adds a tight highlight without lifting carbon's black.
    result+=coat*yaEnvironment(reflected,0.08)*yaFresnel(vec3f(0.035),ndv);
    result+=coat*pow(max(dot(reflected,sun),0.),680.)*vis*vec3f(5.4,5.5,5.7);
    return result;
}

fn yaShade(a:Varying,normal:vec3f,view:vec3f,vis:f32)->vec3f {
    if(g.eye.w<15.) { discard; }
    let tag=a.mat;
    let p=a.p-vec3f(0.,lift(g.eye.w),0.);
    var n=select(-normal,normal,dot(normal,view)>=0.);
    var color=a.tint;
    var rough=0.24;
    var metal=0.;
    var coat=0.7;
    var orangeMask=0.;
    var clothSheen=vec3f(0.);
    var racerLight=vec3f(0.);
    // All are linear reflectances. Carbon remains below 0.03, white under 1.
    if(tag==80u || tag==89u || tag==95u || tag==90u || tag==91u) {
        color=vec3f(0.013,0.019,0.025);
        let weaveUV=select(p.xz,p.xy,abs(n.z)>0.55)*350.;
        let weave=sin(weaveUV.x*3.14159265)*sin(weaveUV.y*3.14159265);
        // Distance attenuated analytic weave avoids shimmering at the pullout.
        let detail=1.-smoothstep(2.5,11.,length(g.eye.xyz-a.p));
        color*=1.+weave*0.20*detail;
        rough=0.17+weave*0.025*detail;
        metal=0.12;
        coat=0.95;
        n=yaUnit(n+vec3f(0.003*sin(weaveUV.y),0.002*sin(weaveUV.x),0.)*detail);
        if(tag==91u) {
            // Fine metallic reinforcement threads, not black-painted cord.
            color=vec3f(0.23,0.28,0.33); metal=0.78; rough=0.29; coat=0.22;
        }
        if(tag==80u && abs(p.z)>0.52 && p.y<0.59) {
            let stripeCenter=0.12+0.039*(p.x+3.4);
            let orangeBand=1.-smoothstep(0.063,0.073,abs(p.y-stripeCenter));
            let thinWhite=1.-smoothstep(0.006,0.011,abs(p.y-stripeCenter-0.12));
            orangeMask=orangeBand;
            color=mix(color,vec3f(1.,0.22,0.005),orangeBand);
            color=mix(color,vec3f(0.84,0.89,0.93),thinWhite);
            orangeMask*=1.-thinWhite;
            // Readable from both sides; cropped to the tall aft hull topside.
            let number=yaNumber(vec2f((p.x-1.94)/1.07,(p.y-0.13)/0.43));
            color=mix(color,vec3f(0.90,0.94,0.96),number);
            orangeMask*=1.-number;
        }
        if(tag==95u && (abs(p.z)>0.47 || p.y< -1.43 && abs(p.z)<0.04)) {
            color=vec3f(1.,0.22,0.005); metal=0.; orangeMask=1.;
        }
    } else if(tag==81u || tag==94u) {
        color=vec3f(0.023,0.029,0.034);
        rough=0.66; coat=0.05;
        let ribs=0.5+0.5*sin(p.x*180.+p.z*17.);
        color*=0.91+0.18*ribs;
        // Overhead-visible white chevrons continue the orange speed language.
        if(tag==81u && p.x< -0.9) {
            let edge=abs(abs(p.z)-(-p.x-0.8)*0.11);
            let ink=(1.-smoothstep(0.035,0.048,edge))*smoothstep(-4.4,-3.8,p.x);
            color=mix(color,vec3f(0.85,0.9,0.94),ink);
        }
        if(tag==81u) {
            // One tapered orange shoulder inlay, clear from the overhead view.
            let shoulder=1.-smoothstep(0.045,0.075,abs(abs(p.z)-(0.76+0.065*p.x)));
            let run=smoothstep(-3.3,-2.9,p.x)*(1.-smoothstep(-0.6,-0.25,p.x));
            orangeMask=shoulder*run;
            color=mix(color,vec3f(1.,0.22,0.005),orangeMask);
        }
    } else if(tag==82u || tag==93u || tag==99u) {
        color=vec3f(1.,0.22,0.005); rough=0.22; coat=0.9; orangeMask=1.;
    } else if(tag==83u) {
        color=vec3f(0.84,0.89,0.93); rough=0.23;
    } else if(tag==84u || tag==138u || tag==142u) {
        color=vec3f(0.48,0.53,0.59); rough=0.23; metal=0.92; coat=0.;
    } else if(tag==85u || tag==96u || tag==97u || tag==98u || tag==100u || tag==102u) {
        color=a.tint*0.63; rough=0.70; coat=0.;
        let braid=sin((a.uv.x*380.+a.uv.y*6.)*6.2831853);
        color*=0.87+0.13*braid;
    } else if(tag==101u) {
        color=vec3f(0.42,0.47,0.53); rough=0.22; metal=0.85; coat=0.;
    } else if(tag==86u) {
        color=vec3f(0.014,0.030,0.052); rough=0.09; metal=0.43; coat=1.;
    } else if(tag==87u || tag==88u || tag==92u) {
        var h=clamp((p.y-1.46)/10.37,0.,1.);
        var root=-1.15+0.4*(p.y-0.64)/11.36;
        var chord=3.95*(1.-0.65*pow(h,1.55));
        if(tag==88u || tag==92u) {
            h=clamp((p.y-0.87)/8.96,0.,1.);
            root=-4.45+3.60*h; chord=3.03*(1.-h)+0.018;
        }
        let u=clamp((p.x-root)/max(chord,0.02),0.,1.);
        color=vec3f(0.065,0.085,0.105);
        if(tag==88u || tag==92u) { color=vec3f(0.12,0.155,0.18); }
        let fibre=(0.5+0.5*sin(p.y*780.+p.x*130.))*(0.5+0.5*sin(p.x*600.-p.y*40.));
        let fibreFade=1.-smoothstep(3.,14.,length(g.eye.xyz-a.p));
        color*=1.+fibre*0.18*fibreFade;
        let seam=1.-smoothstep(0.007,0.013,abs(fract(h*12.)-0.5));
        color=mix(color,vec3f(0.14,0.17,0.19),seam*0.5);
        let edgeStripe=smoothstep(0.80,0.82,u)*(1.-smoothstep(0.94,0.96,u));
        let orangeHead=smoothstep(0.88,0.89,h);
        var blade=1.-smoothstep(0.021,0.027,abs(u-(0.62-0.20*h)));
        if(tag==87u) {
            // Clear field around the complete number, including its new kerning.
            let numberField=smoothstep(3.95,4.10,p.y)*(1.-smoothstep(6.86,7.02,p.y))
                *smoothstep(-0.70,-0.58,p.x)*(1.-smoothstep(1.42,1.58,p.x));
            blade*=1.-numberField;
        }
        orangeMask=max(edgeStripe,orangeHead);
        color=mix(color,vec3f(1.,0.22,0.005),orangeMask);
        color=mix(color,vec3f(0.86,0.91,0.94),blade);
        orangeMask*=1.-blade;
        if(tag==87u) {
            let number=yaNumber(vec2f((p.x+0.47)/1.26,(p.y-4.25)/2.52));
            color=mix(color,vec3f(0.93,0.96,0.98),number);
            orangeMask*=1.-number;
            // Narrow white parallelogram below the race number, no wordmark.
            let stripe=1.-smoothstep(0.035,0.050,abs(p.y-(3.72+0.16*p.x)));
            color=mix(color,vec3f(0.86,0.91,0.94),stripe*smoothstep(-0.45,-0.3,p.x));
            orangeMask*=1.-stripe*smoothstep(-0.45,-0.3,p.x);
        }
        // Reinforced radial corner patches remain visible beneath the fibres.
        let corner=max(1.-smoothstep(0.08,0.14,length(vec2f(u,h))),
            1.-smoothstep(0.08,0.14,length(vec2f(1.-u,h))));
        color*=1.-corner*0.30;
        rough=0.40; coat=0.21; metal=0.12;
        // Broad woven-fabric sheen reveals the changing belly under backlight;
        // sparse metallic tows catch light without turning the sail into chrome.
        let sun=yaUnit(vec3f(-0.47,0.58,-0.68));
        let halfLight=yaUnit(view+sun);
        let grain=yaUnit(vec3f(0.18,1.,0.)-n*dot(n,vec3f(0.18,1.,0.)));
        let fibreLobe=pow(max(0.,1.-dot(grain,halfLight)*dot(grain,halfLight)),18.);
        let grazing=pow(1.-max(dot(n,view),0.),2.5);
        clothSheen=vec3f(0.14,0.20,0.27)*(0.22+0.65*grazing)
            +vec3f(0.24,0.29,0.34)*fibreLobe*(0.18+0.32*vis);
        clothSheen*=1.-0.72*orangeMask;
    } else if(tag==114u || tag==137u) {
        // Lacquer over midnight navy. The orange panel follows the low nape
        // and sweeps up above the ear. Its pinstripe shares the curved shell.
        let sky=yaSat(0.46+0.54*n.y);
        let rd=reflect(-view,n);
        let panelLight=pow(yaSat(dot(rd,yaUnit(vec3f(-0.28,0.78,0.56)))),16.);
        color=vec3f(0.014,0.036,0.078)*(0.70+0.65*sky);
        rough=0.24; coat=0.83; metal=0.08;
        if(tag==114u) {
            let azimuth=abs(a.uv.x-0.5)*2.;
            let bandY=0.245+0.135*smoothstep(0.29,0.85,azimuth);
            let d=a.uv.y-bandY;
            let ends=smoothstep(0.245,0.27,azimuth-0.24*d)
                *(1.-smoothstep(0.90,0.93,azimuth-0.24*d));
            orangeMask=ends*(1.-smoothstep(0.074,0.088,abs(d)));
            let stripe=ends*(1.-smoothstep(0.017,0.029,abs(d+0.133)));
            color=mix(color,vec3f(1.,0.185,0.003),orangeMask);
            color=mix(color,vec3f(0.91,0.96,1.),stripe);
            // A fluorescent return confined to the band. Its brightness still
            // tracks the local curvature, even on the shaded camera side.
            orangeMask*=0.44+0.86*sky;
            racerLight+=vec3f(0.16,0.21,0.27)*stripe*(0.42+sky);
        } else {
            rough=0.35; coat=0.42;
        }
        racerLight+=vec3f(0.14,0.21,0.27)*panelLight*coat;
    } else if(tag==115u) {
        // Smoked blue shield. A moving reflected horizon distinguishes the
        // convex lens from the matte rubber gasket and the brim above it.
        let rd=reflect(-view,n);
        let glazing=smoothstep(-0.26,0.45,rd.y);
        let brow=1.-0.68*smoothstep(0.74,1.,a.uv.y);
        color=mix(vec3f(0.004,0.012,0.024),vec3f(0.025,0.105,0.145),glazing)*brow;
        rough=0.108; metal=0.54; coat=0.96;
        racerLight=vec3f(0.18,0.35,0.42)*exp(-abs(rd.y-0.08)*13.)*brow;
    } else if(tag==133u || tag==139u) {
        let sun=yaUnit(vec3f(-0.47,0.58,-0.68));
        let wrap=yaSat((dot(n,sun)+0.56)/1.56);
        color=a.tint;
        rough=0.57; coat=0.04;
        if(tag==133u) {
            let jawHeight=p.y-yaJaw(yaChest(g.eye.w),g.eye.w).y;
            let shade=1.-0.38*smoothstep(0.052,0.10,jawHeight);
            let beard=1.-smoothstep(0.020,0.070,jawHeight);
            color*=mix(vec3f(1.),vec3f(0.68,0.72,0.78),beard)*shade;
            racerLight=color*vec3f(0.31,0.21,0.15)*(0.34+0.66*wrap);
        }
    } else if(tag>=112u) {
        rough=0.76; coat=0.; color=vec3f(0.022,0.030,0.040);
        if(tag==129u) { color=vec3f(1.,0.22,0.005); rough=0.54; coat=0.10; orangeMask=0.85; }
        if(tag==135u) { color=vec3f(0.84,0.89,0.93); rough=0.38; }
        if(tag==131u || tag==134u || tag==116u || tag==127u || tag==128u || tag==140u) {
            color=vec3f(0.009,0.013,0.018);
            rough=select(0.70,0.44,tag==131u || tag==140u);
        }
        if(tag==141u || tag==143u) {
            color=a.tint; rough=0.53;
            let grazing=pow(1.-yaSat(dot(n,view)),2.8);
            racerLight=vec3f(0.054,0.081,0.10)*grazing;
        }
        let close=1.-smoothstep(2.,8.,length(g.eye.xyz-a.p));
        color*=1.+0.07*sin(a.uv.x*320.)*sin(a.uv.y*260.)*close;
        // Suit seam and kneepad, rendered in material coordinates of each limb.
        if(tag==117u || tag==119u || tag==118u || tag==120u) {
            let seam=1.-smoothstep(0.008,0.020,abs(a.uv.x-0.26));
            color=mix(color,vec3f(0.16,0.19,0.22),seam);
        }
    }
    let result=yaPbr(color,n,view,vis,rough,metal,coat);
    // Membrane transmission is restrained and directional; it is not emission.
    var transmission=vec3f(0.);
    if(tag==87u || tag==88u) {
        let sun=yaUnit(vec3f(-0.47,0.58,-0.68));
        transmission=color*pow(max(dot(-n,sun),0.),2.)*0.17;
    }
    let pigment=vec3f(1.,0.175,0.003)*orangeMask*0.36;
    return result+transmission+clothSheen+pigment+racerLight;
}
