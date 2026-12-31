use crate::mesh::Mesh;
use glam::{Quat, Vec3, vec3};
use super::{geometry::*, ease, lid_rotation, GRAPHITE, SILVER, TITANIUM, INK, HINGE, SCREEN_CENTER, SCREEN_WIDTH, SCREEN_HEIGHT};

fn legend(m:&mut Mesh,p:Vec3,ch:char) {
    // Small physical inset legends. Only the keycaps carry characters.
    let bits:[u8;5]=match ch {
        'A'=>[14,17,31,17,17], 'B'=>[30,17,30,17,30], 'C'=>[15,16,16,16,15],
        'D'=>[30,17,17,17,30], 'E'=>[31,16,30,16,31], 'F'=>[31,16,30,16,16],
        'G'=>[15,16,19,17,15], 'H'=>[17,17,31,17,17], 'I'=>[31,4,4,4,31],
        'J'=>[7,2,2,18,12], 'K'=>[17,18,28,18,17], 'L'=>[16,16,16,16,31],
        'M'=>[17,27,21,17,17], 'N'=>[17,25,21,19,17], 'O'=>[14,17,17,17,14],
        'P'=>[30,17,30,16,16], 'Q'=>[14,17,21,18,13], 'R'=>[30,17,30,18,17],
        'S'=>[15,16,14,1,30], 'T'=>[31,4,4,4,4], 'U'=>[17,17,17,17,14],
        'V'=>[17,17,17,10,4], 'W'=>[17,17,21,27,17], 'X'=>[17,10,4,10,17],
        'Y'=>[17,10,4,4,4], 'Z'=>[31,2,4,8,31], '0'=>[14,19,21,25,14],
        '1'=>[4,12,4,4,14], '2'=>[14,17,2,4,31], '3'=>[30,1,14,1,30],
        '4'=>[18,18,31,2,2], '5'=>[31,16,30,1,30], '6'=>[14,16,30,17,14],
        '7'=>[31,1,2,4,4], '8'=>[14,17,14,17,14], '9'=>[14,17,15,1,14],
        '+'=>[0,4,31,4,0], '-'=>[0,0,31,0,0], '/'=>[1,2,4,8,16], '*'=>[0,10,4,10,0],
        '<'=>[2,4,8,4,2], '>'=>[8,4,2,4,8], '^'=>[0,4,10,17,0],
        'v'=>[0,17,10,4,0], '='=>[0,31,0,31,0],
        _=>return,
    };
    let cell=0.0072;
    for (r,bits) in bits.into_iter().enumerate() { for c in 0..5 {
        if bits & (1 << (4-c)) != 0 {
            let a=p+vec3((c as f32-2.5)*cell,0.,(r as f32-2.5)*cell);
            quad(m,[a,a+Vec3::X*cell,a+vec3(cell,0.,cell),a+Vec3::Z*cell],Vec3::Y,
                vec3(0.88,0.94,1.0),11);
        }
    }}
}

