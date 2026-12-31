// The workshop. 1 basalt, 2 metal, 3 recess, 4 board, 5 trackpad, 6 cold light, 7 brass, 8 amber light,
// 10 paper, 11 key legend, 12 chip, 13 keycap, 14 display, 15 skin, 16 nail, 17 sleeve, 18 titanium.
// 40..66 are the circuit scene's board. Bit 128 marks the room.

fn stEase(a:f32,b:f32,t:f32)->f32 {
    let q=clamp((t-a)/(b-a),0.,1.);
    return clamp(q*q*q*(q*(q*6.-15.)+10.),0.,1.);
}
fn stArch(u:f32)->f32 {return 4.*u*(1.-u)*(1.28-.56*u)*.135;}
fn stRotateX(p:vec3f,angle:f32)->vec3f {
    let cs=cos(angle);let sn=sin(angle);
    return vec3f(p.x,p.y*cs-p.z*sn,p.y*sn+p.z*cs);
}
fn windPose(a:Vertex)->Pose {return Pose(a.p,a.n.xyz);}

fn stSegment(p:vec2f,a:vec2f,b:vec2f)->f32 {
    let ab=b-a;
    return length(p-a-ab*clamp(dot(p-a,ab)/max(dot(ab,ab),.0000001),0.,1.));
}

fn stScreen(uv:vec2f,footprint:f32)->vec3f {
    // This is also the flight opening's exact scene-linear background/white.
    let black=vec3f(.000911,.002125,.003677);
    let t=g.eye.w;
    let progress=stEase(2.62,3.60,t);
    let u=(uv.x-.165)/.67;
    let closest=clamp(u,0.,progress);
    let curve=vec2f(.165+.67*closest,.59-stArch(closest)*1.34);
    let delta=(uv-curve)*vec2f(2.,1.);
    let slope=-4.*.135*((1.-2.*closest)*(1.28-.56*closest)-.56*closest*(1.-closest));
    var distance=length(delta);
    if(u>0. && u<progress) {distance=abs(delta.y)/sqrt(1.+slope*slope);}
    let aa=max(footprint*.56,.00002);
    // .005 frame-height full stroke; at the endpoint the 2:1 display is the frame.
    let stroke=(1.-smoothstep(.0025-aa,.0025+aa,distance))*stEase(2.60,2.64,t);
    let cursor_origin=vec2f(.165+.67*progress,.59-stArch(progress)*1.34);
    let q=(uv-cursor_origin)*vec2f(2.,1.)-vec2f(.010,.012);
    let stem=stSegment(q,vec2f(0.),vec2f(.008,.024));
    let flank=stSegment(q,vec2f(0.),vec2f(.023,.013));
    let tail=stSegment(q,vec2f(.008,.024),vec2f(.012,.014));
    let head=stSegment(q,vec2f(.012,.014),vec2f(.023,.013));
    let cursor=(1.-smoothstep(.0009-aa,.0009+aa,min(min(stem,flank),min(tail,head))))
        *stEase(2.48,2.60,t)*(1.-stEase(3.65,3.94,t));
    return mix(black,vec3f(1.),max(stroke,cursor));
}

