// Inside the chip. Materials 1..39 die, 40..59 board, 60..69 moving package. Local seconds.
fn circuitEase(a:f32,b:f32,t:f32)->f32 {
    let u=clamp((t-a)/(b-a),0.,1.);return u*u*(3.-2.*u);
}
fn circuitRotate(p:vec3f,angle:f32)->vec3f {
    let c=cos(angle);let s=sin(angle);
    return vec3f(p.x,c*p.y-s*p.z,s*p.y+c*p.z);
}
fn circuitSignal(u0:f32)->vec3f {
    let u=clamp(u0,0.,1.);
    return vec3f(0.12*u*u*(3.-2.*u)+0.036*sin(2.*PI*u),
        0.19+0.015*sin(PI*u),0.63-1.35*u);
}
fn circuitTravel(t:f32)->f32 {
    if(t<1.5) {return 0.31*circuitEase(0.72,1.5,t);}
    if(t<2.24) {return 0.31+0.31*circuitEase(1.5,2.24,t);}
    return 0.62+0.38*circuitEase(2.24,3.48,t);
}
fn circuitLanding(i:u32)->f32 {
    if(i==0u) {return 0.72;}
    if(i==1u) {return 1.50;}
    return 2.24;
}
fn circuitBridge(i:u32)->vec3f {
    if(i==0u) {return vec3f(0.,0.318,0.310);}
    if(i==1u) {return vec3f(0.,0.302,-0.1085);}
    return vec3f(0.,0.307,-0.527);
}
fn circuitPitch(t:f32)->f32 {return -0.42*(1.-circuitEase(4.35,5.20,t));}
fn circuitOrigin(t:f32)->vec3f {
    let u=clamp((t-4.65)/0.95,0.,1.);
    var rebound=0.;
    if(t>5.6) {rebound=0.0025*exp(-32.*(t-5.6))*abs(sin(72.*(t-5.6)));}
    return vec3f(12.,0.157+0.893*(1.-u*u)+rebound,-0.20);
}
fn circuitPulseColor()->vec3f {return vec3f(0.20,2.8,5.0);}
// A common gold softbox pattern in the two local contact frames. During the
// short handoff it gives the ring and the ball the same peak/average radiance;
// the sphere then returns to its full photographic lower-hemisphere lighting.
fn circuitTransferGold(q:vec2f)->vec3f {
    let broad=exp(-sq((q.x+0.32)/0.48));
    let edge=exp(-sq((q.x-0.67)/0.095));
    return vec3f(0.24,0.115,0.026)+vec3f(0.79,0.49,0.17)*broad
        +vec3f(1.25,0.91,0.39)*edge;
}
// Normalized projected coordinates of the CONTACT only. Matching this local
// material footprint accounts for the sphere's perspective, which an unprojected
// radius/normal comparison misses. This is not a full-frame transition overlay.
fn circuitMatchQ(p:vec3f,anchor:vec3f,plane_radius:f32)->vec2f {
    let center_uv=uvOf(g.vp*vec4f(anchor,1.));
    let edge_uv=uvOf(g.vp*vec4f(anchor+vec3f(plane_radius,0.,0.),1.));
    let projected=uvOf(g.vp*vec4f(p,1.));
    let radius_u=max(abs(edge_uv.x-center_uv.x),0.00001);
    return (projected-center_uv)*vec2f(1.,-1.)
        /vec2f(radius_u,radius_u*g.res.x/g.res.y);
}
fn windPose(a:Vertex)->Pose {
    let material=u32(round(a.tint.a*255.));
    let t=clamp(g.eye.w,0.,6.);
    var p=a.p;var n=unit(a.n.xyz);
    if(material<40u) {
        if((material>=20u && material<=22u) || (material>=26u && material<=28u)) {
            var layer=material-20u;
            if(material>=26u) {layer=material-26u;}
            let impact=circuitLanding(layer);
            let u=circuitEase(impact-0.60,impact,t);
            // Short visible stroke across the upper field, not a distant roof
            // that only arrives after it has already disappeared above frame.
            var displacement=select(0.12,0.21,layer==0u)*(1.-u);
            // Positive elastic compression recovery, with a hard stop at the via.
            if(t>impact) {
                displacement+=0.003*exp(-27.*(t-impact))*abs(sin(66.*(t-impact)));
            }
            p.y+=displacement;
        }
        // The patterned silicon surface becomes its own layered architecture.
        // Inverse-transpose preserves side normals while crossing this scale.
        let relief=0.004+0.996*circuitEase(0.12,0.92,t);
        p.y=0.12+(p.y-0.12)*relief;
        n=unit(vec3f(n.x,n.y/relief,n.z));
    }
    if(material>=60u && material<70u) {
        if(material==63u) {p.y+=0.36*(1.-circuitEase(4.36,5.12,t));}
        let pitch=circuitPitch(t);
        p=circuitOrigin(t)+circuitRotate(p,pitch);
        n=circuitRotate(n,pitch);
    }
    return Pose(p,n);
}

