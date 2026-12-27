use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, IconProps};
use ndekoui_dioxus::navigation_menu::NavigationMenuLink;

use super::mega_inks::ON_PHOTO;
use super::mega_model::{MenuCard, MenuColumn, MenuLink, MenuPhoto, NavLink};

const LINK: &str = "flex items-center gap-2 rounded-md text-sm outline-none transition-[color,background-color,box-shadow] focus-visible:ring-3 focus-visible:ring-ring/50";

const LINK_GROUND: &str = "hover:bg-foreground/5 focus:bg-foreground/5 dark:hover:bg-foreground/12 dark:focus:bg-foreground/12";

const WORD_LINK: &str = "px-2.5 py-2 text-muted-foreground hover:text-foreground";

fn ground_of(card: &MenuCard) -> &'static str {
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

fn key_of(column: &MenuColumn) -> &'static str {
    if let Some(card) = column.card {
        return card.label;
    }
    let first = column.links.first();
    first.map(|link| link.label).unwrap_or_default()
}

fn card_photo(photo: MenuPhoto) -> Element {
    rsx! {
        div { class: "absolute inset-x-0 top-12 bottom-0 isolate -z-10 overflow-hidden",
            img {
                src: photo.src,
                alt: "",
                object_position: photo.position,
                class: "absolute inset-0 size-full object-cover",
            }
            div { class: "absolute inset-x-0 top-0 h-28 bg-linear-to-b from-(--night) to-transparent" }
        }
    }
}

fn card_link(card: &MenuCard) -> Element {
    let link_class = cn(&[LINK, "group/card flex-1 items-stretch rounded-lg"]);
    let ground_class = cn(&[
        "relative isolate flex min-h-60 w-full flex-col overflow-hidden rounded-lg",
        ground_of(card),
    ]);
    let photo = card.photo.map(card_photo);
    let picture = (card.picture)();
    rsx! {
        NavigationMenuLink { close_on_click: true, href: card.href, class: link_class,
            div { class: ground_class,
                {photo}
                div { class: "p-4 pb-0",
                    p { class: "text-base font-medium",
                        "{card.label}"
                        ArrowRightIcon {
                            stroke_width: 1.5,
                            class: "ml-1.5 inline size-4 align-[-0.15em] transition-transform group-hover/card:translate-x-0.5",
                        }
                    }
                    p { class: "mt-1 text-[13px]/5 text-pretty text-(--ink-muted)", "{card.line}" }
                }
                div { "aria-hidden": "true", class: "mt-auto px-4 pt-4", {picture} }
            }
        }
    }
}

fn page_link(link: &MenuLink) -> Element {
    let Some(icon) = link.icon else {
        let word_class = cn(&[LINK, LINK_GROUND, WORD_LINK]);
        return rsx! {
            NavigationMenuLink { close_on_click: true, href: link.href, class: word_class, "{link.label}" }
        };
    };
    let link_class = cn(&[LINK, LINK_GROUND, "items-start gap-3 p-2.5"]);
    let icon_class = "text-muted-foreground mt-0.5 size-4 shrink-0";
    let glyph = icon(IconProps {
        stroke_width: Some(1.5),
        class: Some(icon_class.to_string()),
        ..Default::default()
    });
    let line = link.line.unwrap_or_default();
    rsx! {
        NavigationMenuLink { close_on_click: true, href: link.href, class: link_class,
            {glyph}
            span { class: "flex flex-col gap-0.5",
                span { class: "font-medium", "{link.label}" }
                span { class: "text-muted-foreground text-xs", "{line}" }
            }
        }
    }
}

fn more_link(link: NavLink) -> Element {
    let link_class = cn(&[LINK, LINK_GROUND, WORD_LINK, "text-foreground font-medium"]);
    rsx! {
        NavigationMenuLink { close_on_click: true, href: link.href, class: link_class,
            "{link.label}"
            ArrowRightIcon { stroke_width: 1.5, class: "size-4" }
        }
    }
}

#[component]
fn Column(column: &'static MenuColumn) -> Element {
    let column_class = cn(&["flex flex-col", gap_of(column)]);
    rsx! {
        ul { class: column_class,
            if let Some(card) = &column.card {
                li { class: "flex flex-1", {card_link(card)} }
            }
            for link in column.links.iter() {
                li { key: "{link.label}", {page_link(link)} }
            }
            if let Some(more) = column.more {
                li { {more_link(more)} }
            }
        }
    }
}

#[component]
pub fn MegaPanel(columns: &'static [MenuColumn]) -> Element {
    rsx! {
        div { class: "grid grid-cols-4 gap-2 *:min-w-0",
            for column in columns.iter() {
                Column { key: "{key_of(column)}", column }
            }
        }
    }
}
