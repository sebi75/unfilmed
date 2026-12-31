// The test section and the wing. Materials: 1 outline, 2 foil, 4 strut, 6 flow ribbons, 7 tracers,
// 8 tip bubbles, 9 vortex, 10 strut bubbles, 11 incoming water, 21 instrument.
// 80..159 belong to yacht.wgsl and 160..254 to ocean.wgsl, which are appended to this file.

fn lift(t:f32)->f32 {return 1.48*smoothstep(22.,24.35,t);}

fn flArch(u:f32)->f32 {
    return 4.*u*(1.-u)*(1.28-.56*u)*.135*1.5;
}
fn flIteration(t:f32)->f32 {
    if(t>=9.65) {return 10.;}
    return min(floor(max(t-3.,0.)*2.4),11.);
}
fn flTrial(i:f32)->f32 {
    if(i>10.5) {return -.085;}
    if(i>9.5) {return 0.;}
    return .060*sin(i*2.17+.2);
}
fn flDesign(t:f32)->f32 {
    if(t<3.) {return 0.;}
    if(t>=9.65) {return mix(-.085,0.,smoothstep(9.65,9.79,t));}
    let q=min((t-3.)*2.4,11.999);
    let i=floor(q);
    let before=select(flTrial(max(i-1.,0.)),0.,i<.5);
    return mix(before,flTrial(i),smoothstep(0.,.23,fract(q)));
}
fn flFlex(z:f32,t:f32)->f32 {
    let load=smoothstep(13.6,16.,t);
    return load*sq(z/2.5)*(.014*sin(t*8.4-z*1.4)+.008*sin(t*13.1+z*.7));
}
fn flSolid(p:vec3f,n:vec3f,mat:u32)->Pose {
    let t=g.eye.w;
    var q=p;
    var norm=n;
    if(mat==4u) {
        // The strut grows into view behind the wing during the continuous orbit.
        // At t=15 its full physical length is present, before the real hull appears.
        let reveal=smoothstep(12.8,14.95,t);
        q.y=-2.36+(p.y+2.36)*reveal;
    } else {
        let u=sat((p.x+.75)/1.5);
        let delta=flDesign(t);
        q.y+=sin(PI*u)*delta+flFlex(p.z,t);
        let dx=cos(PI*u)*PI/1.5*delta;
        let dz=(flFlex(p.z+.002,t)-flFlex(p.z-.002,t))/.004;
        norm=unit(vec3f(n.x-n.y*dx,n.y,n.z-n.y*dz));
    }
    q.y+=lift(t);
    return Pose(q,norm);
}

