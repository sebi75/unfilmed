// The sea. The boat is fixed and the water runs aft along +X at 14 m/s.
// 160 is one water surface shaded on both sides, 162 and 163 are spray.

fn ocHash(p:vec2f)->f32 {
    var q=fract(vec3f(p.x,p.y,p.x)*vec3f(0.1031,0.0973,0.1099));
    q+=dot(q,q.yzx+31.71);
    return fract((q.x+q.z)*q.y);
}

// Value and analytic gradient. Quintic interpolation keeps moving highlights
// continuous through cell boundaries; no repeating sine-wave wave train.
fn ocNoise(p:vec2f)->vec3f {
    let cell=floor(p); let f=fract(p);
    let w=f*f*f*(f*(f*6.-15.)+10.);
    let dw=30.*f*f*(f*(f-2.)+1.);
    let a=ocHash(cell); let b=ocHash(cell+vec2f(1.,0.));
    let c=ocHash(cell+vec2f(0.,1.)); let d=ocHash(cell+vec2f(1.));
    let crossTerm=a-b-c+d;
    return vec3f(a+(b-a)*w.x+(c-a)*w.y+crossTerm*w.x*w.y,
        dw.x*((b-a)+crossTerm*w.y),dw.y*((c-a)+crossTerm*w.x));
}

fn ocFbm(p:vec3f)->f32 {
    // Rotate each octave so lattice faces never align into cloudy cuboids.
    let turn=mat3x3f(vec3f(0.,0.8,0.6),vec3f(-0.8,0.36,-0.48),
        vec3f(-0.6,-0.48,0.64));
    let q=turn*p*2.03+vec3f(11.,31.,7.);
    let r=turn*q*2.09+vec3f(4.,19.,37.);
    return noise(p)*0.49+noise(q)*0.28+noise(r)*0.15
        +noise(turn*r*2.11+vec3f(23.,6.,14.))*0.08;
}

fn ocCurve(u:f32)->f32 {
    return 4.*u*(1.-u)*(1.28-0.56*u)*0.135;
}

// Retarded turn: newest water turns first, the distant wake follows. At local
// t=30 the ENTIRE centerline is exactly x=4..76, z=-72*ocCurve(u).
fn ocWakeCenter(x:f32,t:f32)->f32 {
    let u=clamp((x-4.)/72.,0.,1.);
    return -72.*ocCurve(u)*smoothstep(23.,27.,t-u*3.);
}

fn ocWet(t:f32)->f32 {
    return 1.-smoothstep(0.10,0.43,lift(t));
}

fn ocImpact(t:f32)->f32 {
    // Encounter rate, not a looping splash timer. Rising chop meets the immersed
    // bow; the same event drives the pressure foam and newly emitted spray.
    let now=ocWave(vec2f(-3.9,0.65),t,0.,false).x;
    let before=ocWave(vec2f(-3.9,0.65),t-0.045,0.,false).x;
    return smoothstep(0.10,1.05,(now-before)/0.045)*ocWet(t);
}

// Analytic multiscale wave field. Domain distortion and incommensurate rotated
// scales prevent ruled crests. Advection is shared by displacement and normals.
// Return height, dHeight/dX, dHeight/dZ. Footprint filters unresolved scales.
fn ocWave(p:vec2f,t:f32,foot:f32,detail:bool)->vec3f {
    let adv=p-vec2f(14.*t,0.);
    let wx=ocNoise(adv*0.041+vec2f(5.3,17.1));
    let wz=ocNoise(adv*0.047+vec2f(29.7,3.8));
    let q=adv+vec2f(wx.x-0.5,wz.x-0.5)*2.6;
    let jx=vec2f(1.+wx.y*0.1066,wz.y*0.1222);
    let jz=vec2f(wx.z*0.1066,1.+wz.z*0.1222);
    var direction=vec2f(0.936,0.352);
    var freq=0.155; var amplitude=0.30; var total=vec3f(0.);
    let count=select(4u,8u,detail);
    for(var i=0u;i<8u;i+=1u) {
        if i>=count {break;}
        let across=vec2f(-direction.y,direction.x);
        let sampleP=vec2f(dot(q,direction),dot(q,across)*0.62)*freq
            +vec2f(f32(i)*19.731,t*(0.19+f32(i)*0.031));
        let field=ocNoise(sampleP);
        let centered=field.x-0.5;
        // Sharper crests, broader troughs, with an analytic derivative.
        let h=centered+0.65*(centered*centered-0.0833);
        let slope=field.y*direction+field.z*0.62*across;
        let aa=1.-smoothstep(0.22,0.85,foot*freq);
        let grad=slope*(1.+1.3*centered)*freq;
        total+=vec3f(h,dot(grad,jx),dot(grad,jz))*amplitude*aa;
        direction=vec2f(0.601*direction.x-0.799*direction.y,
            0.799*direction.x+0.601*direction.y);
        freq*=2.13; amplitude*=0.47;
    }
    return total;
}

fn ocPressure(p:vec2f,t:f32)->f32 {
    let shoulder=exp(-sq((p.x+3.95)/0.91)-sq((abs(p.y)-0.65)/0.43));
    let trough=exp(-sq((p.x+0.3)/3.3)-sq((abs(p.y)-1.2)/0.25));
    let collar=exp(-sq((p.x-0.18)/0.34)-sq(p.y/0.27));
    let rudder=exp(-sq((p.x-4.15)/0.34)-sq(p.y/0.22));
    let aft=max(p.x-4.,0.);
    let crossWake=p.y-ocWakeCenter(p.x,t);
    let ridge=exp(-sq(crossWake/(0.65+aft*0.014)))
        *smoothstep(4.,5.2,p.x)*(1.-smoothstep(65.,77.,p.x));
    return (0.22*shoulder-0.075*trough)*ocWet(t)
        +0.11*collar+0.075*rudder+0.045*ridge;
}

