use web_sys::{EventTarget, KeyboardEvent, MouseEvent, PointerEvent, PointerEventInit};

const CLICK: &str = "click";
const NO_POINTER: &str = "";
const MOUSE_POINTER: &str = "mouse";
const KEYBOARD_DETAIL: i32 = 0;
const MOUSE_DETAIL: i32 = 1;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Modifiers {
    shift: bool,
    ctrl: bool,
    alt: bool,
    meta: bool,
}

impl Modifiers {
    pub(crate) fn of_key(event: &KeyboardEvent) -> Self {
        Self {
            shift: event.shift_key(),
            ctrl: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        }
    }

    pub(crate) fn of_mouse(event: &MouseEvent) -> Self {
        Self {
            shift: event.shift_key(),
            ctrl: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        }
    }
}

pub(crate) fn click_with_modifiers(target: &EventTarget, modifiers: Modifiers) {
    dispatch_click(target, modifiers, KEYBOARD_DETAIL, NO_POINTER);
}

#[allow(dead_code)]
pub(crate) fn click_as_mouse(target: &EventTarget, modifiers: Modifiers) {
    dispatch_click(target, modifiers, MOUSE_DETAIL, MOUSE_POINTER);
}

fn dispatch_click(target: &EventTarget, modifiers: Modifiers, detail: i32, pointer_type: &str) {
    let init = PointerEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_composed(true);
    init.set_detail(detail);
    init.set_pointer_type(pointer_type);
    init.set_shift_key(modifiers.shift);
    init.set_ctrl_key(modifiers.ctrl);
    init.set_alt_key(modifiers.alt);
    init.set_meta_key(modifiers.meta);
    let Ok(click) = PointerEvent::new_with_event_init_dict(CLICK, &init) else {
        return;
    };
    let _ = target.dispatch_event(&click);
}
