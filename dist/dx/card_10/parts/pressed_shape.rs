const PRESSED_SHAPE: &str = "scale-[0.95]";

pub fn pressed_shape_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_SHAPE;
    }
    ""
}
