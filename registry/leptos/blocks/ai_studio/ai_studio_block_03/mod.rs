pub mod data;
pub mod detail;
pub mod panel;
pub mod picture;

use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::icons::{BookmarkIcon, BrushIcon, UndoIcon};
use ndekoui_leptos::{cn, use_id};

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
fn Tile(
    shot: Shot,
    base: RwSignal<String>,
    shots: RwSignal<Vec<Shot>>,
    open: RwSignal<Option<usize>>,
) -> impl IntoView {
    let id = shot.id;
    let label = alt_of(&shot);
    let is_open = move || open.get() == Some(id);
    let is_kept =
        move || shots.with(|current| current.iter().any(|entry| entry.id == id && entry.is_kept));
    view! {
        <button
            type="button"
            id=tile_id_of(&base.read_untracked(), id)
            aria-label=format!("Open: {label}")
            aria-pressed=move || is_open().to_string()
            class=move || tile_class_of(is_open())
            on:click=move |_| open.set(Some(id))
        >
            <Picture
                seed=shot.seed
                label=label.clone()
                class=cn(&["w-full", ratio_class_of(&shot.ratio)])
            />
            <Show when=is_kept>
                <span
                    aria-hidden="true"
                    class="bg-card absolute top-2 right-2 grid size-6 place-items-center rounded-md [&_svg]:size-3.5"
                >
                    <BookmarkIcon />
                </span>
            </Show>
        </button>
    }
}