fn ocSurface(p:vec2f,t:f32,foot:f32,detail:bool)->vec3f {
    var wave=ocWave(p,t,foot,detail);
    // Contact displacement matters within a few metres; wake colour can resolve
    // finer structure than the geometry. Avoid finite difference work offshore.
    if abs(p.y)<18. && p.x> -7. && p.x<79. {
        let h=ocPressure(p,t);
        wave+=vec3f(h,(ocPressure(p+vec2f(0.07,0.),t)-h)/0.07,
            (ocPressure(p+vec2f(0.,0.07),t)-h)/0.07);
    }
    return wave;
}

fn ocAir(rd:vec3f)->vec3f {
    let y=max(rd.y,0.);
    let horizon=exp(-y*10.5);
    let sun=normalize(vec3f(-0.47,0.58,-0.68));
    let toward=max(dot(rd,sun),0.);
    var color=mix(vec3f(0.012,0.092,0.37),vec3f(0.17,0.37,0.67),horizon);
    color+=vec3f(0.052,0.082,0.125)*pow(toward,14.);
    color+=vec3f(0.32,0.37,0.44)*pow(toward,240.);
    // Neutral daylight, a finite solar disc and a restrained bright aureole.
    color+=vec3f(32.,32.8,34.)*smoothstep(0.999962,0.999981,toward);
    return color;
}

fn ocCloudDensity(p:vec3f,skyView:bool)->f32 {
    var q=p-vec3f(g.eye.w*0.009,0.,g.eye.w*0.002);
    if skyView {
        // Keep the low bases and bring the tallest nearby towers down into
        // the marine haze. The sun rays sample this same compressed volume.
        let nearby=1.-smoothstep(13.,26.,length(q.xz));
        q.y+=max(q.y-0.44,0.)*(0.92+1.46*nearby);
    }
    // Sculpt the silhouette FIRST: asymmetric rising turrets, detached scraps,
    // gaps and much smaller distant groups. No long horizontal carrier ellipsoid.
    // The left group is ~4 km away; the smaller right group is twice as distant.
    var shape=1.-length((q-vec3f(-7.4,3.65,-11.8))/vec3f(1.65,1.70,1.65));
    shape=max(shape,1.-length((q-vec3f(-9.2,2.25,-13.0))/vec3f(1.85,0.95,1.50)));
    shape=max(shape,1.-length((q-vec3f(-5.8,2.55,-13.7))/vec3f(1.40,1.15,1.35)));
    shape=max(shape,1.-length((q-vec3f(-6.15,4.90,-13.35))/vec3f(1.05,1.35,1.10)));
    shape=max(shape,1.-length((q-vec3f(-8.8,4.15,-14.1))/vec3f(0.90,0.72,0.95)));
    shape=max(shape,1.-length((q-vec3f(-11.6,1.72,-16.7))/vec3f(1.20,0.55,1.10)));
    shape=max(shape,1.-length((q-vec3f(-4.1,1.52,-16.5))/vec3f(0.85,0.48,0.95)));
    shape=max(shape,1.-length((q-vec3f(8.2,2.55,-22.5))/vec3f(2.10,1.20,1.85)));
    shape=max(shape,1.-length((q-vec3f(11.1,3.45,-25.0))/vec3f(1.75,1.55,1.90)));
    shape=max(shape,1.-length((q-vec3f(6.0,1.28,-24.6))/vec3f(1.25,0.52,1.10)));
    shape=max(shape,1.-length((q-vec3f(12.7,1.65,-21.0))/vec3f(1.35,0.62,1.30)));
    shape=max(shape,1.-length((q-vec3f(-2.5,1.38,-28.0))/vec3f(1.65,0.62,1.70)));
    shape=max(shape,1.-length((q-vec3f(1.4,0.97,-25.2))/vec3f(1.45,0.37,1.30)));
    shape=max(shape,1.-length((q-vec3f(-13.1,2.6,2.0))/vec3f(1.65,1.55,2.05)));
    shape=max(shape,1.-length((q-vec3f(-14.5,4.2,4.5))/vec3f(1.35,1.10,1.55)));
    shape=max(shape,1.-length((q-vec3f(14.0,2.1,4.5))/vec3f(1.85,0.95,1.70)));
    shape=max(shape,1.-length((q-vec3f(12.5,3.5,6.7))/vec3f(1.35,1.40,1.65)));
    shape=max(shape,1.-length((q-vec3f(1.2,3.2,14.2))/vec3f(1.65,1.40,1.45)));
    shape=max(shape,1.-length((q-vec3f(4.5,2.3,15.8))/vec3f(1.80,0.85,1.60)));
    if shape< -0.65 {return 0.;}
    // Macro erosion changes the outline at metre scales, not merely its fuzz.
    let largeScale=ocFbm(q*vec3f(0.63,0.79,0.68)+vec3f(5.,21.,9.));
    let billow=ocFbm(q*vec3f(2.2,2.55,2.2)+vec3f(17.,9.,3.));
    if skyView {
        // Broad gaps through the banks, with soft, wind-thinned edges.
        let cover=ocFbm(q*vec3f(1.05,0.42,0.75)+vec3f(19.,6.,13.));
        let gaps=smoothstep(0.35,0.63,cover+0.32*(largeScale-0.5));
        let fringe=noise(q*6.3+vec3f(29.,4.,11.));
        let mass=shape+(largeScale-0.50)*1.8+(billow-0.51)*0.78
            +(fringe-0.5)*0.095-0.17;
        let baseFade=smoothstep(0.48,1.10,q.y+0.60*(largeScale-0.5));
        return smoothstep(-0.16,0.52,mass)*gaps*baseFade;
    }
    let ragged=ocFbm(q*7.7+vec3f(29.,4.,11.));
    let tendrils=noise(q*23.1+vec3f(7.,31.,14.));
    let eroded=shape+(largeScale-0.49)*1.65+(billow-0.50)*0.90
        -(1.-ragged)*0.23-(1.-tendrils)*0.055;
    let lower=smoothstep(0.48,0.86,q.y+(largeScale-0.5)*0.85);
    let clearance=smoothstep(0.0006,0.010,
        1.-dot(unit(q),normalize(vec3f(-0.47,0.58,-0.68))));
    let softness=mix(0.035,0.15,smoothstep(17.,30.,length(q)));
    return smoothstep(-softness,0.28+softness*0.35,eroded)*lower*clearance;
}

