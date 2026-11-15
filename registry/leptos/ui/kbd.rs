use leptos::prelude::*;
use ndekoui_leptos::cn;

const KBD: &str = "keycap-3d text-muted-foreground pointer-events-none inline-flex h-5 min-w-5 items-center justify-center gap-1 rounded-[5px] px-1 font-sans text-[11px] font-medium tabular-nums select-none [&_svg:not([class*='size-'])]:size-3";

const KBD_GROUP: &str = "inline-flex items-center gap-1";

/// A key cap for shortcuts. Its other attributes reach the `<kbd>` through
/// `attr:`.
#[component]
pub fn Kbd(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[KBD, &caller_classes])
    };

    view! {
        <kbd data-slot="kbd" class=classes>
            {children()}
        </kbd>
    }
}

/// Key caps side by side, such as ⌘ and K.
#[component]
pub fn KbdGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[KBD_GROUP, &caller_classes])
    };

    view! {
        <span data-slot="kbd-group" class=classes>
            {children()}
        </span>
    }
}
