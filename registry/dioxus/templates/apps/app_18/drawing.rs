use std::f64::consts::PI;

pub const HOLES: [f64; 3] = [160.0, 100.0, 220.0];

pub fn progress_of(position: f64, duration: f64) -> f64 {
    if duration <= 0.0 {
        return 0.0;
    }
    (position / duration).clamp(0.0, 1.0)
}

pub fn page_turn_of(progress: f64) -> String {
    let width = (PI * progress).cos();
    format!("transform:scaleX({width:.3});transform-origin:160px 90px")
}

pub fn awl_of(progress: f64) -> String {
    let step = (progress * 3.0).min(2.999);
    let hole = HOLES[step as usize];
    let depth = (step.fract() * PI).sin() * 34.0;
    format!("transform:translate({hole:.1}px,{depth:.1}px)")
}

pub fn has_hole(progress: f64, index: usize) -> bool {
    progress * 3.0 > index as f64 + 0.5
}

pub fn thread_of(progress: f64) -> String {
    let left = 1.0 - progress;
    format!("stroke-dasharray:1;stroke-dashoffset:{left:.3}")
}

pub fn board_of(progress: f64) -> String {
    let drop = (progress * 1.6).min(1.0) * 44.0;
    format!("transform:translateY({drop:.1}px)")
}

pub fn pages_of(progress: f64) -> String {
    let squeeze = (progress * 1.6 - 1.0).clamp(0.0, 0.6);
    let height = 1.0 - squeeze * 0.3;
    format!("transform:scaleY({height:.3});transform-origin:160px 150px")
}
