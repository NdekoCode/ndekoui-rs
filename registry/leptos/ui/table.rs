use leptos::prelude::*;
use ndekoui_leptos::cn;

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

/// A table in a container that scrolls it sideways when it is wider than
/// the page. `class` and `style` go on the `<table>`; attributes added with
/// `attr:` land on the container, and those of every other part on its element.
#[component]
pub fn Table(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Inline style of the `<table>`, such as its width.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE, class);
    view! {
        <div data-slot="table-container" class=TABLE_CONTAINER>
            <table data-slot="table" class=classes style=move || style.get()>
                {children()}
            </table>
        </div>
    }
}

#[component]
pub fn TableHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_HEADER, class);
    view! {
        <thead data-slot="table-header" class=classes>
            {children()}
        </thead>
    }
}

#[component]
pub fn TableBody(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_BODY, class);
    view! {
        <tbody data-slot="table-body" class=classes>
            {children()}
        </tbody>
    }
}

#[component]
pub fn TableFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_FOOTER, class);
    view! {
        <tfoot data-slot="table-footer" class=classes>
            {children()}
        </tfoot>
    }
}

/// A row, tinted while the pointer is over it, or while it carries
/// `data-state="selected"`.
#[component]
pub fn TableRow(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_ROW, class);
    view! {
        <tr data-slot="table-row" class=classes>
            {children()}
        </tr>
    }
}

/// A header cell. A column of checkboxes shrinks to them.
#[component]
pub fn TableHead(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_HEAD, class);
    view! {
        <th data-slot="table-head" class=classes>
            {children()}
        </th>
    }
}

/// A cell, which spans columns with `attr:colspan`. A column of checkboxes
/// shrinks to them.
#[component]
pub fn TableCell(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_CELL, class);
    view! {
        <td data-slot="table-cell" class=classes>
            {children()}
        </td>
    }
}

#[component]
pub fn TableCaption(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_of(TABLE_CAPTION, class);
    view! {
        <caption data-slot="table-caption" class=classes>
            {children()}
        </caption>
    }
}