// Forty ordered stream tubes. Each has guaranteed clearance from the exact
// animated upper/lower skin; the fragment guard also rejects swept quad corners.
fn flFlow(x:f32,seed:f32)->vec3f {
    let t=g.eye.w;
    let lane=floor(seed*40.);
    let side=select(-1.,1.,fract(lane*.5)<.25);
    let order=floor(lane*.5)/19.;
    let offset=.047+.58*pow(order,1.12);
    let u=sat((x+.75)/1.5);
    let profile=flArch(u)+sin(PI*u)*flDesign(t);
    let thick=.13*pow(max(sin(PI*u),0.),.72);
    let shoulder=.024*exp(-sq(x/.94));
    let z=mix(2.55,-2.28+4.56*hash(vec2f(lane,17.)),smoothstep(10.6,12.5,t));
    let tail=smoothstep(.82,1.6,x)*exp(-max(x-.8,0.)*.7);
    let sway=sin(x*3.4-t*5.+lane*.43)*.008*tail;
    let y=-2.36+profile+side*(offset+shoulder)-select(thick,0.,side>0.);
    return vec3f(x,y+sway+flFlex(z,t)+lift(t),z);
}
fn flInside(p:vec3f)->bool {
    if(abs(p.x)>.765 || abs(p.z)>2.515) {return false;}
    let u=sat((p.x+.75)/1.5);
    let top=-2.36+flArch(u)+sin(PI*u)*flDesign(g.eye.w)+flFlex(p.z,g.eye.w)+lift(g.eye.w);
    let bottom=top-.13*pow(max(sin(PI*u),0.),.72);
    return p.y>bottom-.014 && p.y<top+.014;
}
fn flOverlay(uv:vec2f)->f32 {
    let title=exp(-pow(abs((uv.x-.17)/.15),4.)-pow(abs((uv.y-.105)/.08),4.));
    let graph=exp(-pow(abs((uv.x-.185)/.17),4.)-pow(abs((uv.y-.835)/.105),4.));
    let yacht=exp(-pow(abs((uv.x-.822)/.155),4.)-pow(abs((uv.y-.775)/.235),4.));
    let gate=smoothstep(2.15,2.65,g.eye.w)*(1.-smoothstep(11.05,12.05,g.eye.w));
    return 1.-gate*max(title*.94,max(graph*.84,yacht*.96));
}
fn flQuiet(p:vec3f)->f32 {
    let uv=uvOf(g.vp*vec4f(p,1.));
    return smoothstep(.135,.18,uv.y)*(1.-smoothstep(.82,.98,uv.y))
        *smoothstep(.005,.035,uv.x)*(1.-smoothstep(.965,.995,uv.x))*flOverlay(uv);
}
fn flFront(t:f32)->f32 {
    if(t<=2.2) {return mix(-1.42,1.50,smoothstep(1.7,2.2,t));}
    return 1.50+(t-2.2)*16.;
}
fn flSheetPoint(u:f32,v:f32)->vec3f {
    let t=g.eye.w;
    let y=-3.18+1.86*v;
    let curl=sin(v*13.2-t*8.)*.035+sin(v*31.+t*5.)*.009;
    return vec3f(flFront(t)-.40*(1.-u)+curl*u*u,y,
        2.64+.075*sin(u*PI)*sin(v*8.2+t*7.));
}
fn flSheet(a:Vertex)->Pose {
    if(g.eye.w<1.7 || g.eye.w>2.34) {
        return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));
    }
    let p=flSheetPoint(a.p.x,a.p.y);
    let du=flSheetPoint(a.p.x+.001,a.p.y)-flSheetPoint(a.p.x-.001,a.p.y);
    let dv=flSheetPoint(a.p.x,a.p.y+.001)-flSheetPoint(a.p.x,a.p.y-.001);
    return Pose(p,unit(cross(du,dv)));
}
// The two nearest streams on each side catch a second glint over the tip.
// Let it go as the section opens out across the span.
fn flTipAccent(p:vec3f,seed:f32)->f32 {
    if(seed>=.10) {return 0.;}
    return smoothstep(2.35,2.52,p.z)*(1.-smoothstep(.65,1.04,abs(p.x)));
}
fn flRibbon(a:Vertex)->Pose {
    let t=g.eye.w;
    if(t<1.69 || t>12.65) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    let x=-5.+10.*a.p.x;
    let p=flFlow(x,a.p.y);
    let tangent=unit(flFlow(x+.008,a.p.y)-flFlow(x-.008,a.p.y));
    let side=unit(cross(tangent,unit(g.eye.xyz-p)));
    let width=(.0012+.0005*flTipAccent(p,a.p.y))*(1.-smoothstep(10.6,12.65,t));
    return Pose(p+side*a.p.z*width,unit(g.eye.xyz-p));
}
fn flTracer(a:Vertex)->Pose {
    let t=g.eye.w;
    if(t<1.69 || t>12.75) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    let seed=a.p.x;
    let phase=fract(hash(vec2f(seed,7.13))+t*14./10.);
    let lane=(floor(hash(vec2f(seed,19.21))*40.)+.5)/40.;
    let x=-5.+phase*10.;
    var p=flFlow(x,lane);
    let tangent=unit(flFlow(x+.008,lane)-flFlow(x-.008,lane));
    let view=unit(g.eye.xyz-p);
    let side=unit(cross(tangent,view));
    let radius=.0018+.0010*hash(vec2f(seed,42.));
    let tail=.025+.040*hash(vec2f(seed,2.));
    p+=tangent*(a.uv.x*2.-1.)*tail+side*(a.uv.y*2.-1.)*radius;
    return Pose(p,view);
}

