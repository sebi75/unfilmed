//! The instrument on screen: letters and graphs built as geometry and fixed to the camera.
//! Coordinates are fractions of the frame, Y from the top.
use crate::mesh::Mesh;
use glam::{Quat, Vec3, vec3};
use super::{geometry::quad, iteration, smooth};

struct Canvas<'a> {
    m: &'a mut Mesh, eye: Vec3, forward: Vec3, right: Vec3, up: Vec3,
    width: f32, height: f32, opacity: f32, retreat: f32,
}
impl Canvas<'_> {
    fn point(&self, x: f32, y: f32) -> Vec3 {
        self.eye+self.forward*1.0+self.right*((x-0.5)*self.width)
            +self.up*((0.5-y-self.retreat)*self.height)
    }
    fn rect(&mut self, x:f32,y:f32,w:f32,h:f32,color:Vec3,mat:u8) {
        let p=[self.point(x,y),self.point(x+w,y),self.point(x+w,y+h),self.point(x,y+h)];
        quad(self.m,p,-self.forward,color*self.opacity,mat);
    }
    fn line(&mut self, a:[f32;2], b:[f32;2], thickness:f32, color:Vec3) {
        let pa=self.point(a[0],a[1]); let pb=self.point(b[0],b[1]);
        let direction=pb-pa;
        if direction.length_squared()<1e-12 { return; }
        let side=direction.cross(self.forward).normalize()*self.height*thickness*0.5;
        quad(self.m,[pa-side,pb-side,pb+side,pa+side],-self.forward,color*self.opacity,21);
    }
    fn triangle(&mut self,a:[f32;2],b:[f32;2],c:[f32;2],color:Vec3) {
        let p=[self.point(a[0],a[1]),self.point(b[0],b[1]),self.point(c[0],c[1]),self.point(c[0],c[1])];
        quad(self.m,p,-self.forward,color*self.opacity,21);
    }
    fn ring(&mut self,x:f32,y:f32,r:f32,color:Vec3) {
        for i in 0..24 {
            let a=i as f32/24.*std::f32::consts::TAU;
            let b=(i+1) as f32/24.*std::f32::consts::TAU;
            self.line([x+a.cos()*r*0.5,y+a.sin()*r],
                [x+b.cos()*r*0.5,y+b.sin()*r],0.0018,color);
        }
    }
    fn text(&mut self, label:&str, x:f32,y:f32,height:f32,color:Vec3) {
        // Five columns by seven rows; pixel cells are square in a 2:1 frame.
        let dy=height/7.; let dx=dy*0.5;
        for (i,ch) in label.chars().enumerate() {
            for (j,row) in glyph(ch).into_iter().enumerate() {
                for col in 0..5 {
                    if row&(1<<(4-col))!=0 {
                        self.rect(x+(i*6+col) as f32*dx,y+j as f32*dy,dx*0.88,dy*0.88,color,21);
                    }
                }
            }
        }
    }
}

fn glyph(c:char)->[u8;7] {
    match c {
        'A'=>[14,17,17,31,17,17,17], 'B'=>[30,17,17,30,17,17,30],
        'C'=>[14,17,16,16,16,17,14], 'D'=>[30,17,17,17,17,17,30],
        'E'=>[31,16,16,30,16,16,31], 'F'=>[31,16,16,30,16,16,16],
        'G'=>[14,17,16,23,17,17,15], 'H'=>[17,17,17,31,17,17,17],
        'I'=>[14,4,4,4,4,4,14], 'J'=>[7,2,2,2,18,18,12],
        'K'=>[17,18,20,24,20,18,17], 'L'=>[16,16,16,16,16,16,31],
        'M'=>[17,27,21,21,17,17,17], 'N'=>[17,25,21,21,19,17,17],
        'O'=>[14,17,17,17,17,17,14], 'P'=>[30,17,17,30,16,16,16],
        'Q'=>[14,17,17,17,21,18,13], 'R'=>[30,17,17,30,20,18,17],
        'S'=>[15,16,16,14,1,1,30], 'T'=>[31,4,4,4,4,4,4],
        'U'=>[17,17,17,17,17,17,14], 'V'=>[17,17,17,17,17,10,4],
        'W'=>[17,17,17,21,21,21,10], 'X'=>[17,17,10,4,10,17,17],
        'Y'=>[17,17,10,4,4,4,4], 'Z'=>[31,1,2,4,8,16,31],
        '0'=>[14,17,19,21,25,17,14], '1'=>[4,12,4,4,4,4,14],
        '2'=>[14,17,1,2,4,8,31], '3'=>[30,1,1,14,1,1,30],
        '4'=>[2,6,10,18,31,2,2], '5'=>[31,16,16,30,1,1,30],
        '6'=>[14,16,16,30,17,17,14], '7'=>[31,1,2,4,8,8,8],
        '8'=>[14,17,17,14,17,17,14], '9'=>[14,17,17,15,1,1,14],
        '/'=>[1,1,2,4,8,16,16], '-'=>[0,0,0,31,0,0,0],
        '.'=>[0,0,0,0,0,12,12], ':'=>[0,12,12,0,12,12,0],
        '<'=>[1,2,4,8,4,2,1], '+'=>[0,4,4,31,4,4,0], _=>[0;7],
    }
}

