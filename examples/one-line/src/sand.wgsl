// Sand. Metres, local seconds. Fine detail fades by its size in pixels, so it never shimmers.

fn sandEase(lo:f32,hi:f32,t:f32)->f32 {
    let u=clamp((t-lo)/(hi-lo),0.,1.); return u*u*(3.-2.*u);
}
fn sandProgress(t:f32)->f32 { return sandEase(0.18,3.58,t); }
fn sandCurve(u:f32)->vec3f {
    return vec3f((u-0.5)*0.15,0.,-4.*u*(1.-u)*(1.28-0.56*u)*0.135*0.15);
}
fn sandSide(u:f32)->vec3f {
    return unit(vec3f(0.135*(5.12-14.72*u+6.72*u*u),0.,1.));
}
fn sandBase(p:vec3f)->f32 {
    return 0.00015*sin(p.x*89.+p.z*33.)
        +0.00009*sin(p.z*167.-p.x*21.)
        +0.000035*sin(p.x*713.+p.z*529.)
        +0.000017*cos(p.x*1731.-p.z*1217.);
}
fn sandClosest(p:vec3f,front:f32)->f32 {
    var u=clamp(p.x/0.15+0.5,0.,front);
    for(var j=0;j<3;j+=1) {
        let q=sandCurve(u)-vec3f(p.x,0.,p.z);
        let tangent=vec3f(0.15,0.,-0.15*0.135*(5.12-14.72*u+6.72*u*u));
        let bend=vec3f(0.,0.,-0.15*0.135*(-14.72+13.44*u));
        u=clamp(u-dot(q,tangent)/max(dot(tangent,tangent)+dot(q,bend),0.008),0.,front);
    }
    return u;
}
fn sandRelief(p:vec3f,t:f32)->f32 {
    let u=sandClosest(p,sandProgress(t));
    let d=length(vec3f(p.x,0.,p.z)-sandCurve(u));
    let broken=0.55*sin(u*217.+p.z*613.)+0.30*sin(u*593.-p.z*431.);
    let width=0.00265*(1.+0.105*broken);
    let hollow=-0.00086*exp(-sq(d/width));
    let shoulder=0.00069*exp(-sq((d-width-0.00105-0.00022*broken)/0.00112))
        *(0.82+0.18*sin(u*367.+p.z*811.));
    let torn=0.000075*sin(u*881.+p.z*1800.)*cos(u*337.-p.z*970.)
        *exp(-sq((d-width-0.0008)/0.0018));
    return sandBase(p)+(hollow+shoulder+torn)*sandEase(0.08,0.28,t);
}
fn sandTurn(p:vec3f,axis:vec3f,angle:f32)->vec3f {
    return p*cos(angle)+cross(axis,p)*sin(angle)+axis*dot(axis,p)*(1.-cos(angle));
}

fn windPose(a:Vertex)->Pose {
    let material=u32(round(a.tint.a*255.));
    let t=g.eye.w;
    if(material==1u) {
        let p=vec3f(a.p.x,sandRelief(a.p,t),a.p.z);
        let stepSize=0.00006;
        let slopeX=(sandRelief(a.p+vec3f(stepSize,0.,0.),t)
            -sandRelief(a.p-vec3f(stepSize,0.,0.),t))/(2.*stepSize);
        let slopeZ=(sandRelief(a.p+vec3f(0.,0.,stepSize),t)
            -sandRelief(a.p-vec3f(0.,0.,stepSize),t))/(2.*stepSize);
        return Pose(p,unit(vec3f(-slopeX,1.,-slopeZ)));
    }
    if(material==2u || material==3u || material==8u) {
        let pivot=vec3f((a.uv.x-0.5)*0.4,0.,(a.uv.y-0.5)*0.4);
        let u=sandClosest(pivot,1.);
        let delta=pivot-sandCurve(u);
        let distance=length(delta);
        let seed=hash(a.uv*16483.);
        var direction=sandSide(u)*select(-1.,1.,seed>0.5);
        if(distance>0.00002) { direction=delta/distance; }
        // Exact inverse of cubic smoothstep gives each grain its own arrival
        // time; nothing moves until the physical pad reaches this station.
        let arrival=0.18+3.4*(0.5-sin(asin(clamp(1.-2.*u,-1.,1.))/3.));
        let contactWeight=1.-sandEase(0.0038,0.0065,distance);
        let retention=select(1.,0.16,material==8u);
        let shove=sandEase(arrival-0.035,arrival+0.13,t)*contactWeight*retention;
        let destination=0.0031+seed*0.0029+0.00024*sin(u*217.);
        let along=unit(cross(direction,vec3f(0.,1.,0.)));
        let displacement=(direction*max(destination-distance,0.)
            +along*((hash(a.uv*7117.)-0.5)*0.0015))*shove;
        let age=max(t-arrival,0.);
        let speed=0.08+0.07*seed;
        let hop=max(0.,speed*age-4.905*age*age)*contactWeight*retention;
        let axis=unit(cross(vec3f(0.,1.,0.),direction));
        let angle=shove*(0.35+seed*1.7);
        var local=sandTurn(a.p-pivot,axis,angle);
        if(material==8u) { local.y*=1.-0.55*sandEase(arrival,arrival+0.12,t); }
        let center=pivot+displacement;
        let p=center+local+vec3f(0.,sandRelief(center,t)+hop,0.);
        return Pose(p,sandTurn(a.n.xyz,axis,angle));
    }
    // CPU-authored organic compression and crystal rotation already use the
    // same exact subframe time as the light and main render passes.
    return Pose(a.p,a.n.xyz);
}