// Photographic lights reflected in the actual bevel normals. The white strip is
// broad enough to read as a machined metal surface, never as a colored plastic rim.
fn circuitEnvironment(rd:vec3f,roughness:f32)->vec3f {
    var color=mix(vec3f(0.0015,0.0025,0.004),vec3f(0.025,0.042,0.064),sat(rd.y*0.6+0.4));
    let w=0.045+roughness*0.34;
    let strip=exp(-sq((rd.x+0.18)/w))*smoothstep(0.08,0.48,rd.y)
        *(1.-smoothstep(0.96,1.,rd.y));
    let top=pow(max(dot(rd,unit(vec3f(-0.62,0.62,-0.48))),0.),mix(180.,12.,roughness));
    let side=pow(max(dot(rd,unit(vec3f(0.8,0.32,0.40))),0.),mix(95.,8.,roughness));
    let back=pow(max(dot(rd,unit(vec3f(0.13,0.69,-0.71))),0.),mix(150.,10.,roughness));
    color+=vec3f(3.8,4.3,4.8)*strip;
    color+=vec3f(4.9,5.5,6.0)*top;
    color+=vec3f(0.95,0.71,0.46)*side;
    color+=vec3f(1.1,1.65,2.1)*back;
    return color;
}
// Real metals need something bright to reflect BELOW the chip, too. These
// broad lower cards keep the pin field richly gold instead of black with dots.
fn circuitLowerCards(rd:vec3f,roughness:f32)->vec3f {
    let lower=pow(max(dot(rd,unit(vec3f(-0.26,-0.82,0.51))),0.),mix(26.,5.,roughness));
    let ribbon=exp(-sq((rd.x-0.24)/(0.15+roughness*0.35)))
        *smoothstep(-0.05,0.65,-rd.y);
    let rim=pow(max(dot(rd,unit(vec3f(0.72,-0.42,-0.54))),0.),mix(40.,8.,roughness));
    return vec3f(0.23,0.25,0.28)+vec3f(2.5,2.4,2.1)*lower
        +vec3f(3.1,2.8,2.2)*ribbon+vec3f(1.6,1.9,2.3)*rim;
}
fn circuitFresnel(c:f32,f0:vec3f)->vec3f {
    return f0+(vec3f(1.)-f0)*pow(1.-sat(c),5.);
}
fn circuitBrdf(n:vec3f,v:vec3f,l:vec3f,base:vec3f,metallic:f32,roughness:f32)->vec3f {
    let h=unit(v+l);
    let nl=max(dot(n,l),0.);let nv=max(dot(n,v),0.001);
    let nh=max(dot(n,h),0.);let vh=max(dot(v,h),0.);
    let alpha=max(roughness*roughness,0.018);let aa=alpha*alpha;
    let den=nh*nh*(aa-1.)+1.;
    let distribution=aa/(PI*den*den+0.00001);
    let k=sq(roughness+1.)*0.125;
    let geometry=(nv/(nv*(1.-k)+k))*(nl/(nl*(1.-k)+k));
    let fresnel=circuitFresnel(vh,mix(vec3f(0.045),base,metallic));
    let specular=fresnel*distribution*geometry/max(4.*nl*nv,0.001);
    return ((vec3f(1.)-fresnel)*base*(1.-metallic)/PI+specular)*nl;
}
fn circuitGrid(p:vec2f,frequency:f32,width:f32,footprint:f32)->f32 {
    let d=abs(fract(p*frequency)-0.5);
    let aa=max(footprint*frequency,0.0001);
    return (1.-smoothstep(width,width+aa,min(d.x,d.y)))
        *(1.-smoothstep(0.12,0.5,aa));
}