fn ocClouds(rd:vec3f,steps:u32,skyView:bool)->vec4f {
    if rd.y<=0.012 {return vec4f(0.);}
    if skyView && rd.y>0.25 {return vec4f(0.);}
    let origin=vec3f((g.eye.x-14.*(g.eye.w-20.))*0.0025,
        max(g.eye.y,0.)*0.0025,g.eye.z*0.0025);
    let start=max(2.,(0.48-origin.y)/max(rd.y,0.012));
    let end=32.;
    if start>=end {return vec4f(0.);}
    let stride=(end-start)/f32(steps);
    let sun=normalize(vec3f(-0.47,0.58,-0.68));
    var transmission=1.; var color=vec3f(0.);
    // Angularly continuous jitter breaks marching contours without frame flicker.
    let jitter=0.15+0.70*noise(rd*137.+vec3f(7.,11.,3.));
    for(var i=0u;i<64u;i+=1u) {
        if i>=steps {break;}
        let p=origin+rd*(start+(f32(i)+jitter)*stride);
        let density=ocCloudDensity(p,skyView);
        if density>0.003 {
            let shade0=ocCloudDensity(p+sun*0.18,skyView);
            let shade1=ocCloudDensity(p+sun*0.58,skyView);
            let shade2=ocCloudDensity(p+sun*1.45,skyView);
            let shade3=ocCloudDensity(p+sun*2.8,skyView);
            let opticalDepth=shade0*0.65+shade1*1.05+shade2*1.35+shade3*1.25;
            let sunlight=exp(-opticalDepth);
            let rim=pow(max(dot(rd,sun),0.),18.);
            let ambient=mix(vec3f(0.21,0.32,0.49),vec3f(0.44,0.57,0.76),
                smoothstep(0.8,5.0,p.y));
            let silver=pow(sunlight,0.55)*(1.-density)*0.38;
            let bounce=0.22*(1.-exp(-opticalDepth*0.65));
            let source=ambient+vec3f(1.85,1.91,2.02)
                *(sunlight+silver+bounce)*(0.78+rim*0.55);
            // Depth makes distant formations softer and cooler, retaining the
            // deep sapphire gaps rather than filling the entire sky with haze.
            let airDepth=1.-exp(-max(length(p-origin)-7.,0.)*0.038);
            let lighting=mix(source,ocAir(rd)*0.80+vec3f(0.10,0.13,0.17),airDepth);
            let alpha=1.-exp(-density*stride*3.6);
            color+=lighting*alpha*transmission;
            transmission*=1.-alpha;
            if transmission<0.012 {break;}
        }
    }
    let horizonFade=smoothstep(0.012,0.035,rd.y);
    let upperFade=select(1.,1.-smoothstep(0.14,0.25,rd.y),skyView);
    return vec4f(color,1.-transmission)*horizonFade*upperFade;
}

fn ocHorizonClouds(rd:vec3f)->vec4f {
    let elevation=asin(clamp(rd.y,-1.,1.));
    if elevation<0.008 || elevation>0.18 {return vec4f(0.);}
    let azimuth=atan2(rd.x,-rd.z);
    var opacity=0.; var radiance=vec3f(0.);
    // Two broken outer cloud shelves at separate angular heights/depths.
    // Noise modulates BOTH altitude and coverage, so these cannot become bands.
    for(var layer=0u;layer<2u;layer+=1u) {
        let index=f32(layer);
        let drift=(g.eye.x-14.*(g.eye.w-20.))*(0.00011+index*0.00005);
        let az=azimuth+drift;
        let broad=ocNoise(vec2f(az*5.7+index*19.,37.)).x;
        let height=0.020+index*0.047+broad*(0.020+index*0.013);
        let puff=ocFbm(vec3f(az*(23.+index*9.),elevation*110.,7.+index*17.));
        let coverage=smoothstep(0.40,0.65,broad)*smoothstep(0.43,0.65,puff);
        let spread=0.012+index*0.011;
        let alpha=exp(-sq((elevation-height)/spread))*coverage*(0.25+index*0.14);
        let light=mix(vec3f(0.31,0.44,0.62),vec3f(0.82,0.93,1.08),
            smoothstep(height-spread,height+spread,elevation));
        radiance+=light*alpha*(1.-opacity);
        opacity+=alpha*(1.-opacity);
    }
    return vec4f(radiance,opacity);
}