pub fn build(m:&mut Mesh,t:f32) {
    super::board::build(m);
    // Keep the first seated-chip frames free of offscreen assembly shadows.
    if t<0.12 {return;}
    // Separate left/right machined case halves join laterally below the board.
    for side in [-1.,1.] {
        let join=ease(0.17+0.08*(side+1.),0.86+0.06*(side+1.),t);
        let shift=side*5.8*(1.-join);
        // Thin internal tray; its two halves disappear behind a continuous skirt.
        slab(m,vec3(side*0.92+shift,0.071,0.),vec3(1.84,0.030,2.18),0.06,0.008,TITANIUM,18);
        for z in [-0.86,0.86] {
            slab(m,vec3(side*1.45+shift,0.028,z),vec3(0.27,0.056,0.16),0.06,0.006,INK,3);
        }
    }
    let deck_shift=vec3(4.8*(1.-ease(0.70,1.22,t)),0.45*(1.-ease(0.70,1.22,t)),0.);
    let deck=m.verts.len();
    // Hollow chassis: the plate clears the seated processor instead of sweeping
    // a solid block through it. Separate sidewalls meet the lower tray.
    slab(m,vec3(0.,0.285,0.),vec3(3.8,0.030,2.30),0.08,0.008,TITANIUM,18);
    rim(m,vec3(0.,0.1745,0.),vec3(3.8,0.235,2.30),0.08,0.052,TITANIUM,18);
    // Ports travel with their continuous sidewall, never detached from the case.
    for side in [-1.,1.] {for z in [-0.70,-0.44,-0.15] {
        slab(m,vec3(side*1.900,0.123,z),vec3(0.008,0.030,0.16),0.003,0.002,INK,3);
    }}
    slab(m,vec3(0.,0.301,-0.38),vec3(3.35,0.010,1.18),0.045,0.003,INK,3);
    // Trackpad border is a narrow silver chamfer around a dark glass surface.
    slab(m,vec3(0.,0.302,0.68),vec3(1.52,0.010,0.66),0.055,0.004,SILVER*0.32,2);
    slab(m,vec3(0.,0.308,0.68),vec3(1.502,0.007,0.642),0.047,0.003,vec3(0.26,0.28,0.29),5);
    // Front thumb recess, screw heads, speaker perforations and side seam.
    // No full-width front seam or centered notch cutting the continuous face.
    for x in [-1.78,1.78] {for i in 0..48 {
        let z=-0.87+i as f32*0.022;
        for dx in [-0.022,0.,0.022] {
            tube(m,vec3(x+dx,0.3005,z),vec3(x+dx,0.302,z),0.0037,INK,3,5);
        }
    }}
    for x in [-1.68,1.68] {for z in [-0.98,0.98] {screw(m,vec3(x,0.301,z),0.012);}}
    transform(m,deck,Vec3::ZERO,Quat::IDENTITY,deck_shift);

    // 103 independent keycaps. A deterministic diagonal wave seats every key;
    // each cap spins around its own center, never by the whole keyboard pivot.
    let rows=["123456789012  /-* ","1234567890-+  789/ "," QWERTYUIOP   456* "," ASDFGHJKL    123- ","  ZXCVBNM       0+ "," ^<=      =>  <v> "];
    for row in 0..6 {for col in 0..18 {
        if row==5 && (5..10).contains(&col) {continue;}
        let wide=row==5 && col==4;
        let x=-1.53+col as f32*0.18+if wide {0.45} else {0.};
        let z=-0.85+row as f32*0.184;
        let p=vec3(x,0.331,z);
        let phase=row as f32*0.027+col as f32*0.012;
        if t<0.70+phase*0.25 {continue;}
        let settled=ease(0.86+phase,1.42+phase,t);
        let rem=1.-settled;
        // Lateral fan-in keeps airborne keys clear of the central processor.
        let side=if col<9 {-1.} else {1.};
        let offset=vec3(side*(1.9+row as f32*0.12),1.0+(col%3) as f32*0.12,0.35)*rem;
        let start=m.verts.len();
        let width=if wide {1.058} else {0.158};
        slab(m,p-Vec3::Y*0.018,vec3(width+0.004,0.006,0.157),0.020,0.002,
            vec3(0.15,0.19,0.24)*settled,19);
        slab(m,p,vec3(width,0.043,0.153),0.019,0.008,vec3(0.013,0.016,0.022),13);
        let ch=rows[row].chars().nth(col).unwrap_or(' ');
        legend(m,p+vec3(-0.020,0.0225,0.012),ch);
        let turn=Quat::from_rotation_z(side*rem*0.65)*Quat::from_rotation_x(rem*(0.4+row as f32*0.04));
        transform(m,start,p,turn,offset);
    }}

    // The complete lid arrives on its hinge, then opens to 105 degrees.
    let lid_start=m.verts.len();
    let panel=m.verts.len();
    slab(m,Vec3::ZERO,vec3(3.8,0.065,2.06),0.085,0.012,GRAPHITE,2);
    transform(m,panel,Vec3::ZERO,Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),vec3(0.,1.03,0.));
    let gasket=m.verts.len();
    slab(m,Vec3::ZERO,vec3(3.67,0.008,1.94),0.058,0.002,INK,3);
    // Previous gasket front was z=.039, EXACTLY coplanar with the display.
    // Give it real depth clearance to eliminate dark/orange z-fighting bands.
    transform(m,gasket,Vec3::ZERO,Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),vec3(0.,1.03,0.030));
    // Overscan is compensated in shader UVs; the arch never changes position/size.
    let overscan=1.+0.035*ease(6.25,6.85,t);
    let half=vec3(SCREEN_WIDTH*0.5,SCREEN_HEIGHT*0.5,0.)*overscan;
    quad(m,[SCREEN_CENTER+vec3(-half.x,half.y,0.),SCREEN_CENTER+half,
        SCREEN_CENTER+vec3(half.x,-half.y,0.),SCREEN_CENTER-half],Vec3::Z,Vec3::ONE,14);
    // No camera notch, badge, brand or title. One discreet hinge barrel at each end.
    for x in [-1.38,1.38] {
        tube(m,vec3(x-0.20,0.,0.),vec3(x+0.20,0.,0.),0.058,GRAPHITE,2,24);
    }
    let arrival=1.-ease(0.65,1.23,t);
    transform(m,lid_start,Vec3::ZERO,lid_rotation(t),HINGE+vec3(0.,0.12,-4.6)*arrival);
}