// Same-film incoming board optics; retain CIRCUIT luminance at the cut.
fn stJoinEnvironment(rd:vec3f,roughness:f32)->vec3f {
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
fn stJoinFresnel(c:f32,f0:vec3f)->vec3f {
    return f0+(vec3f(1.)-f0)*pow(1.-sat(c),5.);
}
fn stJoinBrdf(n:vec3f,v:vec3f,l:vec3f,base:vec3f,metallic:f32,roughness:f32)->vec3f {
    let h=unit(v+l);
    let nl=max(dot(n,l),0.);let nv=max(dot(n,v),0.001);
    let nh=max(dot(n,h),0.);let vh=max(dot(v,h),0.);
    let alpha=max(roughness*roughness,0.018);let aa=alpha*alpha;
    let den=nh*nh*(aa-1.)+1.;
    let distribution=aa/(PI*den*den+0.00001);
    let k=sq(roughness+1.)*0.125;
    let geometry=(nv/(nv*(1.-k)+k))*(nl/(nl*(1.-k)+k));
    let fresnel=stJoinFresnel(vh,mix(vec3f(0.045),base,metallic));
    let specular=fresnel*distribution*geometry/max(4.*nl*nv,0.001);
    return ((vec3f(1.)-fresnel)*base*(1.-metallic)/PI+specular)*nl;
}
fn stJoinGrid(p:vec2f,frequency:f32,width:f32,footprint:f32)->f32 {
    let d=abs(fract(p*frequency)-0.5);
    let aa=max(footprint*frequency,0.0001);
    return (1.-smoothstep(width,width+aa,min(d.x,d.y)))
        *(1.-smoothstep(0.12,0.5,aa));
}

// Analytic studio sources supply broad photography reflections without textures.
// The rear cold slit and amber practical positions are also physical geometry.
fn stEnvironment(rd:vec3f,rough:f32)->vec3f {
    let top=exp(-pow(abs((rd.x+.28)/(.32+rough*.4)),4.)
        -pow(abs((rd.z-.05)/(.58+rough*.4)),4.))*smoothstep(.23,.7,rd.y);
    let strip=exp(-sq((rd.x+.72)/(.028+rough*.16)))
        *smoothstep(-.45,.4,rd.y)*(1.-smoothstep(.55,.94,rd.y));
    let edge=exp(-sq((rd.z+.70)/(.04+rough*.14)))*smoothstep(-.1,.55,rd.y);
    let warm=pow(max(dot(rd,unit(vec3f(.78,.34,.50))),0.),max(9.,65.*(1.-rough)));
    let front=pow(max(dot(rd,unit(vec3f(.12,.74,.66))),0.),mix(12.,3.,rough));
    let warm_strip=exp(-sq((abs(rd.x)-.73)/(.12+rough*.22)))
        *smoothstep(.03,.36,rd.y);
    return vec3f(.10,.125,.16)+vec3f(2.6,2.8,3.1)*top
        +vec3f(.38,.67,1.05)*strip+vec3f(.34,.60,.87)*edge
        +vec3f(1.5,1.0,.58)*warm+vec3f(1.35,1.25,1.10)*front
        +vec3f(2.1,1.55,.95)*warm_strip;
}

fn stBoardShade(a:Varying,n:vec3f,v:vec3f,vis:f32,pixel:f32)->vec3f {
    let material=a.mat;
    let p=a.p+vec3f(12.,0.,0.);
    let fine=1.-smoothstep(.00025,.0025,pixel);
    let grain=(noise(p*vec3f(380.,12.,140.))-.5)*fine;
    var base=a.tint;
    var metallic=.08;
    var rough=.40+grain*.06;
    if(material==40u) {
        metallic=.18;rough=.44;
        base*=.92+.08*stJoinGrid(p.xz,130.,.07,pixel);
    }
    if(material==41u) {metallic=.86;rough=.32;}
    if(material==43u || material==66u) {metallic=.95;rough=.29+grain*.09;}
    if(material==42u || material==62u || material==65u) {metallic=.97;rough=.205+grain*.04;}
    if(material==61u) {
        metallic=.97;rough=.24+grain*.07;
        base*=.84+.16*noise(p*vec3f(3.,11.,21.));
    }
    if(material==63u) {
        metallic=.97;rough=.255+grain*.04;
        rough+=(noise(vec3f(p.x*850.,p.y*3.,p.z*21.))-.5)*fine*.045;
    }
    let fresnel=stJoinFresnel(max(dot(n,v),0.),mix(vec3f(.045),base,metallic));
    var color=stJoinBrdf(n,v,unit(g.light.xyz),base,metallic,rough)*vec3f(4.4,5.,5.8)*vis;
    color+=stJoinEnvironment(reflect(-v,n),rough)*fresnel*(.30+.70*vis);
    color+=base*(1.-metallic)*vec3f(.055,.078,.12)*(.45+.55*max(n.y,0.));
    color+=stJoinBrdf(n,v,unit(vec3f(.88,.21,.33)),base,metallic,rough)
        *vec3f(.9,.55,.27)*(.3+.7*vis);
    return color;
}

// Matched to the two visible task-light diffusers. Four samples give broad
// highlights and a softly graded lift to each airborne key, not a point hotspot.
fn stPractical(p:vec3f,n:vec3f,v:vec3f,base:vec3f,metal:f32,rough:f32)->vec3f {
    var result=vec3f(0.);
    for(var side=0;side<2;side+=1) {
        let x=select(-3.15,3.25,side==1);
        let y=select(1.55,1.90,side==1);
        for(var tap=0;tap<4;tap+=1) {
            let source=vec3f(x,y,-1.25+f32(tap)*.80);
            let delta=source-p;
            let light=unit(delta);
            let diffuse=base*(1.-metal)*max(dot(n,light),0.)/PI;
            result+=(stBRDF(base,metal,max(rough,.30),n,v,light)+diffuse*.22)
                *vec3f(5.5,4.25,2.9)/(2.+dot(delta,delta)*.48);
        }
    }
    return result;
}

fn stBRDF(base:vec3f,metal:f32,rough:f32,n:vec3f,v:vec3f,l:vec3f)->vec3f {
    let nl=max(dot(n,l),0.);
    let nv=max(dot(n,v),.001);
    let half_vec=unit(l+v);
    let nh=max(dot(n,half_vec),0.);
    let vh=max(dot(v,half_vec),0.);
    let alpha2=pow(rough,4.);
    let denom=nh*nh*(alpha2-1.)+1.;
    let distribution=alpha2/max(PI*denom*denom,.000001);
    let k=sq(rough+1.)*.125;
    let masking=nv/(nv*(1.-k)+k)*nl/(nl*(1.-k)+k);
    let f0=mix(vec3f(.04),base,metal);
    let fresnel=f0+(vec3f(1.)-f0)*pow(1.-vh,5.);
    let spec=distribution*masking*fresnel/max(4.*nv*max(nl,.001),.001);
    return ((vec3f(1.)-fresnel)*base*(1.-metal)/PI+spec)*nl;
}

fn stFloorReflection(p:vec3f,n:vec3f,v:vec3f)->vec3f {
    let t=g.eye.w;
    let angle=(90.-105.*stEase(.95,2.15,t))*PI/180.;
    let arrival=1.-stEase(.65,1.23,t);
    let origin=vec3f(0.,.29,-1.04)+vec3f(0.,.12,-4.6)*arrival;
    let normal=stRotateX(vec3f(0.,0.,1.),angle);
    let center=origin+stRotateX(vec3f(0.,1.03,.039),angle);
    let ray=reflect(-v,n);
    let denominator=dot(ray,normal);
    if(denominator>=-.0001) {return vec3f(0.);}
    let distance=dot(center-p,normal)/denominator;
    if(distance<=0.) {return vec3f(0.);}
    let hit=stRotateX(p+ray*distance-origin,-angle);
    let uv=vec2f(hit.x/3.52+.5,.5-(hit.y-1.03)/1.76);
    if(any(uv<vec2f(0.)) || any(uv>vec2f(1.))) {return vec3f(0.);}
    // A broad footprint and five deterministic taps emulate basalt roughness.
    let blur=.014;
    let color=(stScreen(uv,blur)+stScreen(uv+vec2f(blur,0.),blur)
        +stScreen(uv-vec2f(blur,0.),blur)+stScreen(uv+vec2f(0.,blur),blur)
        +stScreen(uv-vec2f(0.,blur),blur))*.2;
    return color*(.045+.10*pow(1.-max(dot(n,v),0.),5.));
}

fn shade(a:Varying,n:vec3f,v:vec3f,vis:f32)->vec3f {
    // Derivatives execute before every material branch, in uniform control flow.
    let pixel=max(length(dpdx(a.p)),length(dpdy(a.p)));
    let screen_pixel=max(length(dpdx(a.uv)),length(dpdy(a.uv)));
    let material=a.mat&127u;
    let workshop=a.mat>=128u;
    let reveal=stEase(.12,.85,g.eye.w);
    let detail=1.-smoothstep(.0007,.006,pixel);
    if(a.mat>=40u && a.mat<=66u) {return stBoardShade(a,n,v,vis,pixel);}
    if(material==14u) {
        let overscan=1.+.035*stEase(6.25,6.85,g.eye.w);
        let uv=(a.uv-.5)*overscan+.5;
        let graphic=stScreen(uv,screen_pixel*overscan);
        let reflection=reflect(-v,n);
        let soft_glare=exp(-sq((reflection.x+.28)/.32)-sq((reflection.y-.32)/.45));
        let edge_glare=exp(-sq((uv.x-.96)/.085))*(1.-smoothstep(.22,.95,uv.y));
        // Real cover-glass sheen during the hero view; EXACTLY zero at handoff.
        let glare=(vec3f(.022,.030,.041)*soft_glare+vec3f(.018,.012,.006)*edge_glare)
            *(1.-stEase(4.6,6.15,g.eye.w));
        return graphic+glare;
    }
    let backdrop=vec3f(.0015,.0030,.0055)+vec3f(.006,.011,.018)
        *pow(max(dot(-v,unit(vec3f(-.35,.55,-.70))),0.),10.);
    if(workshop && reveal<=0.) {return backdrop;}
    if(material==6u) {return mix(backdrop,a.tint*3.4,reveal);}
    if(material==8u) {return mix(backdrop,a.tint*7.,reveal);}
    if(material==23u) {return mix(backdrop,a.tint*3.5,reveal);}
    if(material==11u) {return a.tint*1.15;}
    if(material==19u) {return a.tint*.65;}

    var base=a.tint;
    var rough=.38;
    var metal=0.;
    var norm=n;
    let grain=noise(a.p*145.);
    if(material==1u) {
        rough=.37;
        base*=.76+.33*noise(a.p*8.3)+.12*grain;
        let fleck=smoothstep(.84,.97,hash(floor(a.p.xz*1800.)))*detail;
        base+=vec3f(.045,.048,.052)*fleck;
        norm=unit(n+vec3f(sin(a.p.z*95.),0.,sin(a.p.x*83.))*.009*detail);
    }
    if(material==2u || material==7u || material==12u || material==18u) {
        metal=1.;rough=.24;
        if(material==12u) {rough=.21;}
        if(material==7u) {rough=.28;}
        if(material==18u) {metal=.82;rough=.29;}
        let brushed=sin(a.p.z*4600.+sin(a.p.x*17.)*.7)*detail;
        rough+=brushed*.018+(grain-.5)*.018;
        norm=unit(n+vec3f(0.,0.,brushed*.007));
    }
    if(material==3u || material==4u) {rough=.54;base*=.8;}
    if(material==5u) {rough=.37;metal=.38;}
    if(material==10u) {rough=.82;base*=.94+.12*grain;}
    if(material==13u) {rough=.31;base*=.92+.14*grain;}
    if(material==15u || material==22u) {
        rough=.67;
        // Small, uneven creases follow the mesh's phalange coordinate. Palm UVs
        // are zero so the large dorsal form remains continuous and unstriped.
        let joint1=exp(-sq((a.uv.y-.43)*95.));
        let joint2=exp(-sq((a.uv.y-.72)*90.));
        let dorsal=pow(max(sin(a.uv.x*PI*2.),0.),3.);
        let wrinkle=(joint1+joint2)*dorsal*detail;
        let mottling=noise(a.p*27.)-.5;
        base*=.83*(1.-wrinkle*.17)*(.96+.09*grain);
        base+=vec3f(.018,.005,.003)*mottling;
        let pores=(noise(a.p*1900.)-.5)*detail;
        norm=unit(n+vec3f(pores*.023,pores*.013,-pores*.018));
    }
    if(material==16u || material==20u) {rough=.46;base*=.90;}
    if(material==21u) {rough=.59;}
    if(material==17u) {
        rough=.91;
        let weave=sin(a.p.x*1800.)*sin(a.p.z*1800.);
        base*=.86+.15*weave*detail;
    }
    let nl=max(dot(norm,g.light.xyz),0.);
    let nv=max(dot(norm,v),.001);
    let f0=mix(vec3f(.04),base,metal);
    let fresnel=f0+(vec3f(1.)-f0)*pow(1.-nv,5.);
    let reflection=stEnvironment(reflect(-v,norm),rough);
    let ambient=base*(1.-metal)*vec3f(.24,.27,.31);
    let key=stBRDF(base,metal,rough,norm,v,unit(g.light.xyz))*vec3f(4.4,4.8,5.4)*vis;
    let warm_vector=vec3f(3.9,1.7,1.8)-a.p;
    let warm=stBRDF(base,metal,rough,norm,v,unit(warm_vector))
        *vec3f(2.8,1.18,.36)/(1.+dot(warm_vector,warm_vector)*.35);
    let fill=stBRDF(base,metal,max(rough,.32),norm,v,unit(vec3f(-.20,.83,.52)))
        *vec3f(2.2,2.15,2.05);
    let practical=stPractical(a.p,norm,v,base,metal,rough);
    var color=ambient+key+warm+fill+practical+reflection*fresnel*(1.-rough*.45);
    // Contact remains visible even in the deep graphite palette.
    let near_desk=1.-smoothstep(.0,.12,a.p.y);
    let product_contact=exp(-pow(abs(a.p.x/1.96),6.)-pow(abs(a.p.z/1.23),6.));
    if(material==1u && n.y>.9) {
        color*=1.-.43*near_desk*product_contact;
        color+=stFloorReflection(a.p,norm,v);
        color+=vec3f(.012,.032,.057)*exp(-sq((a.p.z+2.77)*5.));
    }
    if(material==15u || material==22u) {
        let rim=pow(1.-nv,3.5);
        color+=vec3f(.10,.028,.008)*rim*(.3+.7*nl);
    }
    if(workshop) {color=mix(backdrop,color,reveal);}
    return max(color,vec3f(0.));
}

fn backdrop(rd:vec3f)->vec3f {
    return vec3f(.000911,.002125,.003677)
        +vec3f(.001,.002,.004)*pow(max(rd.y,0.),2.)*(1.-stEase(4.25,6.85,g.eye.w));
}
fn sky(ro:vec3f,rd:vec3f)->vec3f { return backdrop(rd); }
