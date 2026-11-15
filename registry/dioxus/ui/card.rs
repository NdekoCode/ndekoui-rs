use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const CARD: &str = "bg-card text-card-foreground hairline-ring ring-border flex flex-col gap-5 rounded-xl py-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CARD_HEADER: &str = "grid auto-rows-min grid-rows-[auto_auto] items-start gap-1 px-5 has-data-[slot=card-action]:grid-cols-[1fr_auto]";

const CARD_TITLE: &str = "text-sm leading-snug font-medium";

const CARD_DESCRIPTION: &str = "text-muted-foreground text-[13px]";

const CARD_ACTION: &str = "col-start-2 row-span-2 row-start-1 self-start justify-self-end";

const CARD_CONTENT: &str = "px-5";

const CARD_FOOTER: &str = "flex items-center gap-2 px-5";

/// The classes of a part: its own, then the caller's.
fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

/// A surface on one hairline with a soft shadow. Each part takes its other
/// attributes through `attributes`.
#[component]
pub fn Card(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD, class);
    rsx! {
        div { "data-slot": "card", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn CardHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD_HEADER, class);
    rsx! {
        div { "data-slot": "card-header", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn CardTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD_TITLE, class);
    rsx! {
        div { "data-slot": "card-title", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn CardDescription(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD_DESCRIPTION, class);
    rsx! {
        div { "data-slot": "card-description", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn CardAction(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD_ACTION, class);
    rsx! {
        div { "data-slot": "card-action", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn CardContent(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD_CONTENT, class);
    rsx! {
        div { "data-slot": "card-content", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn CardFooter(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CARD_FOOTER, class);
    rsx! {
        div { "data-slot": "card-footer", class: classes, ..attributes, {children} }
    }
}
