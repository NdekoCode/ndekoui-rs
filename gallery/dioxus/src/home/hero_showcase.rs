//! Catalogue items laid out on one stage, as they install, with a colour
//! picker that re-themes all of them at once, as
//! `app/_home/hero-showcase.tsx` draws them. All of them answer clicks,
//! except the notification stack, shown still.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::pieces::piece_of;
use crate::components::blocks::boards_01::card_parts::{
    CARD_SURFACE as TASK_CARD_SURFACE, TRACKED_CARD, TaskCardBody,
};
use crate::components::blocks::boards_01::data::first_tasks;

struct Swatch {
    name: &'static str,
    /// Left out for the theme's own colour, so the default look is exactly
    /// the theme.
    tones: Option<Tones>,
    dot: &'static str,
}

struct Tones {
    primary: &'static str,
    ink_light: &'static str,
    ink_dark: &'static str,
}

const SWATCHES: [Swatch; 3] = [
    Swatch {
        name: "Default",
        tones: None,
        dot: "var(--primary)",
    },
    Swatch {
        name: "Rose",
        tones: Some(Tones {
            primary: "hsl(347 77% 56%)",
            ink_light: "hsl(345 83% 47%)",
            ink_dark: "hsl(351 95% 71%)",
        }),
        dot: "hsl(347 77% 56%)",
    },
    Swatch {
        name: "Emerald",
        tones: Some(Tones {
            primary: "hsl(160 84% 36%)",
            ink_light: "hsl(161 94% 30%)",
            ink_dark: "hsl(156 72% 67%)",
        }),
        dot: "hsl(160 84% 36%)",
    },
];

/// The ink pair follows the theme of the page: the darker shade on light,
/// the lighter one on dark.
const INK_BY_THEME: &str =
    "[--primary-ink:var(--swatch-ink-light)] dark:[--primary-ink:var(--swatch-ink-dark)]";

struct Piece {
    name: &'static str,
    /// It draws its own card, so it sits on the stage without a second ring
    /// around it.
    has_own_surface: bool,
    /// Shown as a still picture: the notification stack opens on hover and
    /// focus, and on the stage it would grow under the fade.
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
    /// A column that would sit below the stage is not drawn, so keyboard
    /// focus never lands out of sight.
    visibility: &'static str,
    groups: &'static [&'static [Piece]],
}

/// The task card of the `boards-01` block, which is no component.
const TASK_CARD: &str = "boards-01-card";

const SHOWN_TASK: &str = "task-142";

/// Pieces that read without a click, one list per column. The columns all
/// run a little past the bottom of the stage and fade out on the same line.
const COLUMNS: [Column; 3] = [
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
];

const CARD_SURFACE: &str =
    "bg-card hairline-ring ring-border p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A still piece keeps its picture and drops the row of buttons under it.
const STILL_PIECE: &str = "[&>div>div]:hidden";

/// The stage is shorter than its columns, so all of them run past the same
/// line, and it fades and blurs out into the page at its bottom edge.
const STAGE: &str = "bg-foreground/[0.025] relative overflow-clip rounded-3xl p-3 h-[36rem] md:h-[52rem] [mask-image:linear-gradient(to_bottom,black_62%,transparent_98%)]";

const DOT: &str = "focus-visible:ring-ring/40 ring-offset-background size-5 rounded-full ring-offset-2 transition-[box-shadow,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-90";

fn theme_style_of(swatch: &Swatch) -> Option<String> {
    let tones = swatch.tones.as_ref()?;
    let primary = tones.primary;
    let ink_light = tones.ink_light;
    let ink_dark = tones.ink_dark;
    Some(format!(
        "--primary:{primary};--ring:{primary};--chart-1:{primary};--chart-2:color-mix(in oklab, {primary} 72%, white);--chart-3:color-mix(in oklab, {primary} 48%, white);--swatch-ink-light:{ink_light};--swatch-ink-dark:{ink_dark}"
    ))
}

fn stage_class_of(swatch: &Swatch) -> String {
    let mut ink = "";
    if swatch.tones.is_some() {
        ink = INK_BY_THEME;
    }
    cn(&[STAGE, ink])
}

fn dot_class_of(is_active: bool) -> String {
    let mut ring = "";
    if is_active {
        ring = "ring-foreground/40 ring-2";
    }
    cn(&[DOT, ring])
}

fn dot_view_of(index: usize, swatch: &'static Swatch, mut active: Signal<usize>) -> Element {
    let is_active = active() == index;
    let dot = swatch.dot;
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            aria_checked: "{is_active}",
            aria_label: swatch.name,
            onclick: move |_| active.set(index),
            style: "background-color:{dot}",
            class: dot_class_of(is_active),
        }
    }
}

#[component]
fn SwatchPicker(active: Signal<usize>) -> Element {
    rsx! {
        div {
            role: "radiogroup",
            aria_label: "Primary colour of the components below",
            class: "flex items-center gap-2",
            for (index , swatch) in SWATCHES.iter().enumerate() {
                {dot_view_of(index, swatch, active)}
            }
        }
    }
}

/// Dioxus writes `inert="false"` for `false`, which the browser reads as
/// inert too, so a piece that answers clicks has no attribute at all.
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
        "mb-3 flex flex-wrap items-center justify-center gap-4 rounded-2xl last:mb-0",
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

/// The columns, apart from the stage, so a change of colour does not draw
/// the pieces again.
#[component]
fn ShowcaseColumns() -> Element {
    rsx! {
        div { class: "grid grid-cols-[minmax(0,1fr)] gap-x-3 md:grid-cols-2 xl:grid-cols-3",
            {COLUMNS.iter().map(column_view_of)}
        }
    }
}

#[component]
pub fn HeroShowcase() -> Element {
    let active = use_signal(|| 0_usize);
    let swatch = &SWATCHES[active()];
    rsx! {
        div { class: "flex flex-col gap-4 text-left",
            div { class: "flex flex-wrap items-center justify-between gap-4 px-1",
                p { class: "text-muted-foreground text-sm",
                    "Live components from the catalogue. Try them, or change their colour."
                }
                SwatchPicker { active }
            }
            div { style: theme_style_of(swatch), class: stage_class_of(swatch),
                div {
                    aria_hidden: "true",
                    class: "pointer-events-none absolute inset-x-0 bottom-0 z-10 h-40 [mask-image:linear-gradient(to_bottom,transparent,black_75%)] backdrop-blur-[3px]",
                }
                ShowcaseColumns {}
            }
        }
    }
}
