use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::motion::{TravelGroup, use_travel};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{Direction, RESULT_COUNT, direction_of};
use super::direction_art::{DirectionArt, ResultDrawing};
use super::direction_tiles::{ART_STYLE, ART_TRAVEL};
use super::generate_bar::GenerateBar;
use super::session::{DirectionState, Phase};

/// The brief rises in after the art has started to travel, as
/// `{ duration: 0.3, ease: EASE_OUT_STRONG, delay: 0.18 }`.
const REVEAL: &str =
    r#"[{"opacity":0,"transform":"translateY(6px)"},{"opacity":1,"transform":"none"}]"#;

const REVEAL_OPTIONS: &str =
    r#"{"duration":300,"delay":180,"easing":"cubic-bezier(0.23, 1, 0.32, 1)","fill":"backwards"}"#;

/// Under reduced motion the brief only fades in, as `{ duration: 0.2 }`.
const REVEAL_STILL: &str = r#"[{"opacity":0},{"opacity":1}]"#;

const REVEAL_STILL_OPTIONS: &str = r#"{"duration":200,"easing":"ease-in-out"}"#;

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @lg:p-5";

const GRID: &str = "grid grid-cols-2 gap-2 @lg:grid-cols-3";

const SLOT: &str = "bg-foreground/[0.04] overflow-hidden rounded-lg";

fn reveal_of(should_reduce_motion: bool) -> (&'static str, &'static str) {
    if should_reduce_motion {
        return (REVEAL_STILL, REVEAL_STILL_OPTIONS);
    }
    (REVEAL, REVEAL_OPTIONS)
}

/// Plays the reveal on an element that has just mounted. Nothing plays
/// where the browser has no animations.
fn reveal(element: &Element, should_reduce_motion: bool) {
    let (keyframes, options) = reveal_of(should_reduce_motion);
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(animate) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = animate.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &keyframes, &options);
}

/// A part of the brief that rises in each time it mounts, as a keyed
/// `motion.div` with an `initial`.
#[component]
fn Reveal(class: &'static str, children: Children) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        let reduces = should_reduce_motion.get_untracked();
        reveal(&element, reduces);
    });
    view! {
        <div node_ref=node class=class>
            {children()}
        </div>
    }
}

#[component]
fn EmptySlot() -> impl IntoView {
    view! {
        <div class="hairline-border border-foreground/20 flex min-h-48 flex-col items-start justify-center gap-1 rounded-xl border-dashed p-6">
            <p class="text-sm font-medium">"No direction picked yet"</p>
            <p class="text-muted-foreground max-w-sm text-[13px] text-pretty">
                "Its palette, type pair and three keywords land here as a brief you can change"
            </p>
        </div>
    }
}