fn sandFresnel(cosine:f32,f0:vec3f)->vec3f {
    return f0+(vec3f(1.)-f0)*pow(1.-clamp(cosine,0.,1.),5.);
}
fn sandSpec(n:vec3f,v:vec3f,l:vec3f,rough:f32,f0:vec3f)->vec3f {
    let halfVector=unit(v+l);
    let nv=max(dot(n,v),0.0005);
    let nl=max(dot(n,l),0.0005);
    let nh=max(dot(n,halfVector),0.);
    let vh=max(dot(v,halfVector),0.);
    let alpha=rough*rough;
    let alpha2=alpha*alpha;
    let distribution=alpha2/(PI*sq(nh*nh*(alpha2-1.)+1.));
    let k=alpha*0.5;
    let geometry=(nv/(nv*(1.-k)+k))*(nl/(nl*(1.-k)+k));
    return sandFresnel(vh,f0)*(distribution*geometry/(4.*nv*nl))*max(dot(n,l),0.);
}
fn sandEnvironment(rd:vec3f)->vec3f {
    let up=sat(rd.y*0.5+0.5);
    let dome=mix(vec3f(0.48,0.39,0.26),vec3f(0.34,0.46,0.60),up);
    let horizon=exp(-sq(rd.y/0.23));
    let source=pow(sat(dot(rd,g.light.xyz)),1600.);
    let aureole=pow(sat(dot(rd,g.light.xyz)),7.);
    return dome+vec3f(0.74,0.45,0.18)*horizon
        +vec3f(38.,30.,18.)*source+vec3f(1.15,0.78,0.36)*aureole;
}
fn sandSurroundings(t:f32)->f32 { return mix(1.,0.08,sandEase(5.6,6.,t)); }
fn backdrop(rd:vec3f)->vec3f { return sandEnvironment(rd)*sandSurroundings(g.eye.w); }

fn sandMineralCoordinates(p:vec2f,angle:f32,stretch:f32)->vec2f {
    // Area-preserving scale/rotation, plus a small stationary warp: retain
    // grain density while breaking the shared lattice of the two layers.
    let q=vec2f(p.x*cos(angle)-p.y*sin(angle),p.x*sin(angle)+p.y*cos(angle))
        *vec2f(stretch,1./stretch);
    let warp=vec2f(noise(vec3f(q*0.19,1.7)),noise(vec3f(q*0.19+vec2f(31.,17.),8.3)));
    return q+(warp-vec2f(0.5))*0.65;
}

// A continuous bed of individual mineral cells, including the exposed groove.
// Nearest-feature offsets supply analytic grain normals; all fine detail fades
// by projected footprint, without derivatives or view-dependent random seeds.
fn sandMineral(p:vec2f)->vec4f {
    let cell=floor(p);
    let within=fract(p);
    var best=10.; var chosen=vec2f(0.); var mineral=0.;
    for(var j:i32=-1;j<=1;j+=1) { for(var i:i32=-1;i<=1;i+=1) {
        let corner=vec2f(f32(i),f32(j));
        let key=cell+corner;
        let center=vec2f(hash(key+vec2f(7.,19.)),hash(key+vec2f(43.,5.)));
        let delta=within-corner-(0.13+center*0.74);
        let distance=dot(delta,delta);
        if(distance<best) {best=distance;chosen=delta;mineral=hash(key+vec2f(83.,13.));}
    }}
    return vec4f(chosen,mineral,sqrt(best));
}

