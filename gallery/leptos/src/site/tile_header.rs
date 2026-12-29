use leptos::prelude::*;

use crate::site::code_dialog::CodeDialog;
use crate::site::full_page_button::FullPageButton;

#[derive(Clone, Copy, Default)]
pub enum TitleTag {
    #[default]
    H2,
    H3,
}

const TITLE: &str = "truncate text-[13px] font-medium";

const FULL_PAGE_BUTTON: &str = "text-muted-foreground -my-1 size-6";

fn heading_of(title: &'static str, title_as: TitleTag) -> AnyView {
    match title_as {
        TitleTag::H2 => view! { <h2 class=TITLE>{title}</h2> }.into_any(),
        TitleTag::H3 => view! { <h3 class=TITLE>{title}</h3> }.into_any(),
    }
}

#[component]
pub fn TileHeader(
    title: &'static str,
    name: &'static str,
    #[prop(optional)] title_as: TitleTag,
    #[prop(optional, into)] full_page_href: Option<String>,
) -> impl IntoView {
    let heading = heading_of(title, title_as);
    let full_page_button = full_page_href.map(|href| {
        view! { <FullPageButton href title class=FULL_PAGE_BUTTON /> }
    });
    view! {
        <header class="@container/tile-header flex items-center gap-3 py-1.5 ps-3.5 pe-0.5">
            <div class="flex min-w-0 flex-1 flex-col">
                {heading}
                <div class="flex min-w-0 items-center gap-0.5">
                    <p class="text-muted-foreground truncate font-mono text-[11px]">{name}</p>
                    {full_page_button}
                </div>
            </div>
            <CodeDialog title item_name=name />
        </header>
    }
}
