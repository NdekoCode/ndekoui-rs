use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::pieces::piece_of;
use crate::components::blocks::boards_01::card_parts::{
    CARD_SURFACE as TASK_CARD_SURFACE, TRACKED_CARD, TaskCardBody,
};
use crate::components::blocks::boards_01::data::first_tasks;
use crate::site::palette::{PagePalette, use_page_palette};
use crate::site::tray_style::{TRAY, TRAY_CORNERS};
use crate::themes::model::palette::Palette;
use crate::themes::model::presets::{Preset, preset_of};

const SHOWN_PRESETS: [&str; 8] = [
    "rust", "indigo", "ocean", "lagoon", "forest", "rose", "plum", "graphite",
];

struct Piece {
    name: &'static str,
    has_own_surface: bool,
    is_still: bool,
}

const fn piece(name: &'static str) -> Piece {
    Piece {
        name,
        has_own_surface: false,
        is_still: false,
    }
}

const fn surface_piece(name: &'static str) -> Piece {
    Piece {
        name,
        has_own_surface: true,
        is_still: false,
    }
}

const fn still_piece(name: &'static str) -> Piece {
    Piece {
        name,
        has_own_surface: false,
        is_still: true,
    }
}

struct Column {
    visibility: &'static str,
    groups: &'static [&'static [Piece]],
}

const TASK_CARD: &str = "boards-01-card";

const SHOWN_TASK: &str = "task-142";

const COLUMNS: [Column; 4] = [
    Column {
        visibility: "flex",
        groups: &[
            &[surface_piece("notification-16")],
            &[surface_piece(TASK_CARD)],
            &[piece("slider-26")],
            &[piece("switch-12"), piece("button-35")],
            &[piece("comment-03")],
        ],
    },
    Column {
        visibility: "hidden md:flex",
        groups: &[
            &[piece("tooltip-09")],
            &[piece("subtask-01")],
            &[surface_piece("teams-08")],
        ],
    },
    Column {
        visibility: "hidden xl:flex",
        groups: &[
            &[surface_piece("calendar-date-picker-02")],
            &[still_piece("notification-28")],
            &[piece("button-40"), piece("button-27")],
            &[piece("activity-05")],
        ],
    },
    Column {
        visibility: "hidden min-[90rem]:flex",
        groups: &[
            &[piece("voice-01")],
            &[surface_piece("crypto-02")],
            &[surface_piece("audio-player-01")],
            &[surface_piece("card-03")],
        ],
    },
];

const CARD_SURFACE: &str = "bg-card p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STILL_PIECE: &str = "[&>div>div]:hidden";

const STAGE: &str = "relative overflow-clip h-[36rem] md:h-[52rem] [mask-image:linear-gradient(to_bottom,black_62%,transparent_98%)]";

const PICKER: &str = "surface-raised absolute bottom-6 left-1/2 z-20 flex h-11 -translate-x-1/2 items-center gap-3.5 rounded-full ps-4 pe-3.5";

const DOT: &str = "bg-primary focus-visible:ring-ring/40 ring-offset-background size-5 rounded-full ring-offset-2 transition-[box-shadow,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-90";

fn dot_class_of(is_active: bool) -> String {
    let mut ring = "";
    if is_active {
        ring = "ring-foreground/40 ring-2";
    }
    cn(&[DOT, ring])
}

fn dot_view_of(preset: &'static Preset, page_palette: PagePalette) -> Element {
    let palette = Palette::Preset(preset);
    let is_active = page_palette.current() == palette;
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            aria_checked: "{is_active}",
            aria_label: preset.title,
            title: preset.title,
            "data-theme": preset.name,
            onclick: move |_| page_palette.choose(palette),
            class: dot_class_of(is_active),
        }
    }
}

#[component]
fn SwatchPicker() -> Element {
    let page_palette = use_page_palette();
    let presets = SHOWN_PRESETS.iter().filter_map(|name| preset_of(name));
    rsx! {
        div {
            role: "radiogroup",
            aria_label: "Colour of the site",
            class: "flex items-center gap-2",
            for preset in presets {
                {dot_view_of(preset, page_palette)}
            }
        }
    }
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

#[component]
fn TaskCard() -> Element {
    let tasks = first_tasks();
    let task = tasks.get(SHOWN_TASK).cloned();
    let classes = cn(&[TASK_CARD_SURFACE, TRACKED_CARD, "w-full"]);
    rsx! {
        div { class: classes,
            if let Some(task) = task {
                TaskCardBody { task }
            }
        }
    }
}

fn demo_of(name: &str) -> Option<fn() -> Element> {
    if name == TASK_CARD {
        return Some(|| rsx! { TaskCard {} });
    }
    let page = piece_of(name)?;
    Some(page.demo)
}

fn piece_view_of(piece: &'static Piece) -> Option<Element> {
    let demo = demo_of(piece.name)?;
    let mut still = "";
    if piece.is_still {
        still = STILL_PIECE;
    }
    let classes = cn(&["flex max-w-full min-w-0 grow justify-center", still]);
    Some(rsx! {
        div { inert: inert_of(piece.is_still), class: classes, {demo()} }
    })
}

fn card_view_of(group: &'static [Piece]) -> Element {
    let mut surface = CARD_SURFACE;
    let has_own_surface = group.iter().any(|piece| piece.has_own_surface);
    if has_own_surface {
        surface = "";
    }
    let classes = cn(&[
        surface,
        TRAY_CORNERS,
        "mb-1.5 flex flex-wrap items-center justify-center gap-4 last:mb-0",
    ]);
    let pieces = group.iter().filter_map(piece_view_of);
    rsx! {
        div { class: classes, {pieces} }
    }
}

fn column_view_of(column: &'static Column) -> Element {
    let classes = cn(&["min-w-0 flex-col", column.visibility]);
    let cards = column.groups.iter().map(|group| card_view_of(group));
    rsx! {
        div { class: classes, {cards} }
    }
}

#[component]
fn ShowcaseColumns() -> Element {
    rsx! {
        div { class: "grid grid-cols-[minmax(0,1fr)] gap-x-1.5 md:grid-cols-2 xl:grid-cols-3 min-[90rem]:grid-cols-4",
            {COLUMNS.iter().map(column_view_of)}
        }
    }
}

#[component]
pub fn HeroShowcase() -> Element {
    rsx! {
        div { class: "relative text-left",
            div { class: cn(&[TRAY, STAGE]),
                div {
                    aria_hidden: "true",
                    class: "pointer-events-none absolute inset-x-0 bottom-0 z-10 h-40 [mask-image:linear-gradient(to_bottom,transparent,black_75%)] backdrop-blur-[3px]",
                }
                ShowcaseColumns {}
            }
            div { class: PICKER,
                span { class: "text-muted-foreground text-[13px] font-medium whitespace-nowrap",
                    "Site colour"
                }
                SwatchPicker {}
            }
        }
    }
}
