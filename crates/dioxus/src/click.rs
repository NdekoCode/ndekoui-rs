use dioxus::prelude::*;

const CLICK_FOCUSED: &str = r#"
const [shiftKey, ctrlKey, altKey, metaKey] = await dioxus.recv();
const target = document.activeElement;
if (target) {
  const init = { bubbles: true, cancelable: true, composed: true, detail: 0, pointerType: "", shiftKey, ctrlKey, altKey, metaKey };
  target.dispatchEvent(new PointerEvent("click", init));
}
"#;

pub(crate) fn click_focused(event: &KeyboardEvent) {
    let modifiers = event.modifiers();
    let pressed = [
        modifiers.shift(),
        modifiers.ctrl(),
        modifiers.alt(),
        modifiers.meta(),
    ];
    let script = document::eval(CLICK_FOCUSED);
    let _ = script.send(pressed);
}