fn ocHeadlands(rd:vec3f,skyColor:vec3f)->vec3f {
    if rd.z>=-0.06 || rd.y>0.15 || rd.y< -0.025 {return skyColor;}
    var color=skyColor;
    // Three stationary world-space ridges at distinct distances. Moving the boat
    // -X makes the closer coastline slide aft faster than the hazy outer ridge.
    for(var layer=0u;layer<3u;layer+=1u) {
        let depth=select(select(4200.,2050.,layer==1u),910.,layer==2u);
        let distance=(-depth-g.eye.z)/rd.z;
        let hit=g.eye.xyz+rd*distance-vec3f(14.*(g.eye.w-20.),0.,0.);
        let center=select(select(600.,1120.,layer==1u),-980.,layer==2u);
        let width=select(select(3200.,1480.,layer==1u),920.,layer==2u);
        let q=(hit.x-center)/width;
        let taper=sq(max(1.-q*q,0.));
        let ridge=ocNoise(vec2f(hit.x*0.0037,f32(layer)*17.+4.)).x;
        let folds=ocNoise(vec2f(hit.x*0.0161,21.+f32(layer)*7.)).x;
        let height=(18.+65.*ridge+15.*folds)*taper;
        let edge=max(distance*0.00035,0.35);
        let alpha=(1.-smoothstep(height-edge,height+edge,hit.y))
            *smoothstep(0.,0.07,taper)*smoothstep(-0.006,0.001,rd.y);
        let haze=select(select(0.86,0.74,layer==1u),0.59,layer==2u);
        let land=mix(vec3f(0.018,0.063,0.098)*(0.85+ridge*0.3),
            vec3f(0.16,0.34,0.57),haze);
        color=mix(color,land,alpha);
    }
    return color;
}

fn ocAtmosphere(rd:vec3f,steps:u32,skyView:bool)->vec3f {
    var base=ocAir(rd);
    let clouds=ocClouds(rd,steps,skyView);
    // Angular coordinates eliminate the old horizon-clamped projected bands.
    let azimuth=atan2(rd.x,-rd.z);
    let elevation=asin(clamp(rd.y,-1.,1.));
    let curl=ocFbm(vec3f(azimuth*2.7,elevation*8.1,9.3));
    let wisps=ocFbm(vec3f(azimuth*4.4+g.eye.w*0.006,
        elevation*43.+curl*2.1,31.));
    let shreds=noise(vec3f(azimuth*31.,elevation*87.,7.));
    let veil=smoothstep(0.56,0.76,wisps)*smoothstep(0.28,0.67,shreds)
        *smoothstep(0.18,0.33,elevation)*(1.-smoothstep(0.85,1.10,elevation))*0.38;
    let distant=ocHorizonClouds(rd);
    if skyView {
        let height=max(rd.y,0.);
        let haze=exp(-height*6.4);
        base+=vec3f(0.115,0.15,0.18)*haze
            +vec3f(0.05,0.08,0.105)*(exp(-height*4.9)-exp(-height*10.5));
        let clearSky=mix(base,vec3f(0.82,0.93,1.07),veil*0.40);
        let outer=clearSky*(1.-distant.a)+distant.rgb;
        let banks=outer*(1.-clouds.a)+clouds.rgb;
        // Fade the combined premultiplied layers once. Even overlapping banks
        // retain 65% of the blue behind them. Low haze softens the headlands.
        let skyColor=mix(clearSky,banks,0.35);
        let coast=ocHeadlands(rd,skyColor);
        return mix(coast,base,0.15*haze);
    }
    let backdrop=mix(base,vec3f(0.92,1.02,1.16),veil)*(1.-distant.a)+distant.rgb;
    let color=backdrop*(1.-clouds.a)+clouds.rgb;
    return ocHeadlands(rd,color);
}

// Keep the existing reflected and refracted light on the water.
fn ocEnvironment(rd:vec3f,steps:u32)->vec3f {
    return ocAtmosphere(rd,steps,false);
}

// Above-water atmosphere only. Flight owns the underwater world and lens optics.
fn ocSky(rd:vec3f)->vec3f {
    return ocAtmosphere(rd,64u,true);
}

// Analytic reflection proxy, solely for reflected light on moving water. Actual
// boat geometry and animation belong to yacht; bounds follow the shared brief.
fn ocVessel(p:vec3f,ray:vec3f)->vec4f {
    if abs(ray.z)<0.0001 {return vec4f(0.);}
    let distance=-p.z/ray.z;
    if distance<=0. || distance>70. {return vec4f(0.);}
    let hit=p+ray*distance;
    let y=hit.y-lift(g.eye.w);
    let hull=(1.-smoothstep(4.35,4.85,abs(hit.x+0.3)))
        *smoothstep(-0.35,-0.19,y)*(1.-smoothstep(0.55,0.70,y));
    let sailY=(y-0.90)/11.1;
    let sailX=(hit.x+1.15)/(4.65*max(1.-sailY,0.015));
    let sail=smoothstep(-0.02,0.02,sailY)*(1.-smoothstep(0.97,1.,sailY))
        *smoothstep(-0.03,0.02,sailX)*(1.-smoothstep(0.94,1.,sailX));
    let accent=smoothstep(0.14,0.19,y)*(1.-smoothstep(0.27,0.32,y))*hull;
    return vec4f(mix(vec3f(0.007,0.011,0.016),vec3f(0.68,0.073,0.006),accent),
        max(hull,sail)*0.91);
}

