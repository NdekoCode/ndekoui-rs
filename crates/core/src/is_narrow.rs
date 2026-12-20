pub fn pixels_of(rem: f64, root_font_size: f64) -> f64 {
    rem * root_font_size
}

pub fn is_narrow_at(width: f64, breakpoint_rem: f64, root_font_size: f64) -> bool {
    let breakpoint = pixels_of(breakpoint_rem, root_font_size);
    width < breakpoint
}
