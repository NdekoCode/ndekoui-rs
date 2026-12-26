pub mod data;
pub mod detail;
pub mod panel;
pub mod picture;

use dioxus::prelude::*;

use ndekoui_dioxus::icons::{BookmarkIcon, BrushIcon, UndoIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::textarea::Textarea;

use self::data::{
    IDEAS, RATIOS, STYLES, Shot, alt_of, listed, next_id_of, ratio_class_of, shot_with, shots_of,
    starting_order, starting_shots, with_kept,
};
use self::detail::Detail;
use self::panel::{ENTER, HINT, WELL, use_delay};
use self::picture::Picture;

const DRAW_MS: u64 = 1_600;

const SEED_STEP: u32 = 71;

const TILE: &str = "group focus-visible:ring-ring/50 relative block w-full cursor-pointer overflow-hidden rounded-lg outline-none transition-[box-shadow,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100";

fn tile_id_of(base: &str, id: usize) -> String {
    format!("{base}-{id}")
}

fn tile_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[
            TILE,
            ENTER,
            "ring-primary ring-2 ring-offset-2 ring-offset-background",
        ]);
    }
    cn(&[TILE, ENTER])
}

fn waiting_class_of(ratio: &str) -> String {
    cn(&[WELL, "w-full animate-pulse", ratio_class_of(ratio)])
}

fn body_class_of(has_detail: bool) -> &'static str {
    if has_detail {
        return "grid gap-5 @4xl:grid-cols-[minmax(0,1fr)_20rem] @4xl:items-start";
    }
    "grid gap-5"
}

fn ratio_segments() -> Vec<Segment> {
    let ratios = RATIOS.into_iter();
    ratios
        .map(|(value, label)| Segment::new(value, label))
        .collect()
}

fn filter_segments() -> Vec<Segment> {
    vec![Segment::new("all", "All"), Segment::new("kept", "Kept")]
}

fn status_of(shown: usize, is_drawing: bool, waiting: usize) -> String {
    if is_drawing {
        let pictures = count_of(waiting, "picture", None);
        return format!("Drawing {pictures}");
    }
    count_of(shown, "picture", None)
}

fn empty_line_of(shows_kept: bool) -> &'static str {
    if shows_kept {
        return "Nothing kept yet. Open a picture and keep it.";
    }
    "No picture yet. Describe one above."
}