// A shared tip filament/bubble path. Coiling begins AFTER the physical trailing
// edge. Until then its centre stays outside the orange tip and above its skin.
fn flTip(s:f32,band:f32)->vec3f {
    let t=g.eye.w;
    let x=-.73+s*5.4;
    let downstream=smoothstep(.78,1.28,x);
    let radius=(.013+.092*sqrt(max(s,0.)))*downstream;
    let theta=(x-.78)*11.5-t*6.2+band*6.283185;
    let u=sat((x+.75)/1.5);
    let skin=flArch(u)+sin(PI*u)*flDesign(t);
    return vec3f(x,-2.36+skin+.055+radius*cos(theta)+lift(t)+flFlex(2.5,t),
        2.55+radius*sin(theta));
}
fn flHelix(a:Vertex)->Pose {
    let t=g.eye.w;
    if(t<11.8 || t>19.) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    let p=flTip(a.p.x,a.p.y);
    let tangent=unit(flTip(a.p.x+.001,a.p.y)-flTip(a.p.x-.001,a.p.y));
    let view=unit(g.eye.xyz-p);
    let side=unit(cross(tangent,view));
    return Pose(p+side*a.p.z*.0012,view);
}
fn flVortex(a:Vertex)->Pose {
    let t=g.eye.w;
    if(t<12.5) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    let seed=a.p.x;
    let phase=fract(hash(vec2f(seed,9.3))+t*14./5.4);
    let band=hash(vec2f(seed,27.));
    var p=flTip(phase,band);
    p.y+=phase*phase*.22;
    p.z+=(hash(vec2f(seed,41.))-.5)*.028*phase;
    let view=unit(g.eye.xyz-p);
    let right=unit(cross(vec3f(0.,1.,0.),view));
    let up=unit(cross(view,right));
    let bead=(.003+.025*pow(hash(vec2f(seed,31.)),4.))*smoothstep(12.5,14.,t);
    p+=right*(a.uv.x*2.-1.)*bead+up*(a.uv.y*2.-1.)*bead;
    return Pose(p,view);
}
fn flStrutBubble(a:Vertex)->Pose {
    let t=g.eye.w;
    if(t<15.0 || t>21.5) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    let seed=a.p.x;
    let age=fract(hash(vec2f(seed,71.))+t*.65);
    var p=vec3f(.26+age*.55,-2.13+age*2.6,
        .18+hash(vec2f(seed,42.))*.22+sin(age*18.-t*2.)*.04);
    let view=unit(g.eye.xyz-p);
    let right=unit(cross(vec3f(0.,1.,0.),view));
    let up=unit(cross(view,right));
    let size=(.0025+.009*pow(hash(vec2f(seed,14.)),3.))*smoothstep(15.,15.75,t);
    p+=right*(a.uv.x*2.-1.)*size+up*(a.uv.y*2.-1.)*size;
    return Pose(p,view);
}

fn windPose(a:Vertex)->Pose {
    let mat=u32(round(a.tint.a*255.));
    if(mat>=80u) {
        // Collapse in BOTH colour and shadow passes. No early yacht/ocean ghosts.
        if(g.eye.w<15.) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
        if(mat>=160u) {return ocPose(a);}
        return yaPose(a);
    }
    if(mat==6u) {return flRibbon(a);}
    if(mat==7u) {return flTracer(a);}
    if(mat==8u) {return flVortex(a);}
    if(mat==9u) {return flHelix(a);}
    if(mat==10u) {return flStrutBubble(a);}
    if(mat==11u) {return flSheet(a);}
    if(mat==20u || mat==21u) {return Pose(a.p,a.n.xyz);}
    if(mat==2u && g.eye.w<1.8) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    if(mat==4u && g.eye.w<12.8) {return Pose(vec3f(0.,-200.,0.),vec3f(0.,1.,0.));}
    return flSolid(a.p,a.n.xyz,mat);
}