fn ocSunSpec(n:vec3f,v:vec3f,rough:f32)->vec3f {
    let light=normalize(vec3f(-0.47,0.58,-0.68));
    let halfV=normalize(light+v);
    let nl=max(dot(n,light),0.);
    let nv=max(dot(n,v),0.003);
    let nh=max(dot(n,halfV),0.);
    let vh=max(dot(v,halfV),0.);
    let a2=rough*rough*rough*rough;
    let d=a2/(3.14159265*sq(nh*nh*(a2-1.)+1.));
    let gv=2.*nv/(nv+sqrt(a2+(1.-a2)*nv*nv));
    let gl=2.*nl/max(nl+sqrt(a2+(1.-a2)*nl*nl),0.0001);
    let geom=gv*gl;
    let fresnel=0.0204+0.9796*pow(1.-vh,5.);
    return vec3f(7.6,7.8,8.2)*d*geom*fresnel/(4.*nv+0.001);
}

fn ocCapillary(p:vec2f,t:f32,foot:f32)->vec2f {
    // Independent millimetre-scale slope distributions, resolving into fine
    // facets rather than blurring the entire surface into a broad colour map.
    let drift=p-vec2f(14.*t,0.);
    let warp=vec2f(ocNoise(drift*0.83+vec2f(5.,17.)).x,
        ocNoise(drift*0.71+vec2f(19.,3.)).x)-0.5;
    let q=drift+warp*0.26;
    let a=ocNoise(q*5.7+vec2f(0.,t*0.4));
    let b=ocNoise(vec2f(q.x*0.71-q.y*0.70,q.x*0.70+q.y*0.71)*13.3+vec2f(7.));
    let c=ocNoise(vec2f(q.x*0.31+q.y*0.95,-q.x*0.95+q.y*0.31)*29.7+vec2f(23.));
    let da=a.yz*0.105*(1.-smoothstep(0.28,1.05,foot*5.7));
    let db=vec2f(0.71*b.y+0.70*b.z,-0.70*b.y+0.71*b.z)
        *0.072*(1.-smoothstep(0.28,1.05,foot*13.3));
    let dc=vec2f(0.31*c.y-0.95*c.z,0.95*c.y+0.31*c.z)
        *0.045*(1.-smoothstep(0.28,1.05,foot*29.7));
    return da+db+dc;
}

fn ocStreaks(flow:vec2f,foot:f32)->f32 {
    let curl=ocNoise(flow*vec2f(0.34,1.3)+vec2f(11.,29.)).x-0.5;
    let stretched=ocNoise(vec2f(flow.x*0.62,flow.y*13.+curl*1.8));
    let split=ocNoise(vec2f(flow.x*2.1+19.,flow.y*27.+curl*3.7)).x;
    let resolve=1.-smoothstep(0.11,0.38,foot);
    return smoothstep(0.48,0.70,stretched.x)
        *mix(0.65,0.45+0.55*split,resolve);
}