struct CircuitAir { radiance:vec3f, transmittance:f32 }
// A small bounded single-scattering integral, seen through gaps between layers.
// The oblique shafts have volume/parallax and stop at the shaded surface.
// Density is deliberately low: copper edge detail survives the atmosphere.
fn circuitAir(ro:vec3f,rd:vec3f,distance:f32)->CircuitAir {
    let span=min(distance,1.45);
    let step=span/12.;
    var transmittance=1.;var radiance=vec3f(0.);
    for(var i=0u;i<12u;i+=1u) {
        let p=ro+rd*(step*(f32(i)+0.5));
        let inside=smoothstep(0.13,0.18,p.y)*(1.-smoothstep(0.60,0.85,p.y))
            *(1.-smoothstep(0.85,0.99,abs(p.x)))*(1.-smoothstep(0.85,0.99,abs(p.z)));
        let lane=abs(fract((p.z+p.y*0.48)/0.21)-0.5);
        let shaft=exp(-sq(lane/0.075));
        let side=exp(-sq((p.x+0.29*p.y-0.09)/0.085));
        let density=inside*(0.055+0.48*shaft*side);
        let opacity=1.-exp(-density*step);
        radiance+=transmittance*opacity*(vec3f(0.10,0.22,0.34)+vec3f(0.35,0.63,0.90)*shaft);
        transmittance*=1.-opacity;
    }
    return CircuitAir(radiance,transmittance);
}

