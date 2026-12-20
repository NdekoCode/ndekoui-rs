//! The headings of the page being read, as
//! `components/website/table-of-contents.tsx` lists them. ndekoui reads them
//! from the page; here they come from the page's data.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::content::Heading;

const LINE: &str = "transition-colors duration-200";

fn indent_of(level: u8) -> &'static str {
    match level {
        2 => "pl-0",
        3 => "pl-2",
        _ => "pl-4",
    }
}

fn heading_view(heading: &Heading) -> Element {
    let line_class = cn(&[LINE, indent_of(heading.level)]);
    let id = heading.id;
    let label = heading.label;
    rsx! {
        li { key: "{id}", class: "{line_class}",
            a { href: "#{id}", class: "hover:text-foreground transition-colors", "{label}" }
        }
    }
}

#[component]
pub fn TableOfContents(headings: Memo<Vec<Heading>>) -> Element {
    let headings = headings.read();
    let lines = headings.iter().map(heading_view);
    rsx! {
        p { class: "text-foreground mb-2 text-[13px]/6 font-medium", "On this page" }
        ul {
            class: "text-muted-foreground list-none space-y-2 text-[13px]/6",
            role: "list",
            {lines}
        }
    }
}