// Wake foam is evaluated on the actual displaced surface, with one continuous
// narrow arch, a rolling lace edge, and advected bubbles rather than white paint.
fn ocFoam(p:vec2f,t:f32,foot:f32)->vec2f {
    let u=clamp((p.x-4.)/72.,0.,1.);
    let center=ocWakeCenter(p.x,t);
    let tangent=(ocWakeCenter(p.x+0.12,t)-ocWakeCenter(p.x-0.12,t))/0.24;
    let across=(p.y-center)*inverseSqrt(1.+tangent*tangent);
    let flow=vec2f((p.x-14.*t)*1.4,across*3.4);
    let rolling=ocNoise(flow*0.48+vec2f(17.,5.)).x;
    let fine=ocNoise(flow*2.1+vec2f(1.,19.)).x;
    let aa=clamp(foot,0.015,0.55);
    let width=mix(0.68,0.23,pow(u,0.75));
    let edge=abs(across)+(rolling-0.5)*width*0.75;
    let core=1.-smoothstep(width*0.20,max(width*0.85,width*0.20+aa),edge);
    let lace=1.-smoothstep(width*0.65,width*1.9+aa,edge);
    // The close shot retains 32 m of trail beyond the boat. As the camera opens
    // overhead, the outer 40 m DRAW ON instead of already being a finished icon.
    // Completion at 30.82 precedes final frame 743 (30.9583), even at shutter open.
    // ocWakeCenter, taper and the final 72 m footprint remain exactly unchanged.
    let closingReach=32.+40.*smoothstep(25.6,30.82,t);
    let reach=min(closingReach,min(72.,max(t-15.,0.)*14.));
    let tail=(1.-smoothstep(4.+reach-2.5,4.+reach+0.01,p.x));
    let range=smoothstep(3.85,4.65,p.x)*tail;
    let filaments=ocStreaks(vec2f(p.x-14.*t,across),foot);
    let originalTurbulence=mix(0.49+0.32*fine+0.19*filaments,0.78,
        smoothstep(0.12,0.6,foot));
    // Metre-scale packets survive the wide shot and shutter integration. They
    // advect continuously at 14 m/s through the curve, including after draw-on.
    let packets=ocNoise(vec2f((p.x-14.*t)*0.27,across*1.9+23.)).x;
    let closing=smoothstep(25.8,27.0,t);
    let turbulence=mix(originalTurbulence,
        0.43+0.18*fine+0.13*filaments+0.34*packets,closing);
    var foam=range*(core*turbulence+lace*smoothstep(0.46,0.72,rolling)*0.26);
    let drawingTip=exp(-sq((p.x-(4.+reach-1.2))/1.65))
        *closing*(1.-smoothstep(30.55,30.82,t));
    foam+=range*core*drawingTip*0.22;
    // Blue-white entrained air surrounds the narrow white center, never another
    // competing graphic stroke. It tapers away as the opening line becomes clear.
    var air=range*exp(-sq(across/(width*2.6)))*0.30*(1.-u*0.65);
    let bow=exp(-sq((p.x+3.7)/1.25)-sq((abs(p.y)-0.83)/0.34))*ocWet(t);
    let shoulders=exp(-sq((p.x+0.9)/2.7)-sq((abs(p.y)-1.22)/0.17))*ocWet(t);
    let strut=exp(-sq(p.y/(0.17+max(p.x,0.)*0.025)))
        *smoothstep(-0.2,0.3,p.x)*(1.-smoothstep(3.5,5.,p.x));
    let rudder=exp(-sq((p.x-4.1)/0.7)-sq(p.y/0.32));
    foam+=max(bow,shoulders)*(0.56+0.44*fine)+strut*(0.53+0.35*filaments)+rudder*0.75;
    var impact=0.;
    if p.x> -6. && p.x<11. && abs(p.y)<4. {impact=ocImpact(t);}
    let bowReach=smoothstep(-4.3,-3.6,p.x)*(1.-smoothstep(3.,10.,p.x));
    let bowCross=abs(p.y)-(0.75+max(p.x+4.,0.)*0.085);
    let bowSheet=exp(-sq(bowCross/(0.28+impact*0.20)))*bowReach*ocWet(t);
    let sideStreaks=ocStreaks(vec2f(p.x-14.*t,bowCross),foot);
    foam+=bowSheet*(0.30+0.64*sideStreaks)*(0.65+impact*0.65);
    foam+=range*lace*filaments*(1.-core)*0.24;
    air+=bowSheet*0.23;
    // Fine, short foil-tip upwash. It merges into the main wake, not a long V.
    let aft=max(p.x,0.);
    let tip=exp(-sq((abs(p.y)-2.45*exp(-aft*0.26))/0.22))
        *smoothstep(0.8,2.5,p.x)*(1.-smoothstep(5.,9.,p.x));
    air+=tip*0.11;
    return vec2f(clamp(foam,0.,0.98),clamp(air,0.,0.65));
}

fn ocFootprint(p:vec3f)->f32 {
    // Explicit geometric footprint is valid in all control flow; no dpdx/fwidth.
    let ray=unit(p-g.eye.xyz);
    return max(0.001,length(p-g.eye.xyz)*2.*g.res.w/max(g.res.y,1.))
        *inverseSqrt(max(abs(ray.y),0.08));
}

fn ocCaustic(p:vec2f,t:f32,foot:f32)->f32 {
    let drift=p-vec2f(t*14.,0.);
    let warp=vec2f(ocNoise(drift*0.54+vec2f(8.,21.)).x,
        ocNoise(drift*0.67+vec2f(31.,4.)).x);
    let q=drift*2.2+warp*1.8;
    let cell=floor(q); let uv=fract(q);
    var first=10.; var second=10.;
    for(var iz:i32=-1;iz<=1;iz+=1) {
        for(var ix:i32=-1;ix<=1;ix+=1) {
            let offset=vec2f(f32(ix),f32(iz));
            let seed=cell+offset;
            let point=offset+vec2f(ocHash(seed),ocHash(seed+vec2f(37.,91.)))-uv;
            let d=dot(point,point);
            second=min(second,max(first,d)); first=min(first,d);
        }
    }
    let gap=sqrt(second)-sqrt(first);
    let width=0.035+min(foot*2.2,0.18);
    return exp(-gap/width)*(0.035/width);
}

fn ocUnderSurface(p:vec3f,n:vec3f,v:vec3f,foam:vec2f)->vec3f {
    let cosine=clamp(dot(-n,v),0.,1.);
    let discriminant=1.-1.333*1.333*(1.-cosine*cosine);
    let transmission=smoothstep(-0.013,0.035,discriminant);
    let transmitted=refract(-v,-n,1.333);
    // At total internal reflection use a valid direction; normalize(0) is avoided.
    let direction=unit(mix(vec3f(0.,1.,0.),transmitted,step(0.0001,discriminant)));
    let window=ocEnvironment(direction,24u);
    let foot=ocFootprint(p);
    let facet=ocCapillary(p.xz,g.eye.w,foot);
    let reflection=reflect(-v,-n);
    let ripple=ocFbm(reflection*7.+vec3f(p.x*0.8-11.2*g.eye.w,p.z*0.8,19.));
    let caustic=ocCaustic(p.xz,g.eye.w,foot);
    var mirror=vec3f(0.004,0.080,0.17)*(0.65+ripple*0.95);
    mirror+=vec3f(0.025,0.23,0.31)*caustic*(0.6+length(facet)*2.);
    let vessel=ocVessel(p,reflection);
    mirror=mix(mirror,vessel.rgb*vec3f(0.4,0.8,1.),vessel.a*0.65);
    let fresnel=0.0204+0.9796*pow(1.-cosine,5.);
    var c=mix(mirror,window*(1.-fresnel)+mirror*fresnel,transmission);
    // The critical-angle edge glows from forward scattered daylight.
    c+=vec3f(0.028,0.17,0.24)*exp(-abs(discriminant)*24.);
    c=mix(c,vec3f(0.22,0.59,0.70),foam.x*0.68);
    let distance=length(p-g.eye.xyz);
    let attenuation=exp(-vec3f(0.19,0.052,0.026)*distance);
    let light=normalize(vec3f(-0.47,0.58,-0.68));
    var shafts=0.;
    for(var i=0u;i<6u;i+=1u) {
        let point=mix(g.eye.xyz,p,(f32(i)+0.5)/6.);
        let surfacePoint=point.xz-light.xz*point.y/light.y;
        let beam=ocCaustic(surfacePoint,g.eye.w,foot+abs(point.y)*0.035);
        shafts+=beam*exp(min(point.y,0.)*0.29);
    }
    let scatter=(1.-exp(-distance*0.17))*shafts/6.;
    return c*attenuation+vec3f(0.002,0.054,0.105)*(1.-attenuation)
        +vec3f(0.018,0.17,0.24)*scatter;
}