// Analytic, footprint-filtered caustics. No derivative builtin in divergent code.
fn flCaustic(p:vec3f)->f32 {
    let t=g.eye.w;
    let uv=p.xz+g.light.xz/max(g.light.y,.2)*(-p.y);
    let drift=vec2f(t*.31,-t*.19);
    let q=uv+drift;
    let ax=sin(q.x*9.2+sin(q.y*6.1-t*.7)*1.3);
    let az=sin(q.y*11.3+sin(q.x*7.8+t*.9)*1.1);
    let network=exp(-abs(ax+az*.88)*15.);
    let focus=.4+.6*pow(.5+.5*sin(q.x*4.7-q.y*3.9+t*2.1),3.);
    let detail=exp(-abs(sin(q.x*18.3+t)+sin(q.y*15.7-t*.4))*23.);
    let pixel=length(g.eye.xyz-p)*2.*g.res.w/max(g.res.y,1.);
    return mix(network*focus+detail*.20,.11,smoothstep(.012,.045,pixel));
}
fn flWaterLight(ro:vec3f,rd:vec3f,d:f32)->vec3f {
    var shaft=0.;
    for(var i=0;i<8;i+=1) {
        let s=(f32(i)+.5)/8.;
        let p=ro+rd*min(d,16.)*s;
        let uv=p.xz+g.light.xz/max(g.light.y,.2)*(-p.y);
        let ribbon=exp(-abs(sin(uv.x*1.18+sin(uv.y*.63+g.eye.w*.24)*.7))*18.);
        let aperture=.3+.7*pow(.5+.5*cos(uv.y*1.56-g.eye.w*.28),4.);
        shaft+=ribbon*aperture*exp(min(p.y,0.)*.12);
    }
    let forward=pow(sat(dot(rd,g.light.xyz)),9.);
    return vec3f(.028,.20,.31)*(shaft*.48+forward*.62);
}

// Ocean has its own top/underside transport. Everything else goes through here.
fn under(c:vec3f,p:vec3f)->vec3f {
    let t=g.eye.w;
    let real=smoothstep(12.3,15.5,t);
    if(real<.001) {return c;}
    let distance=length(g.eye.xyz-p);
    var water=distance;
    if(g.eye.y>=0. && p.y>=0.) {water=0.;}
    else if(g.eye.y>=0.) {water=distance*sat(-p.y/max(g.eye.y-p.y,.001));}
    else if(p.y>=0.) {water=distance*sat(-g.eye.y/max(p.y-g.eye.y,.001));}
    let attenuation=exp(-vec3f(.17,.044,.024)*water);
    let deep=vec3f(.004,.047,.105);
    let ray=unit(p-g.eye.xyz);
    let depthLight=.5+.5*exp(min(p.y,0.)*.15);
    let caustic=flCaustic(p)*.65*depthLight*select(0.,1.,p.y<-.02);
    let wet=(c+vec3f(.16,.52,.65)*caustic)*attenuation
        +deep*(vec3f(1.)-attenuation)+flWaterLight(g.eye.xyz,ray,water)*(1.-exp(-water*.15));
    return mix(c,wet,real);
}

// A peeling meniscus and a few draining droplets. Optical-density modulation,
// refractive highlights and sky distortion preserve the silhouette at the breach.
// A scene shader has no resolved-colour texture: this does not sample past frames.
fn flWet(c:vec3f,rd:vec3f)->vec3f {
    let t=g.eye.w;
    let flWetAmount=smoothstep(20.28,20.58,t)*(1.-smoothstep(21.15,22.0,t));
    if(flWetAmount<.001) {return c;}
    let uv=uvOf(g.vp*vec4f(g.eye.xyz+rd*2.,1.));
    let age=max(t-20.6,0.);
    let boundary=age*1.75+.06+sin(uv.x*14.+age*7.)*.035;
    let edge=exp(-sq((uv.y-boundary)*90.));
    let film=smoothstep(boundary-.02,boundary+.02,uv.y);
    let grid=vec2f(17.,9.);
    let cell=floor((uv-vec2f(0.,age*age*.10))*grid);
    let local=fract((uv-vec2f(0.,age*age*.10))*grid)-.5;
    let bead=length(local*vec2f(1.,1.6));
    let sparse=select(0.,1.,hash(cell)> .87);
    let drop=sparse*(1.-smoothstep(.075,.12,bead));
    let rim=sparse*exp(-sq((bead-.095)*90.));
    let sparkle=pow(sat(dot(rd,g.light.xyz)),18.);
    return c*(1.-flWetAmount*(film*.09+drop*.14))
        +vec3f(.32,.55,.65)*(edge*.32+rim*.11)*flWetAmount
        +vec3f(2.2,2.5,2.7)*sparkle*edge*flWetAmount;
}

