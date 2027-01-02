use leptos::either::Either;
use leptos::prelude::*;
use ndekoui_leptos::icons::BookOpenIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::site::code_dialog::{CodeDialog, WIDE_TILE_ICON};
use crate::site::full_page_button::FullPageButton;

#[derive(Clone, Copy, Default)]
pub enum TitleTag {
    #[default]
    H2,
    H3,
}

const TITLE: &str = "truncate text-[13px] font-medium";

const TITLE_LINK: &str = "focus-visible:ring-ring/25 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

const FULL_PAGE_BUTTON: &str = "text-muted-foreground -my-1 size-6";

fn title_of(title: &'static str, docs_href: Option<String>) -> impl IntoView {
    let Some(href) = docs_href else {
        return Either::Left(title);
    };
    Either::Right(view! {
        <a href=href class=TITLE_LINK>
            {title}
        </a>
    })
}

fn heading_of(content: impl IntoView + 'static, title_as: TitleTag) -> AnyView {
    match title_as {
        TitleTag::H2 => view! { <h2 class=TITLE>{content}</h2> }.into_any(),
        TitleTag::H3 => view! { <h3 class=TITLE>{content}</h3> }.into_any(),
    }
}

#[component]
fn DocsButton(href: String, title: &'static str) -> impl IntoView {
    let label = format!("Docs of {title}");
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    view! {
        <a href=href aria-label=label class=class>
            <BookOpenIcon class=WIDE_TILE_ICON />
            "Docs"
        </a>
    }
}

#[component]
pub fn TileHeader(
    title: &'static str,
    name: &'static str,
    #[prop(optional)] title_as: TitleTag,
    #[prop(optional, into)] full_page_href: Option<String>,
    #[prop(optional, into)] docs_href: Option<String>,
) -> impl IntoView {
    let heading = heading_of(title_of(title, docs_href.clone()), title_as);
    let docs_button = docs_href.map(|href| view! { <DocsButton href title /> });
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
            <div class="flex shrink-0 items-center gap-1">
                {docs_button} <CodeDialog title item_name=name />
            </div>
        </header>
    }
}
