//! 27 to 34 s. A workshop. The laptop closes around the chip and a finger redraws the curve.
use crate::{mesh::Mesh, Shot};
use glam::{Quat, Vec3, vec3};
#[path = "studio/geometry.rs"] mod geometry;
#[path = "studio/workshop.rs"] mod workshop;
#[path = "studio/laptop.rs"] mod laptop;
#[path = "studio/hand.rs"] mod hand;
#[path = "studio/board.rs"] mod board;

pub(super) const HINGE: Vec3 = vec3(0.,0.29,-1.04);
pub(super) const SCREEN_WIDTH:f32=3.52;
pub(super) const SCREEN_HEIGHT:f32=1.76;
pub(super) const SCREEN_CENTER:Vec3=vec3(0.,1.03,0.039);
pub(super) const GRAPHITE:Vec3=vec3(0.085,0.102,0.122);
pub(super) const SILVER:Vec3=vec3(0.60,0.65,0.70);
pub(super) const TITANIUM:Vec3=vec3(0.52,0.535,0.52);
pub(super) const INK:Vec3=vec3(0.009,0.013,0.019);

pub(super) fn ease(a:f32,b:f32,t:f32)->f32 {
    let u=((t-a)/(b-a)).clamp(0.,1.);
    // Clamping the input alone is insufficient: f32 cancellation near u=1
    // can push this quintic above 1, making complementary lens fades negative.
    (u*u*u*(u*(u*6.-15.)+10.)).clamp(0.,1.)
}
pub(super) fn lid_rotation(t:f32)->Quat {
    Quat::from_rotation_x((90.-105.*ease(0.95,2.15,t)).to_radians())
}
pub(super) fn drawing(t:f32)->f32 {ease(2.62,3.60,t)}
pub(super) fn arch(u:f32)->f32 {4.*u*(1.-u)*(1.28-0.56*u)*0.135}

pub fn build(m:&mut Mesh) {
    let start=m.verts.len();
    workshop::build(m);
    // Set-only flag lets the workshop emerge behind the exact circuit match.
    for vertex in &mut m.verts[start..] {vertex.tint[3]|=128;}
}
pub fn animate(m:&mut Mesh,t:f32) {
    let t=t.clamp(0.,7.);
    laptop::build(m,t);
    hand::build(m,t);
}

pub fn camera(t:f32)->Shot {
    let t=t.clamp(0.,7.);
    // .72-wide silver cap occupies 21% horizontally, +Z, exactly 55 degrees down.
    let chip=vec3(0.,0.228,-0.20);
    let fov=34.0_f32;
    let start_distance=0.72/(0.21*4.*(fov.to_radians()*0.5).tan());
    let initial=chip+vec3(0.,55_f32.to_radians().sin(),55_f32.to_radians().cos())*start_distance;
    let open=ease(0.08,2.25,t);
    let hero_eye=vec3(0.85,3.1,5.0);
    let hero_aim=vec3(0.,0.88,-0.15);
    let mut eye=initial.lerp(hero_eye,open);
    let mut aim=chip.lerp(hero_aim,open);
    // A restrained orbit settles before the drawing. The full product stays legible.
    let breathe=ease(2.25,3.70,t);
    eye+=vec3(-0.22,-0.10,-0.10)*breathe;
    aim+=vec3(0.,0.045,-0.015)*breathe;
    let enter=ease(4.25,6.85,t);
    let rotation=lid_rotation(7.);
    let screen=HINGE+rotation*SCREEN_CENTER;
    let distance=SCREEN_HEIGHT/(2.*(fov.to_radians()*0.5).tan());
    let destination=screen+rotation*Vec3::Z*distance;
    eye=eye.lerp(destination,enter);
    aim=aim.lerp(screen,enter);
    let lens_fade=(1.-ease(4.25,5.9,t)).clamp(0.,1.);
    Shot {
        eye,aim,fov,bank:0.,blur:0.,focus:eye.distance(aim).clamp(0.004,80.),
        aperture:((0.0035+0.003*open)*lens_fade).clamp(0.,0.0065),
        light:vec3(-0.62,0.62,-0.48).normalize(),
        center:vec3(0.,0.35,-0.20).lerp(vec3(0.,0.8,-0.4),ease(0.12,1.3,t)),
        radius:2.5+5.*ease(0.12,1.3,t),near:0.004,far:80.,
        exposure:1.,bloom:(0.38*lens_fade).clamp(0.,0.38),
    }
}
