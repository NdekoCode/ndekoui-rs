use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const KBD: &str = "keycap-3d text-muted-foreground pointer-events-none inline-flex h-5 min-w-5 items-center justify-center gap-1 rounded-[5px] px-1 font-sans text-[11px] font-medium tabular-nums select-none [&_svg:not([class*='size-'])]:size-3";

const KBD_GROUP: &str = "inline-flex items-center gap-1";

/// A key cap for shortcuts. Its other attributes reach the `<kbd>` through
/// `attributes`.
#[component]
pub fn Kbd(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[KBD, &caller_classes]);

    rsx! {
        kbd { "data-slot": "kbd", class: classes, ..attributes, {children} }
    }
}

/// Key caps side by side, such as ⌘ and K.
#[component]
pub fn KbdGroup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[KBD_GROUP, &caller_classes]);

    rsx! {
        span { "data-slot": "kbd-group", class: classes, ..attributes, {children} }
    }
}