fn ocWaterShadow(p:vec3f,n:vec3f,vis:f32)->f32 {
    if abs(p.x)>26. || abs(p.z)>24. {return vis;}
    // Sun disc penumbra + refraction through moving wave facets. Ambient sky
    // illumination remains even where the sail occludes direct solar transport.
    let bend=vec3f(n.x,0.,n.z)*(0.30+0.25*lift(g.eye.w));
    let radius=0.12+0.07*lift(g.eye.w);
    let a=shadow(p+bend+vec3f(radius,0.,radius*0.43),n);
    let b=shadow(p+bend+vec3f(-radius,0.,-radius*0.43),n);
    let c=shadow(p+bend+vec3f(-radius*0.43,0.,radius),n);
    let d=shadow(p+bend+vec3f(radius*0.43,0.,-radius),n);
    return (vis*2.+a+b+c+d)/6.;
}

fn ocWater(p:vec3f,v:vec3f,vis:f32)->vec3f {
    let foot=ocFootprint(p);
    let wave=ocSurface(p.xz,g.eye.w,foot,true);
    let capillary=ocCapillary(p.xz,g.eye.w,foot);
    let normal=unit(vec3f(-wave.y-capillary.x,1.,-wave.z-capillary.y));
    let foam=ocFoam(p.xz,g.eye.w,foot);
    if dot(normal,v)<0. {return ocUnderSurface(p,normal,v,foam);}
    let reflected=reflect(-v,normal);
    var environment=ocEnvironment(reflected,20u);
    let vessel=ocVessel(p,reflected);
    environment=mix(environment,vessel.rgb,vessel.a);
    let nv=max(dot(normal,v),0.);
    let fresnel=0.0204+0.9796*pow(1.-nv,5.);
    let depthVariation=ocNoise((p.xz-vec2f(14.*g.eye.w,0.))*0.047).x;
    let smallVariation=ocNoise((p.xz-vec2f(14.*g.eye.w,0.))*vec2f(0.81,1.27)).x;
    let crest=clamp(wave.x*1.65+0.20+depthVariation*0.28+smallVariation*0.16,0.,1.);
    var body=mix(vec3f(0.0025,0.038,0.22),vec3f(0.006,0.225,0.36),crest);
    body=mix(body,vec3f(0.018,0.40,0.49),foam.y);
    // Shared shadow map gives the sail/rigging shadow; tight contact falls away
    // with hull lift so the strip of daylight reads immediately.
    let contact=exp(-sq((p.x+0.2)/3.9)-sq(p.z/1.1))*ocWet(g.eye.w)*0.30;
    let softened=ocWaterShadow(p,normal,vis);
    let visibility=mix(0.83,1.,softened)*(1.-contact);
    let rough=0.068+0.067*smoothstep(0.035,0.33,foot);
    var c=body*(1.-fresnel)*visibility+environment*fresnel;
    c+=ocSunSpec(normal,v,rough)*softened;
    let white=vec3f(0.87,1.00,1.12)*(0.82+0.18*softened);
    c=mix(c,white,foam.x);
    // Sparse breaking crests provide scale near the boat; suppress them in the
    // overhead wide so the deliberate single wake remains the dominant mark.
    let breaking=smoothstep(0.15,0.26,wave.x)
        *smoothstep(0.70,0.89,ocNoise(p.xz*2.9-vec2f(40.6*g.eye.w,0.)).x)
        *(1.-smoothstep(0.07,0.3,foot));
    c=mix(c,white,breaking*0.32);
    let distance=length(p-g.eye.xyz);
    let haze=1.-exp(-distance*0.000067);
    c=mix(c,vec3f(0.14,0.33,0.59),haze);
    // Flight's current far plane is 650 m. Resolve its grazing-angle boundary
    // into the SAME atmospheric horizon, not a hard cobalt disc against sky.
    // This does not wash out the 110 m overhead payoff or any near water.
    let horizon=smoothstep(360.,620.,distance)
        *(1.-smoothstep(0.035,0.12,abs(v.y)));
    return mix(c,ocAir(-v),horizon);
}