fn flPressure(p:vec3f)->vec3f {
    let u=sat((p.x+.75)/1.5);
    let surface=-2.36+flArch(u)+sin(PI*u)*flDesign(g.eye.w)+lift(g.eye.w);
    let distance=abs(p.y-surface);
    let low=vec3f(.008,.075,.24);
    let high=vec3f(.30,.13,.014);
    return mix(low,high,(1.-smoothstep(surface-.08,surface+.02,p.y))
        *exp(-distance*3.)*exp(-sq((p.x+.12)*1.6)));
}
fn flThreadColor(seed:f32,p:vec3f)->vec3f {
    let h=hash(vec2f(floor(seed*255.),19.));
    let cool=mix(vec3f(.006,.22,.85),vec3f(.008,.68,1.0),h);
    let warm=mix(vec3f(1.,.12,.003),vec3f(1.,.46,.012),pow(h,3.));
    let u=sat((p.x+.75)/1.5);
    let skin=-2.36+flArch(u)+sin(PI*u)*flDesign(g.eye.w)+flFlex(p.z,g.eye.w)+lift(g.eye.w);
    return select(warm,cool,p.y>skin);
}

fn flCarbon(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    let t=g.eye.w;
    let wet=smoothstep(13.,15.2,t);
    let pixel=length(g.eye.xyz-a.p)*2.*g.res.w/max(g.res.y,1.);
    let strut=a.mat==4u;
    let coord=select(a.p.xz,vec2f(a.p.y-lift(t),a.p.x),strut);
    // Broad structural tows survive at half resolution, with actual
    // submillimetre filaments only when their projected footprint resolves.
    let cell=coord/.009;
    let block=floor(cell);
    let local=fract(cell);
    let alternate=fract((block.x+block.y)*.5)*2.;
    let thread=select(local.x,local.y,alternate>.5);
    let crossThread=select(local.y,local.x,alternate>.5);
    let bundle=sin(thread*PI);
    let filaments=.5+.5*sin(thread*PI*18.);
    let seam=smoothstep(.025,.12,crossThread)*(1.-smoothstep(.88,.975,crossThread));
    let resolved=1.-smoothstep(.002,.009,pixel);
    let fiberResolved=1.-smoothstep(.00018,.00085,pixel);
    let weave=mix(.5,bundle*seam,resolved);
    let fiber=mix(.5,filaments,fiberResolved);
    let fiberAxis=unit(select(vec3f(1.,.03,0.),vec3f(0.,.03,1.),alternate>.5));
    let normal=unit(n+fiberAxis*cos(thread*PI)*.055*resolved);
    let carbon=vec3f(.014,.021,.029)*(.42+weave*1.3+fiber*.15);
    let orange=abs(a.p.z)>2.31 && !strut;
    var base=select(carbon,vec3f(.66,.092,.004),orange);
    let indexBand=abs(abs(a.p.z)-2.285)<.004 || abs(abs(a.p.z)-2.265)<.002;
    if(indexBand && !strut) {base=vec3f(.60,.12,.009);}
    let light=unit(g.light.xyz);
    let halfVec=unit(light+v);
    let nl=sat(dot(normal,light));
    let nv=max(sat(dot(normal,v)),.001);
    let nh=sat(dot(normal,halfVec));
    let vh=sat(dot(v,halfVec));
    let rough=select(.185,.26,orange)+resolved*(1.-weave)*.030;
    let alpha2=pow(rough,4.);
    let denominator=nh*nh*(alpha2-1.)+1.;
    let distribution=alpha2/max(PI*denominator*denominator,.000001);
    let k=sq(rough+1.)/8.;
    let masking=nv/(nv*(1.-k)+k)*nl/(nl*(1.-k)+k);
    let fresnel=.052+.948*pow(1.-vh,5.);
    let spec=distribution*masking*fresnel/max(4.*nv*max(nl,.001),.001);
    // Ocean is opaque to the shared shadow map, but physically transmits sun.
    // Keep hull contact shading while admitting directional light through water.
    let transmitted=.40+.36*smoothstep(.65,1.6,abs(a.p.z));
    let visibility=mix(vis,max(vis,transmitted),wet*select(0.,1.,a.p.y<0.));
    let reflection=reflect(-v,normal);
    let window=smoothstep(.02,.65,reflection.y);
    let rim=pow(1.-nv,4.);
    let anisotropy=pow(sat(1.-abs(dot(halfVec,fiberAxis))),55.)*nh*resolved;
    let caustic=flCaustic(a.p)*wet;
    let skyStrip=vec3f(.065,.16,.22)*(window*.58+rim*.45)*wet;
    let key=nl*visibility*(1.7+caustic*3.6);
    var color=base*(.26+key)+vec3f(.94,.98,1.)*spec*nl*visibility*3.4
        +vec3f(.28,.43,.53)*anisotropy*.4+skyStrip;
    color+=vec3f(.23,.49,.61)*caustic*(.18+.55*nl);
    let arrival=smoothstep(11.4,14.6,t);
    color=mix(flPressure(a.p)*.55+carbon*.5,color,arrival);
    // Sparse white physical section ribs first, accelerating into dense fibres.
    // Never shade the whole constant-Z end cap as a white section stripe.
    let slow=mix(3.2,11.,smoothstep(10.65,12.3,t));
    let frequency=mix(slow,155.,smoothstep(12.3,14.5,t));
    let wave=abs(sin((a.p.z+2.5)*frequency*PI));
    let line=1.-smoothstep(.045,.11,wave);
    let section=smoothstep(10.35,11.15,t)*(1.-smoothstep(13.5,14.75,t));
    let facing=1.-smoothstep(.45,.85,abs(n.z));
    if(!strut) {
        color+=vec3f(.55,.82,.94)*line*section*facing
            *(1.-smoothstep(.004,.016,pixel))*1.45;
    }
    let leading=exp(-sq((a.p.x+.738)*95.));
    color+=vec3f(.26,.50,.64)*leading*(.16+rim*.5)*wet;
    return color;
}