// Inertia, not one bounce per profile. Three continuous failed attempts culminate
// in the brief winning profile, overshoot/slam, then the deliberate held lift.
fn trial_lift(t:f32)->f32 {
    let pulse=|a:f32,b:f32,c:f32,d:f32| smooth(a,b,t)*(1.-smooth(c,d,t));
    0.43*pulse(3.12,3.67,3.83,4.08)
        +0.68*pulse(4.45,5.12,5.31,5.59)
        +pulse(6.18,7.20,7.54,7.88)
        +smooth(9.65,10.22,t)
}

pub(super) fn animate(m:&mut Mesh,t:f32) {
    if !(2.15..12.05).contains(&t) { return; }
    let shot=super::camera(t);
    let forward=(shot.aim-shot.eye).normalize();
    let reference=Quat::from_axis_angle(forward,shot.bank)*Vec3::Y;
    let right=forward.cross(reference).normalize();
    let up=right.cross(forward).normalize();
    let height=2.*(shot.fov.to_radians()*0.5).tan();
    let fade=smooth(2.15,2.65,t)*(1.-smooth(11.05,12.05,t));
    let mut c=Canvas{m,eye:shot.eye,forward,right,up,width:height*2.,height,
        opacity:fade,retreat:smooth(11.05,12.05,t)*0.12};
    let white=vec3(0.58,0.73,0.82);
    let dim=vec3(0.035,0.075,0.10);
    let cyan=vec3(0.01,0.49,0.67);
    let orange=vec3(1.0,0.20,0.006);
    let carbon=vec3(0.017,0.026,0.035);
    // sample_time() stays inside its integer frame. The displayed label is
    // selected ONCE at that frame's midpoint, independent of shutter sample.
    // Physical curve, hull, sail and camera continue at continuous local time.
    let label_t=((t*24.).floor()+0.5)/24.;
    let iter=iteration(label_t);
    // Both sightings of PROFILE 11 use the same frame, including
    // global frames 988..997 before the overshoot to PROFILE 12.
    let lifted=iter==10;
    let turquoise=vec3(0.025,1.0,0.82);
    let trim=if lifted {turquoise}else{orange};
    let sail=if lifted {vec3(0.008,0.31,0.26)}else{carbon};
    let current=trial_lift(t);
    c.text(&format!("PROFILE {:02}",iter+1),0.055,0.074,0.037,white);
    if (8.0..9.65).contains(&label_t) {
        c.text("PAUSED",0.055,0.128,0.027,orange*0.8);
    }

    // Unlabelled handles remain anchored to the physical upper edge.
    let trial=|i:f32| if i>10.5 {-0.085} else if i>9.5 {0.} else {0.060*(i*2.17+0.2).sin()};
    let q=((t-3.).max(0.)*2.4).min(11.999);
    let i=q.floor();
    let before=if i<0.5 {0.} else {trial(i-1.)};
    let delta=if t<3. {0.} else if t>=9.65 {-0.085*(1.-smooth(9.65,9.79,t))}
        else {before+(trial(i)-before)*smooth(0.,0.23,q.fract())};
    for (j,u) in [0.19_f32,0.48,0.79].into_iter().enumerate() {
        let arch=4.*u*(1.-u)*(1.28-0.56*u)*0.135*1.5;
        let point=vec3(-0.75+1.5*u,-2.36+arch+(std::f32::consts::PI*u).sin()*delta,2.515);
        let rel=point-shot.eye;
        let depth=rel.dot(forward).max(0.01);
        let x=0.5+rel.dot(right)/(depth*height*2.);
        let y=0.5-rel.dot(up)/(depth*height);
        c.ring(x,y,0.006,if j==1{orange}else{cyan*0.7});
    }

    // One small, floating instrument: no panel blocks, headings, units or footer.
    // The shader dims the fluid behind these marks with a soft spatial vignette.
    let graph=[0.065,0.865,0.24,0.075];
    c.line([graph[0],graph[1]],[graph[0]+graph[2],graph[1]],0.0008,dim);
    c.line([graph[0],graph[1]-graph[3]],[graph[0]+graph[2],graph[1]-graph[3]],0.0007,dim*0.5);
    for j in 0..12 {
        let x=graph[0]+j as f32/11.*graph[2];
        c.line([x,graph[1]+0.012],[x,graph[1]+0.017],0.001,
            if j==iter {orange}else{dim});
    }
    let end=t.max(3.01);
    for j in 0..100 {
        let a=j as f32/100.; let b=(j+1) as f32/100.;
        c.line([graph[0]+graph[2]*a,graph[1]-trial_lift(3.+a*(end-3.))*graph[3]],
            [graph[0]+graph[2]*b,graph[1]-trial_lift(3.+b*(end-3.))*graph[3]],
            0.0014,cyan*0.65);
    }
    c.ring(graph[0]+graph[2],graph[1]-current*graph[3],0.004,cyan);

    // All contacts share a single rigid pitch/lift transform.
    let hy=0.896-current*0.075;
    let speed=(trial_lift(t+0.006)-trial_lift(t-0.006))/0.012;
    let pitch=(speed*0.008).clamp(-0.055,0.030);
    let boat=|x:f32,y:f32| [0.817+x*pitch.cos()-y*0.5*pitch.sin(),
        hy+x*2.*pitch.sin()+y*pitch.cos()];
    let bow=boat(-0.076,0.);
    let stern=boat(0.077,0.);
    c.triangle(bow,stern,boat(0.064,0.014),carbon*1.5);
    c.triangle(bow,boat(0.064,0.014),boat(-0.053,0.015),carbon*1.5);
    c.line(bow,stern,0.0024,trim);
    c.line(boat(-0.053,0.015),boat(0.064,0.014),0.0015,trim*0.85);
    if lifted {
        c.line(bow,boat(-0.053,0.015),0.002,turquoise);
        c.line(boat(0.064,0.014),stern,0.002,turquoise);
        // Let the last third of a second of hull height trail off the stern.
        let mut prev=stern;
        for j in 1..=16 {
            let u=j as f32/16.;
            let drop=(current-trial_lift(t-u*0.33))*0.075;
            let next=[stern[0]+0.052*u,stern[1]+drop+0.009*u*u];
            c.line(prev,next,0.0036*(1.-0.8*u),turquoise*(1.-0.85*u));
            prev=next;
        }
    }
    let mast_base=boat(-0.019,-0.002);
    let mast_top=boat(-0.012,-0.235);
    c.line(mast_base,mast_top,0.0018,white*0.65);
    let main_top=boat(-0.009,-0.229);
    let main_root=boat(-0.015,-0.013);
    let leech_top=boat(0.012,-0.195);
    let leech=boat(0.065,-0.026);
    c.triangle(main_top,main_root,leech_top,sail);
    c.triangle(main_root,leech,leech_top,sail);
    c.line(main_top,main_root,0.0045,trim);
    c.line(main_top,leech_top,0.0035,trim);
    c.line(leech_top,leech,0.0035,trim);
    c.line(main_root,leech,0.0015,trim*0.7);
    c.line(boat(-0.008,-0.145),boat(0.032,-0.129),0.0008,white*0.22);
    c.line(boat(-0.010,-0.076),boat(0.050,-0.064),0.0008,white*0.22);
    let jib_top=boat(-0.018,-0.176);
    let jib_bow=boat(-0.074,-0.006);
    let jib_root=boat(-0.025,-0.014);
    c.triangle(jib_top,jib_bow,jib_root,sail*1.15);
    c.line(jib_top,jib_bow,0.0022,trim*0.8);
    c.line(jib_top,jib_root,0.0012,white*0.4);
    c.line(boat(0.,0.012),boat(0.,0.088),0.0023,trim);
    c.line(boat(-0.020,0.088),boat(0.022,0.088),0.003,trim);
    c.line(boat(0.073,0.005),boat(0.073,0.039),0.0015,white*0.6);
    let head=boat(0.049,-0.018);
    c.ring(head[0],head[1],0.005,white*0.7);
    c.line(boat(0.049,-0.012),boat(0.061,-0.001),0.0025,white*0.65);
    c.line(boat(0.049,-0.010),boat(0.031,-0.005),0.0013,white*0.6);
    // Fixed sea and timed contact splashes make rise/slam readable without text.
    for j in 0..64 {
        let x0=0.687+j as f32*0.0041; let x1=x0+0.0041;
        let wave=|x:f32| 0.915+((x-t*0.025)*130.).sin()*0.001;
        c.line([x0,wave(x0)],[x1,wave(x1)],if lifted{0.0022}else{0.0012},
            if lifted{turquoise}else{orange*0.45});
    }
    for impact in [4.02_f32,5.53,7.82] {
        let age=t-impact;
        if (0.0..0.36).contains(&age) {
            for j in 0..6 {
                let f=j as f32/5.;
                let x=0.744+age*(0.045+f*0.13);
                let y=0.914-age*(0.20+f*0.14)+age*age*0.75;
                c.line([x,y],[x+0.003,y-0.005],0.0014,cyan*(1.-age/0.36));
            }
        }
    }
    c.text(if lifted {"LIFT"}else{"STALL"},0.861,0.581,0.040,
        if lifted{vec3(0.035,1.,1.)}else{orange});
}