fn ocPose(a:Vertex)->Pose {
    let t=g.eye.w;
    let material=u32(round(a.tint.a*255.));
    if t<=15. {return Pose(vec3f(0.,-10000.,0.),vec3f(0.,1.,0.));}
    if material==160u {
        let wave=ocSurface(a.p.xz,t,0.,false);
        // Far rings no longer undersample moving displacement into zigzag bands.
        // Their pixel-shaded capillary field still resolves genuine fine glints.
        let geometricLod=1.-smoothstep(110.,330.,length(a.p.xz));
        return Pose(vec3f(a.p.x,wave.x*geometricLod,a.p.z),
            unit(vec3f(-wave.y*geometricLod,1.,-wave.z*geometricLod)));
    }
    let seed=a.p.x; let family=a.p.y; let side=a.p.z;
    let r=ocHash(vec2f(seed,12.31));
    let lifetime=select(0.62+0.54*r,1.25+0.45*r,family>2.5);
    let clock=t/lifetime+r;
    let phase=fract(clock);
    let age=phase*lifetime;
    let emission=t-age;
    let event=floor(clock);
    let r1=ocHash(vec2f(seed,event+73.));
    let r2=ocHash(vec2f(seed+111.,event+9.));
    let born=smoothstep(15.,15.5,emission);
    let alive=smoothstep(0.,0.05,phase)*(1.-smoothstep(0.72,1.,phase))*born;
    var source=vec3f(-3.9,0.04,side*(0.58+0.15*r1));
    var velocity=vec3f(8.+r1*7.,1.2+r2*2.4,side*(1.5+r1*1.6));
    var enabled=ocWet(emission);
    var impact=0.;
    if family<0.5 {
        impact=ocImpact(emission);
        velocity=vec3f(10.+r1*7.,1.6+r2*2.0+impact*3.4,
            side*(1.6+r1*1.9+impact*1.4));
    }
    if family>0.5 && family<1.5 {
        source=vec3f(0.1,0.05,side*0.11);
        velocity=vec3f(11.+r1*5.,0.65+r2*1.6,side*(0.4+r1*0.9));
        enabled=1.;
    } else if family>=1.5 && family<2.5 {
        source=vec3f(4.12,0.03,side*0.09);
        velocity=vec3f(12.+r1*4.,0.5+r2*1.1,side*(0.2+r1*0.65));
        enabled=1.;
    } else if family>=2.5 {
        source=vec3f(0.6,-2.32+lift(emission),side*2.43);
        velocity=vec3f(13.+r1*2.,0.38+r2*0.51,side*(r1-0.5)*0.25);
        enabled=1.;
    }
    if family<2.5 {
        source.y=ocSurface(source.xz,emission,0.,false).x+0.035;
    }
    var center=source+velocity*age;
    if family<2.5 {
        center.y-=4.905*age*age;
        // A droplet dies on re-entry, rather than flying through the sea floor.
        enabled*=smoothstep(-0.045,0.025,center.y-ocSurface(center.xz,t,0.,false).x);
    } else {
        center.y+=0.18*age*age;
    }
    let gaze=unit(g.eye.xyz-center);
    let right=unit(vec3f(gaze.z,0.,-gaze.x)+vec3f(0.00001,0.,0.));
    let up=unit(cross(gaze,right));
    let sheet=material==163u;
    let radius=select(0.009+0.040*r2*r2,0.038+0.16*r2*r2,sheet)
        *alive*enabled*(0.86+impact*0.84);
    let stretch=select(1.9,4.1,sheet);
    let uv=a.uv*2.-1.;
    // Short velocity-aligned streaks, capped physically so shutter sampling owns
    // the motion blur. The particle is NOT enlarged to a screen-size sprite.
    let axis=unit(velocity+vec3f(0.,-9.81*age,0.));
    let p=center+right*uv.x*radius+up*uv.y*radius
        +axis*uv.y*radius*stretch;
    return Pose(p,gaze);
}

fn ocShade(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    if g.eye.w<=15. {discard;}
    if a.mat==160u {
        // Just the physical lens neighbourhood clears during the crossing; no
        // frame-wide hole, hard waterline overlay, or opaque curtain on the foil.
        let crossing=smoothstep(20.18,20.48,g.eye.w)
            *(1.-smoothstep(20.86,21.12,g.eye.w));
        if length(a.p-g.eye.xyz)<0.30*crossing {discard;}
        return ocWater(a.p,v,vis);
    }
    let uv=a.uv*2.-1.;
    let disk=dot(uv,uv);
    if disk>0.92 {discard;}
    if a.mat==163u {
        let holes=ocNoise(a.uv*9.+a.p.xz*2.7-vec2f(14.*g.eye.w,0.)).x;
        if holes<0.37+disk*0.22 {discard;}
    }
    // Do not obscure the lens/foil with nearby sprites on the way up.
    if length(a.p-g.eye.xyz)<0.34 {discard;}
    let rim=sqrt(max(1.-disk,0.));
    let light=normalize(vec3f(-0.47,0.58,-0.68));
    let right=unit(cross(vec3f(0.,1.,0.),n)+vec3f(0.00001,0.,0.));
    let up=unit(cross(n,right));
    let dropletNormal=unit(n*rim+right*uv.x+up*uv.y);
    let sparkle=pow(max(dot(reflect(-light,dropletNormal),v),0.),96.);
    var c=vec3f(0.78,0.91,1.05)*(0.78+0.22*vis)*(0.48+rim*0.52)
        +vec3f(5.4,5.7,6.2)*sparkle;
    if a.p.y<0. {
        c=mix(vec3f(0.016,0.10,0.16),c,smoothstep(0.12,0.85,disk));
        let distance=length(a.p-g.eye.xyz);
        let attenuation=exp(-vec3f(0.20,0.055,0.028)*distance);
        c=c*attenuation+vec3f(0.002,0.048,0.10)*(1.-attenuation);
    }
    return c;
}
