use leptos::prelude::*;
use ndekoui_leptos::cn;

const CARD: &str = "bg-card text-card-foreground hairline-ring ring-border flex flex-col gap-5 rounded-xl py-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CARD_HEADER: &str = "grid auto-rows-min grid-rows-[auto_auto] items-start gap-1 px-5 has-data-[slot=card-action]:grid-cols-[1fr_auto]";

const CARD_TITLE: &str = "text-sm leading-snug font-medium";

const CARD_DESCRIPTION: &str = "text-muted-foreground text-[13px]";

const CARD_ACTION: &str = "col-start-2 row-span-2 row-start-1 self-start justify-self-end";

const CARD_CONTENT: &str = "px-5";

const CARD_FOOTER: &str = "flex items-center gap-2 px-5";

/// The classes of a part: its own, then the caller's.
fn classes_of(
    own: &'static str,
    class: MaybeProp<String>,
) -> impl Fn() -> String + Clone + Send + Sync + 'static {
    move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[own, &caller_classes])
    }
}

/// A surface on one hairline with a soft shadow. Each part takes its other
/// attributes through `attr:`.
#[component]
pub fn Card(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let classes = classes_of(CARD, class);
    view! {
        <div data-slot="card" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn CardHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CARD_HEADER, class);
    view! {
        <div data-slot="card-header" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn CardTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CARD_TITLE, class);
    view! {
        <div data-slot="card-title" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn CardDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CARD_DESCRIPTION, class);
    view! {
        <div data-slot="card-description" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn CardAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CARD_ACTION, class);
    view! {
        <div data-slot="card-action" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn CardContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CARD_CONTENT, class);
    view! {
        <div data-slot="card-content" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn CardFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(CARD_FOOTER, class);
    view! {
        <div data-slot="card-footer" class=classes>
            {children()}
        </div>
    }
}