fn flBubble(a:Varying,v:vec3f)->vec3f {
    let q=a.uv*2.-1.;
    let r2=dot(q,q);
    if(r2>.96) {discard;}
    let root=sqrt(max(1.-r2,0.));
    let right=unit(cross(vec3f(0.,1.,0.),v));
    let up=unit(cross(v,right));
    let normal=unit(right*q.x+up*q.y+v*root);
    let reflection=reflect(-v,normal);
    let rim=pow(1.-root,2.7);
    let window=pow(sat(reflection.y),4.);
    let sun=pow(sat(dot(reflection,g.light.xyz)),110.);
    let edge=exp(-sq((sqrt(r2)-.89)*22.));
    let tip=select(vec3f(.018,.10,.14),vec3f(.30,.055,.004),a.p.z>2.35);
    let clear=vec3f(.006,.052,.10)*(1.-rim*.3);
    return clear+vec3f(.12,.42,.55)*(edge*.70+window*.45)
        +tip*rim*.6+vec3f(4.0,4.5,4.8)*sun;
}

// The boat must stay hidden before 15 s. Once present, resolve
// its radiance from the SAME pre-existing underwater environment, rather than
// switching the water ceiling and hull from absent to fully shaded in one frame.
fn flEmergence(c:vec3f,rd:vec3f)->vec3f {
    let arrival=smoothstep(15.,16.15,g.eye.w);
    if(arrival>=1.) {return c;}
    return mix(backdrop(rd),c,arrival);
}