fn shade(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    // Unconditional derivatives, before any material/time branch. All procedural
    // micro detail is band limited with this footprint; no divergent derivatives.
    let footprint=max(length(fwidth(a.p)),0.000001);
    let uv_footprint=max(length(fwidth(a.uv)),0.000001);
    let t=clamp(g.eye.w,0.,6.);
    let material=a.mat;
    var base=a.tint;
    var metallic=0.0;
    var roughness=0.36;
    var emission=vec3f(0.);
    let micro_weight=circuitEase(0.3,1.1,t)*(1.-circuitEase(3.75,4.55,t));
    let fine=1.-smoothstep(0.00025,0.0025,footprint);
    let grain=(noise(a.p*vec3f(380.,12.,140.))-0.5)*fine;
    if(material==1u || material==64u) {
        metallic=select(0.36,0.73,material==64u);
        roughness=select(0.42,0.22,material==64u);
        let grid=circuitGrid(a.p.xz+0.06,8.3333,0.014,footprint);
        let traces=circuitGrid(a.p.xz+0.002,170.,0.055,footprint);
        base=base*vec3f(0.50,0.73,1.0)+vec3f(0.006,0.015,0.028)*traces;
        emission+=vec3f(0.012,0.13,0.23)*grid;
        // Oxide interference stays deep blue/cyan, with subtle angle changes.
        base+=vec3f(0.005,0.025,0.046)*(0.5+0.5*cos(5.*dot(n,v)+a.p.x*3.));
    }
    if(material==2u) {metallic=0.55;roughness=0.22;emission=vec3f(0.015,0.13,0.24);}
    if(material==3u || (material>=20u && material<=22u) || material==61u) {
        metallic=0.97;roughness=0.24+grain*0.07;
        base*=0.84+0.16*noise(a.p*vec3f(3.,11.,21.));
    }
    if(material==13u) {
        // Separate finish for the supporting conductor: its reflection must not
        // turn into a second white rail beside the traveling packet.
        base=vec3f(0.25,0.075,0.024);metallic=0.84;roughness=0.34+grain*0.05;
    }
    if(material==4u || material==44u || material==60u) {
        metallic=0.08;roughness=0.40+grain*0.06;
    }
    if(material==5u || material==43u || material==66u) {
        metallic=0.95;roughness=0.29+grain*0.09;
    }
    if(material==6u || material==11u || material==12u || material==42u || material==62u || material==65u) {
        metallic=0.97;roughness=0.205+grain*0.04;
    }
    if(material==7u) {
        // A dark cyan glass conductor, not a continuous white specular strip.
        base=vec3f(0.004,0.025,0.042);metallic=0.10;roughness=0.48;
        let u=circuitTravel(t);
        let width=max(0.023,uv_footprint*1.6);
        let front=exp(-sq((a.uv.x-u)/width));
        let wake=exp(-max(u-a.uv.x,0.)*24.)*step(a.uv.x,u);
        let on=circuitEase(0.72,0.78,t);
        emission=vec3f(0.003,0.034,0.065)+on*(circuitPulseColor()*0.70*front
            +vec3f(0.015,0.32,0.65)*wake);
    }
    if(material==8u) {
        emission=circuitPulseColor()+vec3f(1.5,2.,2.)*pow(max(dot(n,v),0.),24.);
        base*=0.04;
    }
    if(material==9u) {
        emission=vec3f(0.015,0.11,0.19)*(0.8+0.2*sin(a.p.z*7.+a.p.y*12.));
        metallic=0.4;
    }
    if(material==10u) {
        emission=vec3f(0.008,0.07,0.12)+circuitPulseColor()*0.62*circuitEase(3.25,3.48,t);
    }
    if(material>=26u && material<=28u) {
        let impact=circuitLanding(material-26u);
        let age=t-impact;
        let front=exp(-sq((abs(a.p.x)-max(age,0.)*2.4)/0.075))*step(0.,age);
        emission=vec3f(0.008,0.04,0.075)+vec3f(0.65,2.8,4.4)*front
            +vec3f(0.015,0.16,0.26)*circuitEase(impact,impact+0.22,t);
        metallic=0.5;roughness=0.24;
    }
    if(material==40u) {
        metallic=0.18;roughness=0.44;
        let weave=circuitGrid(a.p.xz,130.,0.07,footprint);
        base*=0.92+0.08*weave;
    }
    if(material==41u) {
        metallic=0.86;roughness=0.32;
        let distance=abs(a.p.x-12.);
        let pulse=exp(-sq((distance-0.43-max(t-5.6,0.)*3.3)/0.065))*step(5.6,t);
        emission=vec3f(0.1,0.6,0.8)*pulse;
    }
    if(material==63u) {
        metallic=0.97;roughness=0.255+grain*0.04;
        // Fine lapping scratches affect roughness, never painted stripes.
        let milling=(noise(vec3f(a.p.x*850.,a.p.y*3.,a.p.z*21.))-0.5)*fine;
        roughness+=milling*0.045;
    }
    // The received packet starts with the SAME ellipse/core as the outgoing
    // gold ring. It then expands over the ball's curved surface and dies away.
    var contact_q=vec2f(0.);
    var contact_ring=0.;
    var contact_core=0.;
    if(material==65u) {
        let local_p=circuitRotate(a.p-circuitOrigin(t),-circuitPitch(t));
        let relative=(local_p-vec3f(0.10,-0.0255,-0.26))/0.0145;
        let on_surface=vec2f(relative.x,dot(relative,unit(vec3f(0.,0.125,0.105))));
        let anchor=circuitOrigin(t)+circuitRotate(vec3f(0.10,-0.0255,-0.26),circuitPitch(t));
        let distance=length(g.eye.xyz-anchor);
        let tangent_radius=0.0145*distance/sqrt(max(distance*distance-0.0145*0.0145,0.000001));
        contact_q=mix(circuitMatchQ(a.p,anchor,tangent_radius),on_surface,circuitEase(3.83,3.97,t));
        let ellipticity=mix(0.6432,1.,circuitEase(3.75,3.97,t));
        let radial=length(contact_q*vec2f(1.,1./ellipticity));
        let ring_radius=0.625+1.2*circuitEase(3.75,4.12,t);
        let ring_wave=exp(-sq((radial-ring_radius)/0.045));
        let core_position=vec2f(0.,0.0456*(1.-circuitEase(3.75,3.97,t)));
        let core_distance=length(contact_q-core_position);
        let core_aa=clamp(footprint/0.0145,0.003,0.040);
        let core=1.-smoothstep(0.253-core_aa,0.253+core_aa,core_distance);
        let decay=1.-circuitEase(3.86,4.20,t);
        emission=circuitPulseColor()*(0.62*ring_wave+core)*decay;
        emission+=vec3f(1.5,2.,2.)*pow(max(1.-sq(core_distance/0.253),0.),12.)*decay;
        emission+=vec3f(0.01,0.12,0.23)*step(radial,ring_radius)
            *circuitEase(3.75,3.94,t)*(1.-circuitEase(4.05,4.32,t));
        contact_ring=ring_wave*decay;
        contact_core=core*decay;
    }
    if(material<40u) {
        // Preserve forge's deep-blue cyan reticle on the first frame. Copper is
        // revealed with the descent into depth, not prematurely as an orange grid.
        let reveal=circuitEase(0.10,0.84,t);
        base=mix(vec3f(0.012,0.036,0.075),base,reveal);
        metallic=mix(0.42,metallic,reveal);
        roughness=mix(0.32,roughness,reveal);
    }
    let reflection=reflect(-v,n);
    let fresnel=circuitFresnel(max(dot(n,v),0.),mix(vec3f(0.045),base,metallic));
    var environment=circuitEnvironment(reflection,roughness);
    if(material==1u) {environment*=0.24;}
    if(material==13u) {environment*=0.20;}
    if(material>=20u && material<=22u) {
        // Burnished undersides read against the cool aisle even before impact.
        environment+=circuitLowerCards(reflection,0.36)*0.76;
    }
    let direct=circuitBrdf(n,v,unit(g.light.xyz),base,metallic,roughness);
    var color=direct*vec3f(4.4,5.0,5.8)*vis;
    color+=environment*fresnel*(0.30+0.70*vis);
    color+=base*(1.-metallic)*vec3f(0.055,0.078,0.12)*(0.45+0.55*max(n.y,0.));
    // Restrained amber return card gives copper a recognizably metallic warm face.
    color+=circuitBrdf(n,v,unit(vec3f(0.88,0.21,0.33)),base,metallic,roughness)
        *vec3f(0.9,0.55,0.27)*(0.3+0.7*vis);
    if(material<40u && material!=7u && material!=8u) {
        let head=circuitSignal(circuitTravel(t))+vec3f(0.,0.016,0.);
        let delta=head-a.p;let distance2=dot(delta,delta);
        let incident=max(dot(n,unit(delta)),0.);
        let power=0.018/(distance2+0.0025)*circuitEase(0.72,0.80,t);
        color+=(base*0.25+vec3f(0.025,0.19,0.34))*power*incident;
        color+=base*vec3f(0.022,0.034,0.050)*micro_weight;
        // Each impact sends an illumination front OUT from its mechanical feet.
        // The warm edge lighting is fixed to that actual bridge, not the camera.
        for(var layer=0u;layer<3u;layer+=1u) {
            let bridge=circuitBridge(layer);
            let age=t-circuitLanding(layer);
            let wash=exp(-sq((a.p.z-bridge.z)/0.095));
            let front=exp(-sq((abs(a.p.x)-max(age,0.)*1.7)/0.070))*step(0.,age);
            color+=vec3f(0.025,0.38,0.65)*wash*front;
        }
    }
    if(material==7u) {color*=0.10;}
    // All changes to the macro product lighting are fully gone by local 4.8;
    // the approved final 1.2 seconds retain the original shader response.
    let underlight=step(3.75,t)*(1.-circuitEase(4.40,4.80,t));
    if(material==62u || material==65u) {
        let local_reflection=circuitRotate(reflection,-circuitPitch(t));
        color+=circuitLowerCards(local_reflection,roughness)*base*0.72*underlight;
        let softkey=circuitRotate(unit(vec3f(-0.32,-0.81,0.48)),circuitPitch(t));
        color+=circuitBrdf(n,v,softkey,base,0.97,0.30)*vec3f(2.0,2.2,2.5)*underlight;
        if(material==65u) {
            color=mix(color,circuitTransferGold(contact_q),1.-circuitEase(3.84,4.08,t));
        }
        let local_p=circuitRotate(a.p-circuitOrigin(t),-circuitPitch(t));
        let packet_distance=length(local_p-vec3f(0.10,-0.0255,-0.26));
        let propagation=exp(-sq((packet_distance-max(t-3.75,0.)*0.36)/0.018));
        color+=vec3f(0.04,0.65,1.0)*propagation
            *circuitEase(3.75,3.83,t)*(1.-circuitEase(4.22,4.42,t));
    }
    if(material==60u) {
        color+=vec3f(0.009,0.028,0.048)*underlight*(0.65+0.35*abs(n.y));
    }
    if(material==11u || material==12u) {
        let q=circuitMatchQ(a.p,circuitSignal(1.),0.0336);
        color=mix(color,circuitTransferGold(q),circuitEase(3.32,3.62,t));
    }
    if(material==10u) {
        color=mix(color,vec3f(0.012,0.035,0.052),circuitEase(3.32,3.62,t));
    }
    if(material==65u) {
        color=mix(color,vec3f(0.012,0.035,0.052),sat(contact_ring+contact_core));
    }
    color+=emission;
    if(material<40u) {
        // Thin-film cyan transmission look for the first .18s. The renderer is
        // opaque: use a layered reticle response, never fake alpha or a white key.
        let grid=circuitGrid(a.p.xz+0.06,8.3333,0.022,footprint);
        let detail=circuitGrid(a.p.xz+0.002,66.6667,0.035,footprint);
        let edge=pow(1.-max(dot(n,v),0.),3.);
        var reticle=vec3f(0.003,0.015,0.029)+vec3f(0.018,0.090,0.125)*grid
            +vec3f(0.007,0.026,0.036)*detail+vec3f(0.004,0.020,0.030)*edge;
        if(material==2u || material==9u || (material>=26u && material<=28u)) {
            reticle+=vec3f(0.012,0.065,0.085);
        }
        color=mix(reticle,color,circuitEase(0.18,0.52,t));
    }
    if(t<3.75) {
        let air=circuitAir(g.eye.xyz,-v,length(g.eye.xyz-a.p));
        color=color*air.transmittance+air.radiance;
    }
    return color;
}

fn backdrop(rd:vec3f)->vec3f {
    let halo=pow(max(dot(rd,unit(vec3f(-0.35,0.55,-0.70))),0.),10.);
    var color=vec3f(0.0015,0.0030,0.0055)+vec3f(0.006,0.011,0.018)*halo;
    color+=vec3f(0.007,0.019,0.029)*step(3.75,g.eye.w)
        *(1.-circuitEase(4.40,4.80,g.eye.w));
    if(g.eye.w<3.75) {
        let air=circuitAir(g.eye.xyz,rd,1.45);
        color=color*air.transmittance+air.radiance;
    }
    return color;
}
fn sky(ro:vec3f,rd:vec3f)->vec3f { return backdrop(rd); }
