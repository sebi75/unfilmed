// A cut through everything that settled here. x along the face, y up, z toward us.
// p0 squeeze, slip, crack, white heat   p1 day, slot width, star edge, key
// p2 jets, dust, whiteout, top   p3 star x, y, radius
fn windPose(a:Vertex)->Pose { return Pose(a.p,a.n.xyz); }
fn shade(a:Varying,n:vec3f,v:vec3f,visibility:f32)->vec3f { return vec3f(0.); }
var<private> T:f32;

fn crest(x:f32)->f32 {
    // Lift of a bed at x, 1 above the star. Uneven, leaning folds.
    return 0.70*cos(x*0.36)+0.30*cos(x*0.83)+0.20*sin(x*0.17)*step(0.,1.);
}
fn faultLine(p:vec2f)->f32 { return p.y-1.9-0.62*p.x-0.55*sin(p.x*0.55+0.8)-0.22*sin(p.x*1.7); }
fn faultTwo(p:vec2f)->f32 { return p.y+7.5-0.80*p.x-0.7*sin(p.x*0.4); }
// World to material: undo faults, then folds. m.y is height in the original stack.
fn material(p:vec2f)->vec2f {
    let c=g.p[0].x; if(c<=0.) { return p; }
    var q=p; let k=g.p[0].y;
    let star=vec2f(0.,g.p[3].y);
    let a=faultLine(p-star); q-=vec2f(0.85,0.53)*k*1.15*smoothstep(-0.02,0.02,a);
    let b=faultTwo(p-star); q+=vec2f(0.78,0.62)*k*0.8*smoothstep(0.02,-0.02,b);
    // Lean the axial planes so limbs overturn like cloth pushed along a table.
    let y0=q.y-star.y;
    let lean=q.x+c*0.55*y0+c*0.5*sin(y0*0.5);
    let grow=exp(-sq(y0/26.));
    let fold=c*6.4*mix(0.55,1.,grow)*crest(lean);
    let tight=c*c*1.5*sin(lean*1.55+0.9*sin(y0*0.33))*smoothstep(0.4,3.5,abs(lean));
    return vec2f(q.x+c*0.35*y0,q.y-fold-tight);
}
struct Bed { id:f32, u:f32, thick:f32, hard:f32 }
fn stack(h:f32)->f32 { let s=max(h+6.,0.)/30.; return 21.*pow(s,0.80); }
fn bedAt(m:vec2f)->Bed {
    let wave=0.13*sin(m.x*0.9+m.y*0.4)+0.07*sin(m.x*2.3+1.)+(soft3(vec3f(m.x/7.,m.y/9.,0.3))-0.5)*0.55;
    let w=stack(m.y+wave);
    var i=floor(w); let o=0.62*(hash(vec2f(i,3.))-0.5); let on=0.62*(hash(vec2f(i+1.,3.))-0.5);
    var lo=i+o; var hi=i+1.+on;
    if(w<lo) { hi=lo; i-=1.; lo=i+0.62*(hash(vec2f(i,3.))-0.5); }
    else if(w>=hi) { lo=hi; i+=1.; hi=i+1.+0.62*(hash(vec2f(i+1.,3.))-0.5); }
    return Bed(i,(w-lo)/(hi-lo),hi-lo,hash(vec2f(i,11.)));
}
fn bedColour(id:f32)->vec3f {
    let c=array<vec3f,8>(vec3f(0.31,0.29,0.22),vec3f(0.50,0.34,0.15),vec3f(0.15,0.165,0.16),vec3f(0.37,0.140,0.088),
        vec3f(0.62,0.54,0.39),vec3f(0.095,0.115,0.135),vec3f(0.38,0.24,0.13),vec3f(0.27,0.33,0.32));
    return c[u32(id+80.)%8u];
}
// Things that lived at each level. Height in x, mask in y, kind in z.
fn relic(m:vec2f)->vec3f {
    let where_=array<vec4f,9>(vec4f(0.55,21.35,0.62,0.),vec4f(-0.95,17.0,0.46,1.),vec4f(0.95,17.45,0.30,1.),vec4f(1.15,13.4,0.52,0.),
        vec4f(-0.5,13.0,0.7,2.),vec4f(-0.75,9.9,0.42,1.),vec4f(0.15,7.5,0.40,0.),vec4f(-0.65,4.3,0.5,2.),vec4f(-1.35,22.3,0.6,2.));
    for(var i=0;i<9;i+=1) {
        let w=where_[i]; let turn=w.x*3.+w.y; let c=cos(turn); let s=sin(turn);
        var q=(m-w.xy); q=vec2f(c*q.x-s*q.y,s*q.x+c*q.y)/w.z;
        let r=length(q); if(r>1.15) { continue; }
        if(w.w<0.5) {
            // Ammonite: a log spiral tube with ribs.
            let a=atan2(q.y,q.x); let k=0.30;
            let turnIn=log(max(r,0.03)*1.02)/(6.2831853*0.115)-a/6.2831853;
            let f=fract(turnIn); let tube=sqrt(max(1.-sq((f-0.5)*2.),0.));
            let whorl=floor(turnIn)*6.2831853+a;
            let ribs=0.5+0.5*cos(whorl*17.+f*1.6);
            let body=smoothstep(1.02,0.97,r);
            return vec3f((tube*0.30+ribs*0.07*tube)*(0.35+0.65*r)*body*w.z,body,1.);
        } else if(w.w<1.5) {
            // Fan shell.
            let q2=q+vec2f(0.,0.72); let a=atan2(q2.x,q2.y); let rr=length(q2)/1.55;
            let shape=smoothstep(1.,0.94,rr+0.16*sq(a))*smoothstep(0.98,0.90,abs(a));
            let rib=0.5+0.5*cos(a*30.); let ring=0.5+0.5*cos(rr*34.);
            return vec3f((0.30*sin(min(rr,1.)*2.6)*(1.-0.5*sq(a))+rib*0.05+ring*0.012)*shape*w.z,shape,2.);
        } else {
            // A length of sea lily stem.
            let y=q.y+0.10*sin(q.x*2.6); let l=smoothstep(1.,0.96,abs(q.x));
            let tube=sqrt(max(1.-sq(y/0.135),0.)); let joints=smoothstep(0.,0.25,abs(fract(q.x*9.)-0.5));
            return vec3f(tube*l*(0.10+0.035*joints)*w.z,l*step(0.001,tube),3.);
        }
    }
    return vec3f(0.);
}
fn starAt(p:vec2f)->vec2f { return (p-g.p[3].xy)/g.p[3].z; }
fn relief(p:vec2f,fine:bool)->f32 {
    let m=material(p); let b=bedAt(m);
    let edge=min(b.u,1.-b.u)*b.thick;
    // Soft mud on top; the bump of real stone only arrives with depth.
    let set_=max(smoothstep(23.8,15.5,m.y),step(0.0001,g.p[0].z));
    var z=mix(-0.10,0.26,smoothstep(0.35,0.62,b.hard))*smoothstep(0.,0.10,edge)-0.16*exp(-edge*22.);
    // Cross-bedded, so the grain leans differently in each layer and never reads as timber.
    let slant=(hash(vec2f(b.id,21.))-0.5)*0.55; let cy=m.y+slant*m.x+0.16*(soft3(vec3f(m/3.1,0.9))-0.5);
    let lam=soft3(vec3f(m.x/3.6,cy/1.05,b.id*0.37))-0.5;
    z+=lam*mix(0.035,0.085,set_)*(1.-0.7*smoothstep(0.35,0.62,b.hard));
    z+=(soft3(vec3f(m.x/1.15,cy/0.27,b.id*0.53))-0.5)*0.026*mix(0.35,1.,set_);
    z+=(soft3(vec3f(m/2.6,b.id*0.21))-0.5)*0.24;
    if(m.y>1.6 && m.y<24.) { z=max(z,0.05+0.*z)*step(9.,0.)+z; let f=relic(m); z+=f.x; }
    if(fine) {
        z+=(soft3(vec3f(m/0.62,b.id*0.4))-0.5)*0.044*mix(0.4,1.,set_)+(soft3(vec3f(m/0.15,0.6))-0.5)*0.013;
        let jag=(soft3(vec3f(m.y/1.9,0.3,b.id*0.19))-0.5)*0.75+(soft3(vec3f(m.y/0.42,0.7,b.id*0.23))-0.5)*0.16;
        let j=abs(fract(m.x*0.55+hash(vec2f(b.id,5.))+jag)-0.5)/0.55;
        z-=0.07*exp(-sq(j/0.013))*step(0.45,b.hard);
    }
    let q=starAt(p); let r=length(q);
    if(r<4.) {
        let calm=smoothstep(4.,1.1,r); z=mix(z,-0.02+0.25*(z+0.02),calm);
        if(r<1.2) { let d=starDisc(q); z=mix(-0.012+d.x*0.056,z,smoothstep(0.94,1.12,discReach(q))); }
    }
    if(g.p[0].z>0.) { z-=fissure(p).x*0.16; }
    return z;
}
// White crack: x opening, y closeness for the light around it.
fn fissure(p:vec2f)->vec2f {
    let q=p-g.p[3].xy;
    let zig=(soft3(vec3f(q.x/2.4,0.2,0.7))-0.5)*0.85+(soft3(vec3f(q.x/0.5,0.4,0.1))-0.5)*0.22;
    let main=abs(q.y-0.36-0.20*q.x-zig*0.62);
    let zag=(soft3(vec3f(q.y/2.1,0.8,0.3))-0.5)*1.0+(soft3(vec3f(q.y/0.45,0.6,0.9))-0.5)*0.24;
    let side=abs(q.x+0.62+0.34*q.y-zag*0.6)+step(q.y,0.22)*9.;
    let other=abs(q.x-0.95-0.55*q.y-zag*0.5)+step(0.40,q.y)*9.;
    let run=g.p[0].z*7.4-2.6;
    let reach=smoothstep(run+0.4,run-0.2,q.x);
    let w=0.013+0.022*g.p[0].z+0.030*g.p[0].x*9.*exp(-length(q)*0.06);
    let late=smoothstep(0.62,1.,g.p[0].z);
    let d=min(main,min(side,other)+(1.-late)*3.);
    return vec2f((1.-smoothstep(w*0.45,w,d))*reach,exp(-d*7.)*reach);
}
struct Jet { a:f32, white:f32 }
fn frameLight()->FrameLight { return FrameLight(vec3f(0.),vec3f(0.)); }
fn sky(ro:vec3f,rd:vec3f)->vec3f {
    T=g.eye.w; let j=jitter2(2.);
    let top=g.p[2].w; let day=g.p[1].x; let struck=g.p[0].z>0.;
    let water=vec3f(0.0045,0.034,0.033);
    var col=vec3f(0.); var dist=1e4;
    // Open water over the newest layer.
    let t0=(0.62-ro.z)/rd.z;
    var t=max(t0,0.); var hit=false; var p=ro;
    if(rd.z<0.) {
        for(var i=0;i<64;i+=1) {
            p=ro+rd*t;
            let surface=top+0.10*(soft3(vec3f(p.x/3.,0.5,p.z/3.))-0.5)+0.02*sin(p.x*9.+p.z*3.);
            let above=p.y-surface;
            var d=p.z-relief(p.xy,true);
            if(!struck) { d=max(d,above); if(above>0.) { d=max(above,0.004); } }
            if(d<0.0008*t) { hit=true; break; }
            t+=d*0.52; if(t>40.) { break; }
        }
    }
    let q=starAt(p.xy); let r=length(q);
    if(hit) {
        dist=t; let e=max(0.0011*t,0.0012);
        let z=relief(p.xy,true);
        var n=unit(vec3f(z-relief(p.xy+vec2f(e,0.),true),z-relief(p.xy+vec2f(0.,e),true),e));
        let flat_=!struck && p.y>top-0.10 && p.z<z-0.01;
        if(flat_) { n=vec3f(0.,1.,0.); }
        let m=material(p.xy); let b=bedAt(m);
        let g1=soft3(vec3f(m/0.62,0.4)); let g2=soft3(vec3f(m/0.12,0.2)); let g3=fine3(vec3f(m/0.028,0.7));
        let slant=(hash(vec2f(b.id,21.))-0.5)*0.55;
        let lam=soft3(vec3f(m.x/3.4,(m.y+slant*m.x)/0.80,b.id*0.31));
        var base=bedColour(b.id);
        base=mix(base,bedColour(b.id+3.),smoothstep(0.46,0.74,lam)*mix(0.22,0.50,smoothstep(23.8,15.5,m.y)));
        base*=0.42+0.55*g1+0.55*g2; base*=0.72+0.56*g3;
        // Mud darkens as it turns to stone.
        let depth=sat(1.-m.y/top); base=mix(base,vec3f(0.030,0.032,0.036)*(0.6+0.8*g2),select(smoothstep(0.70,0.99,depth),0.55*smoothstep(0.86,0.99,depth),struck));
        if(m.y>1.6 && m.y<24.) { let f=relic(m); let shell=mix(vec3f(0.60,0.50,0.36),vec3f(0.72,0.66,0.56),g1); base=mix(base,shell*(0.55+0.6*g2),f.y*0.82); }
        var disc=vec2f(0.); var on=0.; if(r<1.3) { disc=starDisc(q); on=1.-smoothstep(0.95,1.05,discReach(q)); }
        base=mix(base,mix(vec3f(0.27,0.235,0.185),vec3f(0.88,0.77,0.59),disc.y)*(0.8+0.35*g2),on);
        // Occlusion: how far this point sits behind its neighbourhood.
        var ring=0.; for(var i=0;i<6;i+=1) { let a=f32(i)*1.0472+j.x; ring+=relief(p.xy+vec2f(cos(a),sin(a))*(0.09+0.02*t),false); }
        let ao=clamp(1.-1.9*max(ring/6.-z,0.)/(0.10+0.012*t),0.14,1.);
        if(!struck) {
            // One slot of light from far above, narrowing.
            let l=unit(vec3f(-0.22-0.15*p.x,1.,0.62));
            var lit=sat(dot(n,l));
            var s=0.03; for(var i=0;i<12;i+=1) { let h=p+l*s; if(h.y>top) { break; } lit=min(lit,sat(1.+(h.z-relief(h.xy,false))/(0.10*s+0.01))); s*=1.38; }
            let slot=exp(-sq((p.x-ro.x*0.6+0.15*sin(p.y*0.3))/g.p[1].y));
            let ripple=0.75+0.5*soft3(vec3f(p.x/2.2,T*0.05,p.y/60.))*smoothstep(12.,24.,p.y);
            let hue=mix(vec3f(0.95,1.,0.92),vec3f(0.80,0.98,0.86),smoothstep(12.,23.5,p.y));
            // The light comes down the cut: what we have left is brighter than what is next.
            let sink=exp((p.y-ro.y-0.35)*0.72);
            let gloss=pow(sat(dot(reflect(rd,n),l)),22.)*0.10;
            col=(base*(lit*slot*ripple*mix(2.7,1.75,smoothstep(17.,23.,p.y))*sink+0.17*ao*(0.5+0.5*n.y+0.35*n.x))+gloss*slot*sink*lit)*hue*day;
            if(flat_) { col*=0.55; }
            // At the bottom, only an edge.
            let rim=unit(vec3f(-0.72,0.68,0.16));
            let side=pow(sat(dot(n,rim)),1.5)+0.10*sat(dot(n,unit(vec3f(0.6,-0.4,0.5))));
            col+=(base*0.9+0.02)*vec3f(0.62,0.80,1.0)*side*(on*0.95+0.05*exp(-r*0.55))*g.p[1].z*0.85;
        } else {
            // The blow lights the rock from inside first. Day arrives with the upheaval.
            let pool=exp(-dot(p.xy-g.p[3].xy-vec2f(0.6,1.2),p.xy-g.p[3].xy-vec2f(0.6,1.2))/sq(0.42*ro.z+0.9));
            let rake=smoothstep(0.30,0.68,soft3(vec3f((p.x*0.8+p.y*0.6)/26.+T*0.012,(p.y*0.8-p.x*0.6)/60.,0.35)));
            let key=g.p[1].w*mix(0.08,1.20,pool*pool)*mix(0.30,1.25,rake); let l=unit(vec3f(-0.70,0.62,0.40));
            var lit=sat(dot(n,l));
            var s=0.04+0.004*t; for(var i=0;i<12;i+=1) { let h=p+l*s; lit=min(lit,sat(1.+(h.z-relief(h.xy,false))/(0.10*s+0.01))); s*=1.42; }
            let f=fissure(p.xy);
            let back=sat(dot(n,unit(vec3f(0.8,-0.35,0.35))));
            col=base*(vec3f(1.0,0.90,0.76)*lit*3.4+vec3f(0.16,0.36,0.42)*(back*0.8+0.22)*ao)*key;
            // Daylight and water force their way through the break.
            col+=(base+0.012)*vec3f(0.80,0.95,1.)*(f.y*(0.35+sat(dot(n,unit(vec3f(0.1,0.8,0.5)))))*7.+0.10*exp(-r*0.4)*g.p[0].z)*g.p[0].w;
            col+=vec3f(0.88,0.97,1.)*f.x*g.p[0].w*9.;
            // Then it is only a wound with water in it.
            let seep=soft3(vec3f(p.xy*1.3-vec2f(0.,T*1.7),T*0.3));
            col=mix(col,vec3f(0.30,0.40,0.42)*(0.25+1.3*seep*seep)*key,f.x*sat(1.-g.p[0].w*3.));
            // Beds are wet as they part.
            col+=vec3f(0.9,0.95,1.)*pow(sat(dot(reflect(rd,n),l)),26.)*0.35*key*ao;
        }
    } else if(!struck) {
        // Looking through water: a glow from above, thick with falling silt.
        let up=sat(rd.y*1.3+0.55); let y=(ro+rd*4.).y-top;
        col=water*(0.35+2.3*up*up)*exp(-sq((ro.x+rd.x*6.+0.5)/5.))*day*1.7+water*0.12;
        dist=1e4;
    }
    // Falling silt in the water, dust and broken stone after the blow.
    if(!struck) {
        var snow=0.;
        for(var i=0;i<6;i+=1) {
            let s=0.55+f32(i)*0.52; if(s>dist) { break; } let h=ro+rd*s; if(h.y<top-0.02) { continue; }
            let c=vec2f(h.x+0.10*sin(h.y*2.+T),h.y+T*(0.30+0.05*f32(i)))/0.13; let id=floor(c); let a=hash(id+f32(i)*13.);
            let o=fract(c)-0.5-(vec2f(hash(id+2.),hash(id+6.))-0.5)*0.7;
            snow+=smoothstep(0.10,0.02,length(o)/(0.35+a))*step(0.74,a)*(0.4+a);
        }
        col+=snow*vec3f(0.16,0.34,0.30)*day*0.42;
        // Haze where the surface of the mud smokes.
        let near=exp(-abs((ro+rd*min(dist,3.)).y-top)*2.2);
        col=mix(col,vec3f(0.035,0.085,0.075)*day,near*0.55*smoothstep(0.25,0.7,soft3(vec3f((ro+rd*2.).xy/1.7,T*0.07))));
    } else {
        var a=0.; var bits=vec3f(0.);
        for(var i=0;i<8;i+=1) {
            let s=dist*(f32(i)+j.x)/8.; let h=ro+rd*s; let k=min(dist,18.)*0.16+0.2;
            a+=sat(soft3(vec3f(h.x/k+T*0.05,h.y/k+T*0.22,h.z/k)*0.32)*2.6-1.15)*0.16;
        }
        for(var i=0;i<5;i+=1) {
            // Chips thrown off the break, falling past the lens.
            let s=dist*(0.16+0.16*f32(i)); let h=ro+rd*s; let k=0.10*s+0.05; let age=T-37.2;
            let c=vec2f(h.x+0.1*f32(i),h.y+age*age*1.2+age*(1.+f32(i)*0.7))/k; let id=floor(c); let q1=hash(id+f32(i)*29.);
            let o=fract(c)-0.5-(vec2f(hash(id+2.),hash(id+6.))-0.5)*0.6; let turn=q1*20.+T*(q1*9.-4.);
            let w=vec2f(o.x*cos(turn)-o.y*sin(turn),o.x*sin(turn)+o.y*cos(turn));
            let stone=1.-smoothstep(0.05,0.075,max(abs(w.x),abs(w.y)*(1.2+q1))/(0.35+q1));
            bits=vec3f(max(bits.x,stone*step(0.80,q1)),0.,0.);
        }
        let key=g.p[1].w;
        col=mix(col,vec3f(0.055,0.050,0.045)*key*(0.6+g.p[0].w),bits.x*0.9*g.p[2].y);
        let jet=jets(ro,rd,dist,j.y);
        col=mix(col,vec3f(0.44,0.42,0.38)*key*0.42,(1.-exp(-a*2.2))*g.p[2].y);
        col=mix(col,vec3f(0.66,0.80,0.82)*(0.35+0.75*key*jet.white),1.-exp(-jet.a));
        col=surge(col,g.p[2].z);
    }
    return murk(col,g.p[3].w);
}
fn jets(ro:vec3f,rd:vec3f,dist:f32,dither:f32)->Jet {
    // Water under pressure bursts out along the break in broad, uneven plumes that
    // tear at the edges, lean, slow down and hang as mist.
    let amount=g.p[2].x; if(amount<0.01) { return Jet(0.,0.); }
    let plane=ro+rd*((0.5-ro.z)/rd.z); let at=plane.xy-g.p[3].xy; var clear=1.; var w=0.;
    for(var k=0;k<6;k+=1) {
        let fk=f32(k); let start_=array<f32,6>(0.02,0.16,0.10,0.34,0.46,0.62)[k];
        let on=smoothstep(start_,start_+0.30,amount); if(on<=0.) { continue; }
        let x=array<f32,6>(-3.6,3.1,-8.2,8.4,0.2,-6.0)[k]; let q=at-vec2f(x,0.22+0.2*x);
        let lean=array<f32,6>(-0.34,0.42,0.16,-0.30,0.10,-0.12)[k]; let d=unit(vec3f(lean,1.,0.)).xy;
        let tall=array<f32,6>(5.6,7.4,4.2,6.0,2.6,3.4)[k]*on; let base=array<f32,6>(0.50,0.75,0.40,0.62,0.95,0.34)[k];
        let along=dot(q,d); if(along<-1.2 || along>tall*1.7) { continue; }
        let warp=(soft3(vec3f(q.x*0.34+fk*0.3,q.y*0.26-T*0.95,T*0.12))-0.5)*(0.5+0.42*max(along,0.));
        let across=dot(q,vec2f(d.y,-d.x))-sign(lean)*0.045*along*along+warp;
        let wide=base+0.17*max(along,0.)+0.022*along*along; let v=across/wide;
        let n1=soft3(vec3f(v*0.42+fk*0.31,(along-T*9.0)/7.0,fk*0.17)); let n2=soft3(vec3f(v*1.25+fk*0.2,(along-T*11.)/3.4,0.5));
        let n3=soft3(vec3f(across*1.1,(along-T*9.5)/1.7,fk*0.4+T*0.2)); let n4=soft3(vec3f(across*3.2,(along-T*11.)/1.1,fk*0.7));
        let torn=n1*0.34+n2*0.28+n3*0.24+n4*0.14; let h=max(along,0.)/tall;
        // Dense where it leaves the rock, ragged and thin where it runs out of push.
        let shape=exp(-v*v*1.25)*smoothstep(-0.55,0.25,along+0.5*(n3-0.5))*smoothstep(1.65,0.15,h+0.9*(0.55-torn));
        let a=smoothstep(0.30,0.80,shape*0.62+torn*0.72-0.10-0.16*h)*shape*mix(0.86,0.46,sat(h));
        clear*=1.-sat(a); w=max(w,a*(0.35+1.1*n4+0.35*n3));
    }
    return Jet(-log(max(clear,0.03)),sat(0.08+w));
}