#[component]
pub fn AiStudioBlock03() -> impl IntoView {
    let base = RwSignal::new(use_id());
    let shots = RwSignal::new(starting_shots());
    let order = RwSignal::new(starting_order());
    let drawing = RwSignal::new(starting_order());
    let is_drawing = RwSignal::new(false);
    let open = RwSignal::new(None::<usize>);
    let filter = RwSignal::new("all".to_string());
    let removed = RwSignal::new(None::<(usize, Shot)>);
    let shows_kept = move || filter.with(|value| value == "kept");
    let shown = Memo::new(move |_| shots.with(|current| listed(current, shows_kept())));
    let detail = Memo::new(move |_| shots.with(|current| shot_with(current, open.get())));
    let prompt = Signal::derive(move || order.with(|current| current.prompt.clone()));
    let style = Signal::derive(move || Some(order.with(|current| current.style.clone())));
    let ratio = Signal::derive(move || order.with(|current| current.ratio.clone()));
    let waits_here = move || is_drawing.get() && !shows_kept();
    let is_empty = move || shown.with(Vec::is_empty) && !waits_here();
    let cannot_draw = Signal::derive(move || {
        let is_blank = prompt.with(|text| text.trim().is_empty());
        is_blank || is_drawing.get()
    });

    use_delay(is_drawing, DRAW_MS, move || {
        let after_removed =
            removed.with_untracked(|last| last.as_ref().map_or(0, |(_, shot)| shot.id + 1));
        let next_id = shots.with_untracked(|current| next_id_of(current));
        let first_id = next_id.max(after_removed);
        let fresh = drawing.with_untracked(|wanted| shots_of(wanted, first_id));
        shots.update(|current| current.extend(fresh));
        is_drawing.set(false);
    });
    let draw = move |_: ev::MouseEvent| {
        order.update(|current| current.seed += SEED_STEP);
        drawing.set(order.get_untracked());
        filter.set("all".to_string());
        is_drawing.set(true);
    };
    let bring_back = move |_: ev::MouseEvent| {
        let last = removed.try_update(Option::take).flatten();
        if let Some((place, shot)) = last {
            let place = place.min(shots.with_untracked(Vec::len));
            shots.update(|current| current.insert(place, shot));
        }
    };
    let change_prompt = move |next: String| order.update(|current| current.prompt = next);
    let change_ratio = move |next: String| order.update(|current| current.ratio = next);
    let change_filter = move |next: String| filter.set(next);
    let change_style = move |next: Option<String>| {
        if let Some(style) = next {
            order.update(|current| current.style = style);
        }
    };
    let ideas = IDEAS.into_iter().map(move |idea| {
        let choose = move |_: ev::MouseEvent| {
            order.update(|current| current.prompt = idea.to_string());
        };
        view! {
            <Button size=ButtonSize::Sm variant=ButtonVariant::Ghost on_click=choose>
                {idea}
            </Button>
        }
    });
    let styles = move || {
        let styles = STYLES
            .into_iter()
            .map(|style| view! { <SelectItem value=style>{style}</SelectItem> });
        styles.collect_view()
    };
    let places = move || {
        let wanted = drawing.get();
        let class = waiting_class_of(&wanted.ratio);
        let places =
            (0..wanted.count).map(|_| view! { <div aria-hidden="true" class=class.clone()></div> });
        places.collect_view()
    };
    let panel = move || {
        let shot = detail.get()?;
        let id = shot.id;
        let varied = shot.clone();
        let reused = shot.clone();
        let close = move |()| {
            open.set(None);
            focus_on(&tile_id_of(&base.read_untracked(), id));
        };
        let keep = move |()| {
            let next = shots.with_untracked(|current| with_kept(current, id));
            shots.set(next);
        };
        let vary = move |()| {
            let mut next = order.get_untracked();
            next.prompt = varied.prompt.clone();
            next.style = varied.style.clone();
            next.ratio = varied.ratio.clone();
            next.seed = varied.seed + 1;
            drawing.set(next);
            filter.set("all".to_string());
            is_drawing.set(true);
        };
        let reuse = move |()| {
            let mut next = order.get_untracked();
            next.prompt = reused.prompt.clone();
            next.style = reused.style.clone();
            next.ratio = reused.ratio.clone();
            order.set(next);
        };
        let remove = move |()| {
            let place =
                shots.with_untracked(|current| current.iter().position(|entry| entry.id == id));
            if let Some(place) = place {
                let gone = shots.try_update(|current| current.remove(place));
                removed.set(gone.map(|gone| (place, gone)));
            }
            open.set(None);
        };
        Some(view! {
            <Detail
                shot=shot
                is_busy=is_drawing.into()
                on_close=close
                on_keep=keep
                on_vary=vary
                on_reuse=reuse
                on_remove=remove
            />
        })
    };
    let status = move || {
        let waiting = drawing.with(|wanted| wanted.count);
        status_of(shown.with(Vec::len), is_drawing.get(), waiting)
    };

    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full">
            <div class="mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:p-6">
                <header class="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h1 class="text-lg font-semibold">"Image studio"</h1>
                        <p class="text-muted-foreground text-[13px]">
                            "Describe a landscape, keep the good ones, vary the best."
                        </p>
                    </div>
                    <p class=HINT>"Simulated: the pictures are drawn from their seed."</p>
                </header>
                <section
                    aria-label="New pictures"
                    class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4"
                >
                    <Textarea
                        value=prompt
                        attr:aria-label="Describe the picture"
                        attr:placeholder="Describe the picture"
                        on_value_change=change_prompt
                    />
                    <div class="flex flex-wrap gap-1.5">{ideas.collect_view()}</div>
                    <div class="flex flex-wrap items-center gap-2">
                        <Select value=style on_value_change=change_style>
                            <SelectTrigger attr:aria-label="Style" class="w-40">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>{styles}</SelectContent>
                        </Select>
                        <Segments
                            value=ratio
                            segments=ratio_segments()
                            label="Shape"
                            on_value_change=change_ratio
                        />
                        <Button class="ms-auto" disabled=cannot_draw on_click=draw>
                            <BrushIcon />
                            "Draw 4 pictures"
                        </Button>
                    </div>
                </section>
                <div class=move || body_class_of(detail.with(Option::is_some))>
                    <section
                        aria-label="Gallery"
                        class="@container flex min-w-0 flex-col gap-3"
                    >
                        <div class="flex min-h-8 flex-wrap items-center gap-3">
                            <Segments
                                value=filter
                                segments=filter_segments()
                                label="Pictures to show"
                                on_value_change=change_filter
                            />
                            <span role="status" class=HINT>
                                {status}
                            </span>
                            <Show when=move || removed.with(Option::is_some)>
                                <Button
                                    size=ButtonSize::Sm
                                    variant=ButtonVariant::Ghost
                                    class="ms-auto"
                                    on_click=bring_back
                                >
                                    <UndoIcon />
                                    "Bring back the last one"
                                </Button>
                            </Show>
                        </div>
                        <Show when=is_empty>
                            <p class="text-muted-foreground py-16 text-center text-[13px]">
                                {move || empty_line_of(shows_kept())}
                            </p>
                        </Show>
                        <div class="grid grid-cols-2 items-start gap-3 @xl:grid-cols-3 @4xl:grid-cols-4">
                            <Show when=waits_here>{places}</Show>
                            <For each=move || shown.get() key=|shot| shot.id let:shot>
                                <Tile shot=shot base=base shots=shots open=open />
                            </For>
                        </div>
                    </section>
                    {panel}
                </div>
            </div>
        </div>
    }
}