fn sandSurface(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    let l=g.light.xyz;
    let sunlight=vec3f(5.9,5.25,4.25);
    let nl=max(dot(n,l),0.);
    let nv=max(dot(n,v),0.);
    let footprint=length(g.eye.xyz-a.p)*2.*g.res.w/max(g.res.y,1.);
    let micro=1.-sandEase(0.000040,0.00024,footprint);
    let fine=1.-sandEase(0.000008,0.000055,footprint);
    let coolFill=vec3f(0.37,0.43,0.51)*(0.72+0.28*max(n.y,0.));
    if(a.mat==1u || a.mat==2u || a.mat==3u || a.mat==8u) {
        let u=sandClosest(a.p,sandProgress(g.eye.w));
        let d=length(vec3f(a.p.x,0.,a.p.z)-sandCurve(u));
        let trench=(1.-sandEase(0.002,0.005,d))*sandEase(0.08,0.28,g.eye.w);
        let mineral=sandMineral(sandMineralCoordinates(a.p.xz*4600.,0.43,1.03));
        let aggregate=sandMineral(sandMineralCoordinates(a.p.xz*1550.,-0.68,0.96));
        let aggregateFade=1.-sandEase(0.00020,0.00075,footprint);
        let coarse=noise(a.p*1750.);
        var palette=vec3f(0.68,0.56,0.38);
        if(mineral.z<0.28) {palette=vec3f(0.80,0.76,0.65);}
        else if(mineral.z<0.45) {palette=vec3f(0.64,0.46,0.38);}
        else if(mineral.z<0.50) {palette=vec3f(0.28,0.27,0.24);}
        var albedo=a.tint*(0.86+0.24*coarse);
        var grainNormal=n;
        if(a.mat==1u) {
            let coverage=0.85*micro;
            albedo=mix(albedo,palette,coverage);
            albedo*=1.+(aggregate.z-0.5)*0.26*aggregateFade;
            let tangentX=unit(vec3f(1.,0.,0.)-n*n.x);
            let tangentZ=unit(cross(tangentX,n));
            grainNormal=unit(n+(tangentX*mineral.x+tangentZ*mineral.y)*micro*1.65
                +(tangentX*aggregate.x+tangentZ*aggregate.y)*aggregateFade*0.24);
            // Fine interstices stay lit by the beach/sky bounce. Never black.
            albedo*=1.-0.19*sandEase(0.29,0.53,mineral.w)*micro;
        }
        albedo*=1.-0.07*trench;
        var rough=0.43-0.08*trench;
        if(a.mat==2u || a.mat==8u) {rough=0.19+0.18*hash(a.uv*17119.);}
        if(a.mat==3u) {rough=0.105;albedo=vec3f(0.67,0.57,0.38);}
        let lambert=max(dot(grainNormal,l),0.);
        let fill=albedo*(coolFill+vec3f(0.20,0.145,0.080))*0.58;
        let diffuse=albedo*sunlight*(lambert/PI)*vis;
        let f0=select(vec3f(0.040),vec3f(0.12,0.10,0.065),a.mat==3u);
        let specular=sandSpec(grainNormal,v,l,rough,f0)*sunlight*vis;
        let wet=sandFresnel(max(dot(grainNormal,v),0.),vec3f(0.025))
            *sandEnvironment(reflect(-v,grainNormal))*0.045;
        let clearQuartz=sandEase(0.82,0.97,mineral.z)*micro;
        let glint=sandSpec(grainNormal,v,l,0.115,vec3f(0.046))*sunlight
            *clearQuartz*vis*select(0.32,0.07,a.mat!=1u);
        return fill+diffuse+specular+wet+glint;
    }
    if(a.mat==4u || a.mat==9u) {
        var local=vec2f((a.uv.x-0.5)*0.022,a.uv.y*0.25-0.009);
        if(a.mat==9u) {local=vec2f(a.uv.x*0.038,a.uv.y*0.050);}
        let whorl=vec2f(local.x*1.10,(local.y+0.003)*0.82);
        let radius=sqrt(dot(whorl,whorl)+0.00000003);
        let phase=radius*19000.+0.45*sin(atan2(whorl.y,whorl.x)*2.);
        let pad=(1.-sandEase(0.004,0.019,local.y))*select(1.,0.,a.mat==9u);
        let ridges=cos(phase)*micro*pad;
        let poreCoord=vec3f(local*16500.,3.7);
        let pores=noise(poreCoord);
        let mottling=noise(vec3f(local*850.,1.3));
        let tangentX=unit(vec3f(0.991,0.,-0.132)-n*dot(n,vec3f(0.991,0.,-0.132)));
        let tangentS=unit(cross(n,tangentX));
        let poreSlope=vec2f(noise(poreCoord+vec3f(0.45,0.,0.))-noise(poreCoord-vec3f(0.45,0.,0.)),
            noise(poreCoord+vec3f(0.,0.45,0.))-noise(poreCoord-vec3f(0.,0.45,0.)))*fine*0.24;
        let printSlope=whorl/radius*sin(phase)*pad*micro*0.11;
        let wrinkle=sin(local.y*8700.+sin(local.x*900.)*1.6)
            *exp(-sq((local.y-0.040)/0.004))*micro*0.09;
        let skinNormal=unit(n-tangentX*(poreSlope.x+printSlope.x)
            -tangentS*(poreSlope.y+printSlope.y+wrinkle));
        let albedo=a.tint*(0.94+0.10*mottling+0.020*ridges-0.035*pores*fine);
        let wrapped=sat((dot(skinNormal,l)+0.36)/1.36);
        let diffuse=albedo*sunlight*wrapped/PI*(0.16+0.84*vis);
        let fill=albedo*(vec3f(0.46,0.43,0.415)+coolFill*0.32)*0.64;
        let specular=sandSpec(skinNormal,v,l,0.52+pores*0.06,vec3f(0.022))*sunlight*vis;
        let thinRim=pow(1.-max(dot(skinNormal,v),0.),2.6)
            *pow(sat(dot(-l,v)*0.7+0.3),1.5);
        let transmission=vec3f(1.65,0.28,0.085)*thinRim*(0.7+0.3*vis);
        return diffuse+fill+specular+transmission;
    }
    if(a.mat==5u) {
        let u=a.uv.x; let longitudinal=a.uv.y;
        let whiteEdge=1.-sandEase(0.055,0.11+0.03*(1.-sq(u*2.-1.)),longitudinal);
        let moon=(1.-sandEase(0.70,1.,length(vec2f((u-0.5)*2.9,(longitudinal-0.96)*7.))))*0.35;
        let stria=(0.5+0.5*sin(u*410.+sin(longitudinal*17.)))*fine;
        let bed=vec3f(0.66,0.42,0.39)*(0.97+0.03*stria);
        let albedo=mix(bed,vec3f(0.86,0.81,0.70),max(whiteEdge,moon));
        return albedo*(coolFill+vec3f(0.15,0.115,0.10)+sunlight*nl*vis/PI)
            +sandSpec(n,v,l,0.32,vec3f(0.035))*sunlight*vis;
    }
    // Amber quartz: dielectric facets, directional light passing through the
    // body, Beer absorption and minute internal fractures. Environment-only
    // transmission is a procedural approximation, not scene-depth refraction.
    let relative=(a.tint-vec3f(0.5))*vec3f(0.0032,0.0036,0.0032)/0.0013;
    let feather=noise(relative*6.+vec3f(0.3,0.7,0.4));
    let thickness=sqrt(max(0.03,1.-sq(relative.x)*0.65-sq(relative.y)*0.30));
    let fissure=pow(sat(1.-abs(sin(relative.y*31.+relative.x*19.+feather*7.))),24.);
    let fresnel=sandFresnel(nv,vec3f(0.046));
    let ray=reflect(-v,n);
    let coolCard=pow(sat(dot(ray,unit(vec3f(-0.75,0.25,0.60)))),7.);
    let reflected=sandEnvironment(ray)+vec3f(3.4,4.0,5.4)*coolCard;
    let transmitted=sandEnvironment(refract(-v,n,1./1.54));
    let absorption=exp(-vec3f(0.12,0.56,1.7)*thickness);
    // Same amber-core energy scale as forge 0, but driven by beach backlight.
    // Rest-space mineral inclusions remain continuous across every facet.
    let core=vec3f(1.8,0.52,0.07)*pow(thickness,2.2)*(0.55+0.45*feather);
    let body=core+(transmitted*0.12)*absorption;
    let glint=sandSpec(n,v,l,0.075,vec3f(0.046))*sunlight*vis;
    return body*(vec3f(1.)-fresnel)+reflected*fresnel+glint
        +vec3f(0.30,0.19,0.06)*fissure*thickness;
}

fn shade(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    let brightness=select(sandSurroundings(g.eye.w),1.,a.mat==6u);
    return sandSurface(a,n,v,vis)*brightness;
}
fn sky(ro:vec3f,rd:vec3f)->vec3f { return backdrop(rd); }