#[component]
pub fn AiStudioBlock03() -> Element {
    let mut shots = use_signal(starting_shots);
    let mut order = use_signal(starting_order);
    let mut drawing = use_signal(starting_order);
    let mut is_drawing = use_signal(|| false);
    let mut open = use_signal(|| None::<usize>);
    let mut filter = use_signal(|| "all".to_string());
    let mut removed = use_signal(|| None::<(usize, Shot)>);
    let id = use_id();
    let base = use_signal(|| id);
    let current = order();
    let busy = is_drawing();
    let shows_kept = filter() == "kept";
    let shown = listed(&shots.read(), shows_kept);
    let detail = shot_with(&shots.read(), open());
    let body_class = body_class_of(detail.is_some());
    let is_blank = current.prompt.trim().is_empty();
    let waits_here = busy && !shows_kept;

    use_delay(is_drawing, DRAW_MS, move || {
        let after_removed = removed.peek().as_ref().map_or(0, |(_, shot)| shot.id + 1);
        let first_id = next_id_of(&shots.peek()).max(after_removed);
        let fresh = shots_of(&drawing.peek(), first_id);
        shots.write().extend(fresh);
        is_drawing.set(false);
    });
    let draw = move |_| {
        let next_seed = order.peek().seed + SEED_STEP;
        order.write().seed = next_seed;
        drawing.set(order.peek().clone());
        filter.set("all".to_string());
        is_drawing.set(true);
    };
    let bring_back = move |_| {
        let last = removed.write().take();
        if let Some((place, shot)) = last {
            let place = place.min(shots.peek().len());
            shots.write().insert(place, shot);
        }
    };

    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:p-6",
                header { class: "flex flex-wrap items-end justify-between gap-3",
                    div {
                        h1 { class: "text-lg font-semibold", "Image studio" }
                        p { class: "text-muted-foreground text-[13px]", "Describe a landscape, keep the good ones, vary the best." }
                    }
                    p { class: HINT, "Simulated: the pictures are drawn from their seed." }
                }
                section { "aria-label": "New pictures", class: "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4",
                    Textarea {
                        value: current.prompt.clone(),
                        aria_label: "Describe the picture",
                        placeholder: "Describe the picture",
                        on_value_change: move |next: String| order.write().prompt = next,
                    }
                    div { class: "flex flex-wrap gap-1.5",
                        for idea in IDEAS {
                            Button {
                                key: "{idea}",
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| order.write().prompt = idea.to_string(),
                                "{idea}"
                            }
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-2",
                        Select {
                            value: Some(current.style.clone()),
                            on_value_change: move |next: Option<String>| {
                                if let Some(style) = next {
                                    order.write().style = style;
                                }
                            },
                            SelectTrigger { aria_label: "Style", class: "w-40", SelectValue {} }
                            SelectContent {
                                for style in STYLES {
                                    SelectItem { key: "{style}", value: style, "{style}" }
                                }
                            }
                        }
                        Segments {
                            value: current.ratio.clone(),
                            segments: ratio_segments(),
                            label: "Shape",
                            on_value_change: move |next: String| order.write().ratio = next,
                        }
                        Button { class: "ms-auto", disabled: is_blank || busy, onclick: draw,
                            BrushIcon {}
                            "Draw 4 pictures"
                        }
                    }
                }
                div { class: body_class,
                    section { "aria-label": "Gallery", class: "@container flex min-w-0 flex-col gap-3",
                        div { class: "flex min-h-8 flex-wrap items-center gap-3",
                            Segments {
                                value: filter(),
                                segments: filter_segments(),
                                label: "Pictures to show",
                                on_value_change: move |next: String| filter.set(next),
                            }
                            span { role: "status", class: HINT, {status_of(shown.len(), busy, drawing.read().count)} }
                            if removed.read().is_some() {
                                Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, class: "ms-auto", onclick: bring_back,
                                    UndoIcon {}
                                    "Bring back the last one"
                                }
                            }
                        }
                        if shown.is_empty() && !waits_here {
                            p { class: "text-muted-foreground py-16 text-center text-[13px]", {empty_line_of(shows_kept)} }
                        }
                        div { class: "grid grid-cols-2 items-start gap-3 @xl:grid-cols-3 @4xl:grid-cols-4",
                            if waits_here {
                                for place in 0..drawing.read().count {
                                    div { key: "waiting-{place}", "aria-hidden": "true", class: waiting_class_of(&drawing.read().ratio) }
                                }
                            }
                            for shot in shown.into_iter() {
                                button {
                                    key: "{shot.id}",
                                    id: tile_id_of(&base.peek(), shot.id),
                                    r#type: "button",
                                    aria_label: "Open: {alt_of(&shot)}",
                                    aria_pressed: "{open() == Some(shot.id)}",
                                    class: tile_class_of(open() == Some(shot.id)),
                                    onclick: move |_| open.set(Some(shot.id)),
                                    Picture { seed: shot.seed, label: alt_of(&shot), class: cn(&["w-full", ratio_class_of(&shot.ratio)]) }
                                    if shot.is_kept {
                                        span { "aria-hidden": "true", class: "bg-card absolute top-2 right-2 grid size-6 place-items-center rounded-md [&_svg]:size-3.5",
                                            BookmarkIcon {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(shot) = detail {
                        Detail {
                            key: "{shot.id}",
                            shot: shot.clone(),
                            is_busy: busy,
                            on_close: move |_| {
                                open.set(None);
                                focus_on(&tile_id_of(&base.peek(), shot.id));
                            },
                            on_keep: move |_| {
                                let next = with_kept(&shots.peek(), shot.id);
                                shots.set(next);
                            },
                            on_vary: {
                                let shot = shot.clone();
                                move |_| {
                                    let mut next = order.peek().clone();
                                    next.prompt = shot.prompt.clone();
                                    next.style = shot.style.clone();
                                    next.ratio = shot.ratio.clone();
                                    next.seed = shot.seed + 1;
                                    drawing.set(next);
                                    filter.set("all".to_string());
                                    is_drawing.set(true);
                                }
                            },
                            on_reuse: {
                                let shot = shot.clone();
                                move |_| {
                                    let mut next = order.peek().clone();
                                    next.prompt = shot.prompt.clone();
                                    next.style = shot.style.clone();
                                    next.ratio = shot.ratio.clone();
                                    order.set(next);
                                }
                            },
                            on_remove: move |_| {
                                let place = shots.peek().iter().position(|entry| entry.id == shot.id);
                                if let Some(place) = place {
                                    let gone = shots.write().remove(place);
                                    removed.set(Some((place, gone)));
                                }
                                open.set(None);
                            },
                        }
                    }
                }
            }
        }
    }
}
