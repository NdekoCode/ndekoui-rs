//! How a drawn object shows a demonstration's press.

/// A drawn object a demonstration presses, a folder or a pass, has no fill
/// to darken: the press shows as scale alone, and deeper than under a
/// finger, so it reads from across the page.
const PRESSED_SHAPE: &str = "scale-[0.95]";

/// The classes of a drawn object held down, or none.
pub fn pressed_shape_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_SHAPE;
    }
    ""
}
