use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const TABLE_CONTAINER: &str = "relative w-full overflow-x-auto";

const TABLE: &str = "w-full caption-bottom text-[13px]";

const TABLE_HEADER: &str = "[&_tr]:hairline-b [&_tr]:border-border";

const TABLE_BODY: &str = "[&_tr:last-child]:border-0";

const TABLE_FOOTER: &str = "hairline-t border-border font-medium [&>tr]:last:border-b-0";

const TABLE_ROW: &str = "hairline-b border-border hover:bg-foreground/[0.025] data-[state=selected]:bg-primary/[0.06] transition-colors";

const TABLE_HEAD: &str = "text-muted-foreground h-10 px-3 text-left align-middle text-xs font-medium whitespace-nowrap [&:has([role=checkbox])]:w-px [&:has([role=checkbox])]:pe-0";

const TABLE_CELL: &str =
    "p-3 align-middle [&:has([role=checkbox])]:w-px [&:has([role=checkbox])]:pe-0";

const TABLE_CAPTION: &str = "text-muted-foreground mt-4 text-xs";

fn classes_of(own: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[own, &caller_classes])
}

#[component]
pub fn Table(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = table)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE, class);
    rsx! {
        div { "data-slot": "table-container", class: TABLE_CONTAINER,
            table { "data-slot": "table", class: classes, ..attributes, {children} }
        }
    }
}

#[component]
pub fn TableHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_HEADER, class);
    rsx! {
        thead { "data-slot": "table-header", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn TableBody(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_BODY, class);
    rsx! {
        tbody { "data-slot": "table-body", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn TableFooter(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_FOOTER, class);
    rsx! {
        tfoot { "data-slot": "table-footer", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn TableRow(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_ROW, class);
    rsx! {
        tr { "data-slot": "table-row", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn TableHead(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = th)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_HEAD, class);
    rsx! {
        th { "data-slot": "table-head", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn TableCell(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = td)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_CELL, class);
    rsx! {
        td { "data-slot": "table-cell", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn TableCaption(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(TABLE_CAPTION, class);
    rsx! {
        caption { "data-slot": "table-caption", class: classes, ..attributes, {children} }
    }
}
