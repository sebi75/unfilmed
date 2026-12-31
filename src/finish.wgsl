// The film finish: bloom, halation, highlight rolloff, grain. Input is the averaged linear frame.
// Thin-lens depth of field happens in geometry sampling, never depth-edge blur.
@group(0) @binding(1) var sunMap:texture_depth_2d;
@group(0) @binding(2) var pcf:sampler_comparison;
@group(0) @binding(3) var hdr:texture_2d<f32>;
@group(0) @binding(4) var lin:sampler;
struct Quad { @builtin(position) pos:vec4f, @location(0) uv:vec2f }
@vertex fn screen(@builtin(vertex_index) i:u32)->Quad {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return Quad(vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.),uv);
}
fn finish_hash(p:vec2f)->f32 {
    var q=fract(p.xyx*vec3f(0.1031,0.11369,0.13787));
    q+=dot(q,q.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}
fn luma(c:vec3f)->f32 {
    return dot(c,vec3f(0.2126,0.7152,0.0722));
}

// Four bilinear footprints soften the transitions between mip texels. Size
// the diffusion in fractions of frame height so it survives the inline encode.
fn diffusion(uv:vec2f,radius:f32)->vec4f {
    let pixels=max(1.,radius*g.res.y/960.);
    let lod=log2(pixels);
    let d=0.49*pixels/g.res.xy;
    return 0.25*(textureSampleLevel(hdr,lin,uv+d,lod)
                +textureSampleLevel(hdr,lin,uv-d,lod)
                +textureSampleLevel(hdr,lin,uv+vec2f(d.x,-d.y),lod)
                +textureSampleLevel(hdr,lin,uv+vec2f(-d.x,d.y),lod));
}

fn bleed(light:vec3f,localY:f32)->vec3f {
    // Let a bright neighbour illuminate darker detail. Suppress uniform fields
    // and bound the spread from very hot metal, sun and laser reflections.
    let y=luma(light);
    let spill=max(y-0.86*localY,0.)/max(y,0.0001);
    let response=0.18+0.82*smoothstep(0.045,0.72,y);
    return light*(spill*response/(1.+0.14*y));
}

// Alpha carries only the bright energy extracted at full resolution in resolve.
// Keep the emitter's hue with a small cool reflection from the optical coating.
fn lensTap(uv:vec2f,lod:f32)->vec3f {
    let s=textureSampleLevel(hdr,lin,uv,lod);
    let chroma=s.rgb/max(max(s.r,s.g),max(s.b,0.0001));
    let inside=select(0.,1.,uv.x>=0. && uv.x<=1.);
    return mix(vec3f(0.76,0.89,1.),chroma,0.52)*(s.a*inside);
}
fn horizontalGlow(uv:vec2f)->vec3f {
    var line=vec3f(0.);
    for(var i=0;i<12;i+=1) {
        // Overlapping footprints widen gently toward the end of the streak.
        let u=f32(i)+0.5;
        let radius=u*(1.85+0.31*u);
        let lod=log2(max(1.,(1.85+0.62*u)*g.res.y/960.));
        let offset=vec2f(radius*g.res.y/(960.*g.res.x),0.);
        let pair=lensTap(uv-offset,lod)+lensTap(uv+offset,lod);
        line+=pair*(0.0026*exp2(-0.082*radius));
    }
    return line;
}

fn shoulder(value:vec3f)->vec3f {
    // Reduce the neutral subtraction at the toe. Keep separation in the first
    // few stops and a trace of blue in the deepest shadows, below mid-grey.
    let low=min(value.r,min(value.g,value.b));
    let toe=select(0.04,low-6.25*low*low,low<0.08);
    let shade=1.-smoothstep(0.,0.085,max(value.r,max(value.g,value.b)));
    var c=value-vec3f(toe)*(1.-0.24*shade);
    c+=shade*vec3f(0.00027,0.00051,0.00094);
    // Compress by the brightest channel with a continuous unit slope at onset.
    // Keep saturated sails, copper and wafer colours until the high shoulder.
    let peak=max(c.r,max(c.g,c.b));
    let onset=0.68;
    if(peak<=onset) { return c; }
    let headroom=1.-onset;
    let compressed=1.-headroom*headroom/(peak+headroom-onset);
    let whiten=1.-1./(1.+0.135*(peak-compressed));
    return mix(c*(compressed/peak),vec3f(compressed),whiten);
}

fn finishColor(a:Quad)->vec3f {
    // Retain the full-resolution shutter integration as the sharp image.
    var c=max(textureLoad(hdr,vec2i(a.pos.xy),0).rgb,vec3f(0.));
    let y=luma(c);
    let closeLight=diffusion(a.uv,3.);
    let middleLight=diffusion(a.uv,9.);
    let wideLight=diffusion(a.uv,27.);
    let farLight=diffusion(a.uv,72.);
    let bloom=bleed(closeLight.rgb,y)*0.034+bleed(middleLight.rgb,y)*0.025
             +bleed(wideLight.rgb,y)*0.015+bleed(farLight.rgb,y)*0.007;
    let halation=vec3f(1.,0.40,0.16)*(0.008*closeLight.a+0.010*middleLight.a
                                      +0.005*wideLight.a);
    c+=(bloom+halation+horizontalGlow(a.uv))*g.lens.w;
    let d=(a.uv-0.5)*vec2f(1.,0.82);
    c*=1.-0.13*pow(clamp(dot(d,d)*2.,0.,1.),1.5);
    c=shoulder(c);
    // Stable within a frame, newly seeded each local frame. Fine achromatic grain.
    let grain=finish_hash(a.pos.xy+vec2f(g.res.z*37.17,g.res.z*113.13))
        -finish_hash(a.pos.yx+vec2f(71.3+g.res.z*19.7,8.2));
    let lum=luma(c);
    c+=vec3f(grain*0.0032*sqrt(max(lum*(1.-lum),0.0001)));
    return clamp(c,vec3f(0.),vec3f(1.));
}
@fragment fn compose(a:Quad)->@location(0) vec4f {
    return vec4f(finishColor(a),1.);
}
