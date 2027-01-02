use ndekoui_gpui::prelude::*;

fn pressed_shape_look() -> Look {
    Look::new().scale(0.95)
}

pub fn pressed_shape_of(is_pressed: bool) -> Look {
    if is_pressed {
        return pressed_shape_look();
    }
    Look::new()
}