fn shade(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    let t=g.eye.w;
    if(a.mat>=160u) {
        if(t<15.) {discard;}
        return flWet(flEmergence(ocShade(a,n,v,vis),-v),-v);
    }
    if(a.mat>=80u) {
        if(t<15.) {discard;}
        return flWet(flEmergence(under(yaShade(a,n,v,vis),a.p),-v),-v);
    }
    if(a.mat==20u) {return a.tint;}
    if(a.mat==21u) {return a.tint;}
    if(a.mat==11u) {
        if(t<1.7 || t>2.34) {discard;}
        let s=sat(1.-(flFront(t)-a.p.x)/.40);
        let front=exp(-sq((s-.91)*22.));
        let lace=pow(.5+.5*sin(a.p.y*43.+sin(a.p.y*19.-t*17.)*2.7),5.);
        let fold=pow(sat(dot(reflect(-g.light.xyz,n),v)),22.);
        let trail=smoothstep(.0,.20,s);
        let fade=smoothstep(1.7,1.75,t)*(1.-smoothstep(2.20,2.34,t));
        let fluid=vec3f(.004,.075,.21)*(.5+lace*.7)
            +vec3f(.012,.70,1.4)*front*(.6+lace*1.8)
            +vec3f(.055,.55,.8)*fold*.7;
        return fluid*trail*fade*flQuiet(a.p);
    }
    if(a.mat==1u) {
        if(t>13.) {discard;}
        return mix(vec3f(1.),vec3f(.12,.46,.67),smoothstep(2.,3.,t))
            *(1.-smoothstep(11.4,13.,t))*flOverlay(uvOf(g.vp*vec4f(a.p,1.)));
    }
    if(a.mat==6u || a.mat==7u) {
        if(t<1.7 || t>12.75 || a.p.x>flFront(t) || flInside(a.p)) {discard;}
        let quiet=flQuiet(a.p);
        let fade=smoothstep(1.7,1.94,t)*(1.-smoothstep(10.65,12.65,t))*quiet;
        if(fade<.015) {discard;}
        let hue=flThreadColor(a.tint.r,a.p);
        if(a.mat==6u) {
            let packet=fract((a.p.x-t*14.)/2.7+a.tint.r*3.7);
            let taper=smoothstep(.04,.25,packet)*(1.-smoothstep(.30,.65,packet));
            let edge=pow(max(1.-abs(a.uv.y*2.-1.),0.),.65);
            let glint=flTipAccent(a.p,a.tint.r)*exp(-sq((packet-.82)*15.));
            let light=(.18+1.72*taper+2.6*glint)*edge*fade;
            if(light<.008) {discard;}
            return hue*light;
        }
        let q=a.uv*2.-1.;
        let taper=pow(max(1.-q.x*q.x,0.),1.5)*max(1.-q.y*q.y,0.);
        if(taper<.04) {discard;}
        let sparkle=pow(max(1.-length(q-vec2f(.40,0.)),0.),9.);
        let rare=select(0.,1.,hash(vec2f(a.tint.r,28.))>.88);
        return (hue*taper*2.35+mix(hue,vec3f(.48,1.3,1.6),.35)*sparkle*rare*2.)*fade;
    }
    if(a.mat==9u) {
        if(t<11.8 || t>19. || flInside(a.p)) {discard;}
        let wave=.25+.75*pow(.5+.5*cos(a.p.x*10.-t*35.+a.tint.r*6.28),4.);
        let fade=smoothstep(11.8,12.7,t)*(1.-smoothstep(15.0,19.,t));
        let edge=pow(max(1.-abs(a.uv.y*2.-1.),0.),.7);
        return under(vec3f(.025,.40,.65)*wave*fade*edge*.75,a.p);
    }
    if(a.mat==8u || a.mat==10u) {
        if(t<12.5 || flInside(a.p)) {discard;}
        return flWet(under(flBubble(a,v)*smoothstep(12.5,14.,t),a.p),-v);
    }
    if(a.mat==2u && (t<1.82 || a.p.x>flFront(t))) {discard;}
    if(a.mat==4u && t<12.8) {discard;}
    let vignette=flOverlay(uvOf(g.vp*vec4f(a.p,1.)));
    return flWet(under(flCarbon(a,n,v,vis),a.p),-v)*vignette;
}

fn backdrop(rd:vec3f)->vec3f {
    let t=g.eye.w;
    // sRGB #03070c expressed in linear light before renderer tone mapping.
    let dark=vec3f(.000911,.002125,.003677);
    if(t<12.1) {return dark;}
    let depth=max(-g.eye.y,0.);
    let upward=pow(sat(rd.y),3.);
    let underwater=vec3f(.003,.027,.065)+vec3f(.014,.15,.25)*upward
        +flWaterLight(g.eye.xyz,rd,18.)*exp(-depth*.07);
    let real=smoothstep(12.1,15.5,t);
    if(g.eye.y<-.09) {return mix(dark,underwater,real);}
    // Continuous waterline optical crossing, not a switched background plate.
    let crossing=1.-smoothstep(.0,.20,abs(g.eye.y));
    let ripple=sin(rd.x*31.+t*13.)*sin(rd.z*21.-t*9.)*.018*crossing;
    let refracted=unit(rd+vec3f(ripple,ripple*.6,-ripple*.4));
    let daylight=ocSky(refracted);
    let waterView=mix(underwater,daylight,smoothstep(-.09,.10,g.eye.y));
    return flWet(mix(dark,waterView,real),rd);
}
fn sky(ro:vec3f,rd:vec3f)->vec3f { return backdrop(rd); }
