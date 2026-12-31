// The thread of the film: one disc from the stem of a sea lily. Five soft petals round a
// small canal, with fine shallow ridges feathering out from each. It grew, so no two petals
// match, the edge wanders and everything is worn. star.rs holds the CPU copy.
// q is in disc radii. One petal points along +y.
fn discRim(a:f32)->f32 {
    return 0.918+0.044*sin(5.*a)+0.017*sin(2.*a+1.1)+0.013*sin(3.*a+4.)+0.007*sin(8.*a+0.6)+0.005*sin(13.*a+2.);
}
// 1 at the edge, whatever the direction.
fn discReach(q:vec2f)->f32 { return length(q)/discRim(atan2(q.y,q.x)); }
// Relief 0..1 and a mask for the petals.
fn starDisc(q:vec2f)->vec2f {
    let turn=array<f32,5>(1.601,2.777,4.129,5.321,6.657);
    let long_=array<f32,5>(1.00,0.93,1.05,0.97,0.91); let fat=array<f32,5>(1.00,1.09,0.93,1.05,0.96);
    var f=9.; var next=9.; var local=vec2f(0.); var which=0.;
    for(var k=0;k<5;k+=1) {
        let d=vec2f(cos(turn[k]),sin(turn[k])); let u=dot(q,d)/long_[k]-0.45; let v=dot(q,vec2f(-d.y,d.x))/fat[k];
        // Egg-shaped: narrow at the canal, round toward the edge.
        let e=vec2f(u/0.335,v/max(0.196+0.27*u,0.05)); let l=length(e);
        if(l<f) { next=f; f=l; local=e; which=f32(k); } else { next=min(next,l); }
    }
    let r=length(q); let a=atan2(q.y,q.x);
    let worn=soft3(vec3f(q*0.42,0.37)); let rough=soft3(vec3f(q*1.15,0.71))-0.5; let pit_=soft3(vec3f(q*3.7,0.13))-0.5;
    let around=atan2(local.y,local.x);
    let ridge=0.5+0.5*cos(around*24.+0.9*sin(around*3.+which*1.7)+0.7*sin(around*5.+which*2.9)+rough*2.2);
    let body=smoothstep(1.12,0.72,f+rough*0.14);
    // A pillow that keeps curving to its crown, so one light always finds five shapes.
    let dome=pow(max(1.-sq(f/1.10),0.),0.72);
    let feather=smoothstep(0.98,1.14,f)*smoothstep(0.20,0.62,worn)*smoothstep(0.24,0.46,r)*smoothstep(0.,0.22,next-f);
    var h=0.33+feather*(ridge-0.45)*0.17-0.11*exp(-sq((f-1.05)/0.10))*smoothstep(0.10,0.30,r)+dome*0.50;
    h+=0.05*exp(-sq((r-0.125)/0.035))-0.52*smoothstep(0.095,0.040,r*(1.+0.13*sin(5.*a)));
    h+=(worn-0.5)*0.15+rough*0.070+pit_*0.034;
    let shoulder=sat((1.-discReach(q))/0.15);
    return vec2f(max(h,0.)*sqrt(shoulder*(2.-shoulder)),body);
}
// Whitewater over the lens. Screen-space, on the film clock, so it carries across the
// cut between the folding rock and the open sea. k is coverage 0..1.
fn surge(col:vec3f,k:f32)->vec3f {
    if(k<=0.) { return col; }
    // Time is spread inside each shutter sample, so fast bubbles streak instead of dotting.
    let t=g.eye.w+(jitter2(8.).x-0.5)*0.0175/g.p[7].y; let q=(seed/g.res.xy-0.5)*vec2f(2.,1.);
    // Soft plumes climb from the bottom of the frame and drain from the top.
    let lean=vec2f(q.x*0.94+q.y*0.34,q.y*0.94-q.x*0.34);
    let a=soft3(vec3f(lean.x*0.46,lean.y*0.34+t*0.80,t*0.10)); let b=soft3(vec3f(q.x*1.15+3.,q.y*0.78+t*1.55,t*0.21));
    let c=soft3(vec3f(lean.x*2.9,lean.y*1.7+t*2.9,t*0.4)); let d=soft3(vec3f(q.x*7.5,q.y*3.6+t*5.2,t*0.7));
    let plume=smoothstep(0.34,0.70,a*0.46+b*0.30+c*0.16+d*0.08);
    // The white is bubbles: eight depths, from a fine mist to ones big enough to see into.
    var white=0.; var gloss=0.;
    for(var i=0;i<8;i+=1) {
        let f=f32(i); let cell=0.0125*pow(1.36,f); let turn=0.35*sin(f*2.4); let speed=1.5+0.45*f;
        let sway=0.030*sin(q.y*7.+t*3.+f*1.7)+0.10*(b-0.5);
        let v=vec2f(q.x+sway+turn*q.y*0.3+f*0.317,q.y+t*speed+f*0.173)/vec2f(cell,cell*1.12);
        let id=floor(v); let r=hash(id+f*19.); if(r>0.30+0.62*plume) { continue; }
        let o=fract(v)-0.5-(vec2f(hash(id+f*7.+2.),hash(id+f*5.+6.))-0.5)*0.46;
        let size=0.16+0.24*hash(id+f*3.+1.); let l=length(o)/size; if(l>1.) { continue; }
        let shell=mix(1.,0.30+0.70*smoothstep(0.45,0.92,l),smoothstep(2.,5.,f));
        white=1.-(1.-white)*(1.-shell*smoothstep(1.,0.78,l)*(0.62-0.045*f));
        gloss+=smoothstep(0.34,0.10,length(o/size+vec2f(0.28,0.34)))*smoothstep(2.,5.,f)*0.5;
    }
    let light=0.42+0.75*smoothstep(0.60,-0.55,q.y)+0.25*exp(-sq((q.x-0.35)/0.6));
    let body=mix(vec3f(0.002,0.026,0.032),vec3f(0.030,0.200,0.205),plume*plume)*light;
    let haze=mix(body,vec3f(0.20,0.50,0.50)*light,plume*plume*0.42);
    let water_=mix(haze,vec3f(0.60,0.86,0.86)*light,white*(0.18+0.72*plume))+vec3f(0.75,0.95,0.95)*gloss*light*0.6;
    let level=k*1.75-(0.5-q.y)*0.72-0.18+(a*0.55+b*0.30+c*0.15-0.5)*1.7;
    // The leading edge breaks into bubbles before the water arrives behind it.
    let cover=max(smoothstep(0.10,0.42,level),white*smoothstep(-0.16,0.12,level));
    return mix(col,water_,cover);
}
// Settling silt over the lens, shared by the burial and the first layer below it.
fn murk(col:vec3f,k:f32)->vec3f {
    if(k<=0.) { return col; }
    let q=(seed/g.res.xy-0.5)*vec2f(2.,1.); let t=g.eye.w;
    let r=vec2f(q.x*0.83-q.y*0.56,q.x*0.56+q.y*0.83);
    let bend=vec2f(soft3(vec3f(r*0.8,t*0.07)),soft3(vec3f(r.yx*0.9+2.,t*0.06)))-0.5;
    let a=soft3(vec3f(r.x*0.62+bend.x*0.5,r.y*0.62+t*0.13+bend.y*0.5,t*0.05))*0.55+soft3(vec3f(r.x*2.1+bend.y,r.y*2.1+t*0.31,t*0.09))*0.30
        +soft3(vec3f(q.x*6.1,q.y*6.1+t*0.8,t*0.1))*0.15;
    var cloud_=vec3f(0.013,0.030,0.025)*(0.15+2.0*a*a*1.6);
    // Grains still falling, close to the glass.
    for(var i=0;i<3;i+=1) {
        let f=f32(i); let cell=0.16-0.035*f; let p=vec2f(q.x+0.03*sin(t*1.3+f),q.y+t*(0.36+0.16*f))/cell; let id=floor(p);
        let o=fract(p)-0.5-(vec2f(hash(id+f*7.+2.),hash(id+f*5.+6.))-0.5)*0.7; let size=0.04+0.09*sq(hash(id+f*3.));
        cloud_+=vec3f(0.060,0.105,0.088)*smoothstep(size,size*0.2,length(o))*step(0.62,hash(id+f*11.));
    }
    return mix(col,cloud_,smoothstep(0.,1.,clamp(k*1.5-0.5*(1.-smoothstep(0.35,0.62,a)),0.,1.)));
}
