//! The headings of the page being read, as
//! `components/website/table-of-contents.tsx` lists them. ndekoui reads them
//! from the page; here they come from the page's data.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::content::Heading;

const LINE: &str = "transition-colors duration-200";

fn indent_of(level: u8) -> &'static str {
    match level {
        2 => "pl-0",
        3 => "pl-2",
        _ => "pl-4",
    }
}

fn heading_view(heading: Heading) -> impl IntoView {
    let line_class = cn(&[LINE, indent_of(heading.level)]);
    let href = format!("#{}", heading.id);
    view! {
        <li class=line_class>
            <a href=href class="hover:text-foreground transition-colors">
                {heading.label}
            </a>
        </li>
    }
}

#[component]
pub fn TableOfContents(#[prop(into)] headings: Signal<Vec<Heading>>) -> impl IntoView {
    let lines = move || {
        let headings = headings.get().into_iter();
        headings.map(heading_view).collect_view()
    };
    view! {
        <p class="text-foreground mb-2 text-[13px]/6 font-medium">"On this page"</p>
        <ul class="text-muted-foreground list-none space-y-2 text-[13px]/6" role="list">
            {lines}
        </ul>
    }
}
