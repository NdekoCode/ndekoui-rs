use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, IconProps};
use ndekoui_leptos::navigation_menu::NavigationMenuLink;

use super::mega_inks::ON_PHOTO;
use super::mega_model::{MenuCard, MenuColumn, MenuLink, MenuPhoto, NavLink};

const LINK: &str = "flex items-center gap-2 rounded-md text-sm outline-none transition-[color,background-color,box-shadow] focus-visible:ring-3 focus-visible:ring-ring/50";

const LINK_GROUND: &str = "hover:bg-foreground/5 focus:bg-foreground/5 dark:hover:bg-foreground/12 dark:focus:bg-foreground/12";

const WORD_LINK: &str = "px-2.5 py-2 text-muted-foreground hover:text-foreground";

fn ground_of(card: MenuCard) -> &'static str {
    if card.photo.is_some() {
        return ON_PHOTO;
    }
    card.ink.class()
}

fn gap_of(column: &MenuColumn) -> &'static str {
    if column.card.is_some() {
        return "gap-1";
    }
    ""
}

fn card_photo(photo: MenuPhoto) -> impl IntoView {
    view! {
        <div class="absolute inset-x-0 top-12 bottom-0 isolate -z-10 overflow-hidden">
            <img
                src=photo.src
                alt=""
                style:object-position=photo.position
                class="absolute inset-0 size-full object-cover"
            />
            <div class="absolute inset-x-0 top-0 h-28 bg-linear-to-b from-(--night) to-transparent"></div>
        </div>
    }
}

fn card_link(card: MenuCard) -> impl IntoView {
    let link_class = cn(&[LINK, "group/card flex-1 items-stretch rounded-lg"]);
    let ground_class = cn(&[
        "relative isolate flex min-h-60 w-full flex-col overflow-hidden rounded-lg",
        ground_of(card),
    ]);
    let photo = card.photo.map(card_photo);
    let picture = (card.picture)();
    view! {
        <NavigationMenuLink close_on_click=true attr:href=card.href class=link_class>
            <div class=ground_class>
                {photo}
                <div class="p-4 pb-0">
                    <p class="text-base font-medium">
                        {card.label}
                        <ArrowRightIcon
                            stroke_width=1.5
                            class="ml-1.5 inline size-4 align-[-0.15em] transition-transform group-hover/card:translate-x-0.5"
                        />
                    </p>
                    <p class="mt-1 text-[13px]/5 text-pretty text-(--ink-muted)">{card.line}</p>
                </div>
                <div aria-hidden="true" class="mt-auto px-4 pt-4">
                    {picture}
                </div>
            </div>
        </NavigationMenuLink>
    }
}

fn page_link(link: MenuLink) -> AnyView {
    let Some(icon) = link.icon else {
        let word_class = cn(&[LINK, LINK_GROUND, WORD_LINK]);
        return view! {
            <NavigationMenuLink close_on_click=true attr:href=link.href class=word_class>
                {link.label}
            </NavigationMenuLink>
        }
        .into_any();
    };
    let link_class = cn(&[LINK, LINK_GROUND, "items-start gap-3 p-2.5"]);
    let icon_props = IconProps::builder()
        .stroke_width(1.5)
        .class("text-muted-foreground mt-0.5 size-4 shrink-0")
        .build();
    let glyph = icon(icon_props);
    view! {
        <NavigationMenuLink close_on_click=true attr:href=link.href class=link_class>
            {glyph}
            <span class="flex flex-col gap-0.5">
                <span class="font-medium">{link.label}</span>
                <span class="text-muted-foreground text-xs">{link.line}</span>
            </span>
        </NavigationMenuLink>
    }
    .into_any()
}

fn more_link(link: NavLink) -> impl IntoView {
    let link_class = cn(&[LINK, LINK_GROUND, WORD_LINK, "text-foreground font-medium"]);
    view! {
        <NavigationMenuLink close_on_click=true attr:href=link.href class=link_class>
            {link.label}
            <ArrowRightIcon stroke_width=1.5 class="size-4" />
        </NavigationMenuLink>
    }
}

fn column_view(column: &MenuColumn) -> impl IntoView + use<> {
    let column_class = cn(&["flex flex-col", gap_of(column)]);
    let card = column.card.map(|card| {
        view! { <li class="flex flex-1">{card_link(card)}</li> }
    });
    let links = column.links.iter().copied().map(|link| {
        view! { <li>{page_link(link)}</li> }
    });
    let links = links.collect_view();
    let more = column.more.map(|link| {
        view! { <li>{more_link(link)}</li> }
    });
    view! {
        <ul class=column_class>
            {card}
            {links}
            {more}
        </ul>
    }
}

#[component]
pub fn MegaPanel(columns: &'static [MenuColumn]) -> impl IntoView {
    let columns = columns.iter().map(column_view);
    let columns = columns.collect_view();
    view! { <div class="grid grid-cols-4 gap-2 *:min-w-0">{columns}</div> }
}