#[component]
fn PaletteChips(direction: &'static Direction) -> impl IntoView {
    view! {
        <ul aria-label="Palette" class="flex flex-wrap gap-1.5">
            {direction
                .swatches
                .iter()
                .map(|swatch| {
                    view! {
                        <li>
                            <Chip color=swatch.color>{swatch.name}</Chip>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn TypePair(direction: &'static Direction) -> impl IntoView {
    let display_class = cn(&[
        "text-xl leading-tight font-semibold",
        direction.display.class(),
    ]);
    let text_class = cn(&["text-[13px]", direction.text.class()]);
    let display_line = format!("{} for headlines", direction.display.label());
    let text_line = format!(
        "{} for the text that is read at length",
        direction.text.label()
    );
    view! {
        <div class="flex flex-col gap-1">
            <p class=display_class>{display_line}</p>
            <p class=text_class>{text_line}</p>
        </div>
    }
}

#[component]
fn KeywordField(
    index: usize,
    keywords: Signal<Vec<String>>,
    is_locked: Signal<bool>,
    on_edit: Callback<(usize, String)>,
) -> impl IntoView {
    let label = format!("Keyword {}", index + 1);
    let value = Signal::derive(move || {
        let found = keywords.with(|current| current.get(index).cloned());
        found.unwrap_or_default()
    });
    let edit = Callback::new(move |text: String| on_edit.run((index, text)));
    view! {
        <li>
            <Input
                size=ControlSize::Sm
                attr:aria-label=label
                attr:autocomplete="off"
                attr:maxlength="24"
                value=value
                disabled=is_locked
                on_value_change=edit
                class="field-sizing-content w-auto min-w-20"
            />
        </li>
    }
}

/// The brief's keywords, each one a field the person can change until the
/// options are being made.
#[component]
fn Keywords(
    keywords: Signal<Vec<String>>,
    is_locked: Signal<bool>,
    on_edit: Callback<(usize, String)>,
) -> impl IntoView {
    let count = keywords.with_untracked(Vec::len);
    view! {
        <ul aria-label="Keywords" class="flex flex-wrap gap-1.5">
            {(0..count)
                .map(|index| {
                    view! {
                        <KeywordField
                            index=index
                            keywords=keywords
                            is_locked=is_locked
                            on_edit=on_edit
                        />
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn ResultSlots() -> impl IntoView {
    view! {
        <ul aria-hidden="true" class=GRID>
            {(0..RESULT_COUNT)
                .map(|_| {
                    view! {
                        <li class=SLOT>
                            <span class="block aspect-[4/3]"></span>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

#[component]
fn Results(direction: &'static Direction) -> impl IntoView {
    view! {
        <ul aria-label="Options" class=GRID>
            {(0..RESULT_COUNT)
                .map(|index| {
                    view! {
                        <li class=SLOT>
                            <SettleItem>
                                <ResultDrawing direction=direction index=index />
                            </SettleItem>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// The picked direction's art in the brief, which has travelled from its
/// tile, as motion's `layoutId`.
#[component]
fn BriefArt(direction: &'static Direction, group: TravelGroup) -> impl IntoView {
    let part = group.part(direction.id.key());
    let travel = use_travel(part, ART_TRAVEL);
    view! {
        <span node_ref=travel.node() style=ART_STYLE class="block overflow-hidden">
            <DirectionArt direction=direction />
        </span>
    }
}

fn shown_direction_of(state: &DirectionState) -> Option<&'static Direction> {
    let id = state.picked_id?;
    let direction = direction_of(id);
    Some(direction)
}

fn has_results_of(phase: Phase) -> bool {
    let is_generating = phase == Phase::Generating;
    let is_done = phase == Phase::Done;
    is_generating || is_done
}

/// The brief of the picked direction: its art, palette, type pair and
/// keywords to edit, the button that generates options, and the options
/// once they are made. Each new pick draws its art and brief anew.
#[component]
fn PickedBrief(
    state: Signal<DirectionState>,
    pressed: Signal<Option<&'static str>>,
    group: TravelGroup,
    on_keyword: Callback<(usize, String)>,
    on_generate: Callback<()>,
    on_start_over: Callback<()>,
) -> impl IntoView {
    let direction = Memo::new(move |_| state.with(shown_direction_of));
    let phase = Memo::new(move |_| state.with(|current| current.phase));
    let progress = Signal::derive(move || state.with(|current| current.progress));
    let keywords = Signal::derive(move || state.with(|current| current.keywords.clone()));
    let is_generating = Signal::derive(move || phase.get() == Phase::Generating);
    let has_results = Signal::derive(move || has_results_of(phase.get()));
    let label = move || {
        let name = direction.get().map(|shown| shown.name);
        let name = name.unwrap_or_default();
        format!("Brief: {name}")
    };
    let art = move || {
        let shown = direction.get()?;
        let drawn = view! { <BriefArt direction=shown group=group /> };
        Some(drawn)
    };
    let summary = move || {
        let shown = direction.get()?;
        let drawn = view! {
            <Reveal class="flex min-w-0 flex-1 flex-col gap-4">
                <div class="flex flex-col gap-1">
                    <h3 class="text-sm font-medium">{shown.name}</h3>
                    <p class="text-muted-foreground text-[13px] text-pretty">{shown.line}</p>
                </div>
                <PaletteChips direction=shown />
                <TypePair direction=shown />
            </Reveal>
        };
        Some(drawn)
    };
    let keyword_block = move || {
        direction.get()?;
        let drawn = view! {
            <Reveal class="flex flex-col gap-2">
                <p class="text-muted-foreground text-xs">"Keywords"</p>
                <Keywords keywords=keywords is_locked=is_generating on_edit=on_keyword />
            </Reveal>
        };
        Some(drawn)
    };
    let slots = move || {
        let is_shown = phase.get() == Phase::Generating;
        is_shown.then(|| view! { <ResultSlots /> })
    };
    let results = move || {
        let is_done = phase.get() == Phase::Done;
        if !is_done {
            return None;
        }
        let shown = direction.get()?;
        let drawn = view! {
            <Settle is_shown=true>
                <Results direction=shown />
            </Settle>
        };
        Some(drawn)
    };
    view! {
        <section aria-label=label class=PANEL>
            <div class="flex flex-col gap-4 @lg:flex-row @lg:items-start">
                <div class="w-full max-w-72 shrink-0">{art}</div>
                {summary}
            </div>
            {keyword_block}
            <GenerateBar
                phase=Signal::from(phase)
                progress=progress
                pressed=pressed
                on_generate=on_generate
                on_start_over=on_start_over
            />
            <Fold open=has_results>
                {slots}
                {results}
            </Fold>
        </section>
    }
}

/// The brief of the picked direction, or an empty frame until one is
/// picked.
#[component]
pub fn BriefPanel(
    state: Signal<DirectionState>,
    pressed: Signal<Option<&'static str>>,
    group: TravelGroup,
    on_keyword: Callback<(usize, String)>,
    on_generate: Callback<()>,
    on_start_over: Callback<()>,
) -> impl IntoView {
    let has_picked = move || state.with(|current| current.picked_id.is_some());
    view! {
        <Show when=has_picked fallback=|| view! { <EmptySlot /> }>
            <PickedBrief
                state=state
                pressed=pressed
                group=group
                on_keyword=on_keyword
                on_generate=on_generate
                on_start_over=on_start_over
            />
        </Show>
    }
}
