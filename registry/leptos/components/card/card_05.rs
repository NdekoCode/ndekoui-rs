use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::{
    ChevronLeftIcon, ChevronRightIcon, PauseIcon, PlayIcon, TextQuoteIcon,
};
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;

use super::parts::deck::wrap_index;
use super::parts::keys::{is_keyboard_arrival, is_on_control, side_step_of};
use super::parts::people::{AMARA, JONAS, MEI, RAFAEL};
use super::parts::sample_note::SampleNote;

/// One quote of the story.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoryQuote {
    pub id: &'static str,
    pub text: &'static str,
    pub author: &'static str,
    pub role: &'static str,
    pub company: &'static str,
}

const DEFAULT_DURATION_MS: f64 = 6000.0;

const FILL_KEYFRAMES: &str = r#"[{"transform":"scaleX(0)"},{"transform":"scaleX(1)"}]"#;

const EMPTY: &str = "transform:scaleX(0)";

const FILL: &str = "bg-foreground block h-full origin-left rounded-full";

const SIDE_HINT: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 flex items-center opacity-0 transition-opacity duration-150 group-hover/story:opacity-100 group-focus-visible/story:opacity-100";

const ROOT: &str = "group/story bg-card hairline-ring ring-border relative flex w-full cursor-pointer flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The share of the card on screen that runs the story.
const IN_VIEW_AMOUNT: f64 = 0.3;

/// A fill the browser plays on the bar. It stops when the segment goes.
struct Fill {
    animation: JsValue,
    _on_finish: Closure<dyn Fn()>,
}

impl Drop for Fill {
    fn drop(&mut self) {
        call_method(&self.animation, "cancel");
    }
}

/// Calls a method that takes nothing. An engine without it does nothing.
fn call_method(target: &JsValue, name: &str) {
    let key = JsValue::from_str(name);
    let found = Reflect::get(target, &key);
    let Ok(method) = found else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call0(target);
}

fn fill_options_of(duration_ms: f64) -> Result<JsValue, JsValue> {
    let options = format!(r#"{{"duration":{duration_ms},"easing":"linear","fill":"forwards"}}"#);
    JSON::parse(&options)
}

/// Starts the fill paused, as the browser's own animation of the bar. It
/// is `None` when the engine has no animations.
fn start_fill(bar: &Element, duration_ms: f64, on_done: Callback<()>) -> Option<Fill> {
    let keyframes = JSON::parse(FILL_KEYFRAMES).ok()?;
    let options = fill_options_of(duration_ms).ok()?;
    let animate = Reflect::get(bar, &JsValue::from_str("animate")).ok()?;
    let animate = animate.dyn_into::<Function>().ok()?;
    let animation = animate.call2(bar, &keyframes, &options).ok()?;
    call_method(&animation, "pause");
    let on_finish = Closure::<dyn Fn()>::new(move || on_done.run(()));
    let finish_key = JsValue::from_str("onfinish");
    Reflect::set(&animation, &finish_key, on_finish.as_ref()).ok()?;
    Some(Fill {
        animation,
        _on_finish: on_finish,
    })
}

fn follow_running(fill: &Option<Fill>, is_running: bool) {
    let Some(fill) = fill else {
        return;
    };
    if is_running {
        call_method(&fill.animation, "play");
        return;
    }
    call_method(&fill.animation, "pause");
}

/// The segment of the quote on screen. The browser fills it by itself, so
/// the clock of the story costs no render: it is paused and resumed where
/// it stopped, and it says when it is full.
#[component]
fn ActiveFill(duration_ms: f64, is_running: Signal<bool>, on_done: Callback<()>) -> impl IntoView {
    let bar_ref = NodeRef::<Span>::new();
    let fill = StoredValue::new_local(None::<Fill>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let running = is_running.get();
        let has_fill = fill.with_value(Option::is_some);
        if !has_fill {
            let Some(bar) = bar_ref.get() else {
                return;
            };
            let started = start_fill(&bar, duration_ms, on_done);
            fill.set_value(started);
        }
        fill.with_value(|kept| follow_running(kept, running));
    });
    view! { <span node_ref=bar_ref style=EMPTY class=FILL></span> }
}

/// One segment of the story's bar: full for a quote already read, filling
/// for the quote on screen.
#[component]
fn StorySegment(
    position: usize,
    active_position: Signal<usize>,
    /// Nothing fills by itself: the segment of the quote on screen is drawn
    /// full.
    is_still: Signal<bool>,
    duration_ms: f64,
    is_running: Signal<bool>,
    on_done: Callback<()>,
) -> impl IntoView {
    let is_full = move || {
        let active = active_position.get();
        let is_active = position == active;
        let is_past = position < active;
        let is_held_full = is_active && is_still.get();
        is_past || is_held_full
    };
    let is_filling = move || {
        let is_active = position == active_position.get();
        is_active && !is_still.get()
    };
    view! {
        <span class="bg-foreground/10 block h-1 flex-1 overflow-hidden rounded-full">
            <Show when=is_full>
                <span class=FILL></span>
            </Show>
            <Show when=is_filling>
                <ActiveFill duration_ms=duration_ms is_running=is_running on_done=on_done />
            </Show>
        </span>
    }
}

/// The quote on screen, rising in as the one before leaves.
#[component]
fn QuoteFigure(
    quote: StoryQuote,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <figure
            class="flex min-h-36 flex-col justify-between gap-4"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <blockquote class="text-base leading-6 font-medium text-balance">{quote.text}</blockquote>
            <figcaption class="flex items-center gap-2.5">
                <Avatar seed=quote.author.to_string() />
                <span class="min-w-0">
                    <span class="block truncate text-[13px] font-medium">{quote.author}</span>
                    <span class="text-muted-foreground flex flex-wrap items-center gap-x-1.5 text-xs">
                        <span class="truncate">{quote.role}</span>
                        <span class="flex min-w-0 items-center gap-1.5">
                            <CompanyMark seed=quote.company.to_string() size=CompanyMarkSize::Sm />
                            <span class="truncate">{quote.company}</span>
                        </span>
                    </span>
                </span>
            </figcaption>
        </figure>
    }
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play the quotes";
    }
    "Pause the quotes"
}

fn paused_message_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Quotes paused";
    }
    "Quotes playing"
}

fn keys_hint_of(can_play: bool) -> &'static str {
    if can_play {
        return "Left and Right arrows step between the quotes, Space plays or pauses them";
    }
    "Left and Right arrows step between the quotes"
}

fn spoken_quote_of(quote: &StoryQuote, position: usize, count: usize) -> String {
    format!(
        "Quote {position} of {count}. {} {}, {} at {}",
        quote.text, quote.author, quote.role, quote.company
    )
}

fn quote_key_of(quote: &StoryQuote) -> &'static str {
    quote.id
}

/// Quotes that follow one another like stories: a bar fills under each
/// one, a click on a side or an arrow key steps, and Space pauses. The
/// story runs only while the card is on screen.
#[component]
fn StoryQuotes(
    quotes: Vec<StoryQuote>,
    /// How long each quote stays before the next one, in milliseconds.
    #[prop(default = DEFAULT_DURATION_MS)]
    duration_ms: f64,
    /// Says the quotes are made up. Leave it out for real ones.
    #[prop(into, optional)]
    note: Option<String>,
    #[prop(into, default = "Quotes".to_string())] label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root_ref = NodeRef::<Div>::new();
    let hint_id = use_id();
    let index = RwSignal::new(0_isize);
    let is_paused = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let is_in_view = use_in_view(root_ref, IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let count = quotes.len();
    if count == 0 {
        return view! {
            <p class="hairline-border border-foreground/20 text-muted-foreground flex h-40 w-full items-center justify-center rounded-xl border-dashed text-[13px]">
                "No quotes yet"
            </p>
        }
        .into_any();
    }
    let all = StoredValue::new(quotes);
    let active_index = Signal::derive(move || wrap_index(index.get(), count));
    let quote = Signal::derive(move || all.with_value(|quotes| quotes[active_index.get()]));
    let is_running = Signal::derive(move || {
        let is_on_screen = is_in_view.get() && is_visible.get();
        is_on_screen && !is_paused.get()
    });
    let can_play = Signal::derive(move || !should_reduce_motion.get());
    let rise = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let list = use_swap(quote, quote_key_of);
    let advance = Callback::new(move |_: ()| {
        let current = active_index.get_untracked() as isize;
        let stepped = current + 1;
        let next_index = wrap_index(stepped, count);
        index.set(next_index as isize);
    });
    // A person who steps is reading at their own pace: the story holds
    // until they play it again.
    let step = move |direction: isize| {
        let current = active_index.get_untracked() as isize;
        let stepped = current + direction;
        let next_index = wrap_index(stepped, count);
        let next_quote = all.with_value(|quotes| quotes[next_index]);
        let next_position = next_index + 1;
        index.set(next_index as isize);
        is_paused.set(true);
        let spoken = spoken_quote_of(&next_quote, next_position, count);
        announcement.set(spoken);
    };
    // Nothing changes under a keyboard that has just arrived: the story
    // holds, and Space plays it. Focus that moves inside the card changes
    // nothing.
    let hold_on_keyboard_focus = move |event: ev::FocusEvent| {
        if is_keyboard_arrival(&event) {
            is_paused.set(true);
        }
    };
    let toggle_pause = move || {
        let will_pause = !is_paused.get_untracked();
        is_paused.set(will_pause);
        let message = paused_message_of(will_pause);
        announcement.set(message.to_string());
    };
    let step_from_side = move |event: ev::MouseEvent| {
        if is_on_control(event.target()) {
            return;
        }
        let Some(target) = event.current_target() else {
            return;
        };
        let Some(card) = target.dyn_ref::<Element>() else {
            return;
        };
        let bounds = card.get_bounding_client_rect();
        let half = bounds.width() / 2.0;
        let middle = bounds.left() + half;
        let pointer_x = f64::from(event.client_x());
        if pointer_x < middle {
            step(-1);
            return;
        }
        step(1);
    };
    let act_on_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let direction = side_step_of(&key);
        if direction != 0 {
            event.prevent_default();
            step(direction as isize);
            return;
        }
        let is_space = key == " ";
        let is_on_card = !is_on_control(event.target());
        let is_playable = can_play.get_untracked();
        let can_pause = is_space && is_on_card && is_playable;
        if can_pause {
            event.prevent_default();
            toggle_pause();
        }
    };
    let pause_click = Callback::new(move |_: ev::MouseEvent| toggle_pause());
    let pause_label = move || pause_label_of(is_paused.get());
    let swap_key = Signal::derive(move || is_paused.get().to_string());
    let keys_hint = move || keys_hint_of(can_play.get());
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, FOCUS_RING, &caller_classes])
    };
    let segments = (0..count)
        .map(|position| {
            view! {
                <StorySegment
                    position=position
                    active_position=active_index
                    is_still=should_reduce_motion
                    duration_ms=duration_ms
                    is_running=is_running
                    on_done=advance
                />
            }
        })
        .collect_view();
    let start_hint = cn(&[SIDE_HINT, "start-0.5"]);
    let end_hint = cn(&[SIDE_HINT, "end-0.5"]);
    let described_by = hint_id.clone();
    view! {
        <div
            node_ref=root_ref
            role="group"
            aria-roledescription="carousel"
            aria-label=label
            aria-describedby=described_by
            tabindex="0"
            on:click=step_from_side
            on:keydown=act_on_keys
            on:focusin=hold_on_keyboard_focus
            class=classes
        >
            <div class="flex h-7 items-center justify-between gap-2">
                <div class="flex min-w-0 items-center gap-2">
                    <span class="keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md">
                        <TextQuoteIcon class="size-3.5" />
                    </span>
                    {note.map(|text| view! { <SampleNote text=text class="truncate" /> })}
                </div>
                <Show when=move || can_play.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=pause_label
                        on_click=pause_click
                        class="text-muted-foreground -me-1.5"
                    >
                        <Swap swap_key=swap_key>
                            <Show when=move || is_paused.get()>
                                <PlayIcon />
                            </Show>
                            <Show when=move || !is_paused.get()>
                                <PauseIcon />
                            </Show>
                        </Swap>
                    </Button>
                </Show>
            </div>
            <div class="relative min-h-36">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <QuoteFigure quote=row.item presence=row.presence motion=rise />
                </For>
            </div>
            <div aria-hidden="true" class="flex gap-1">
                {segments}
            </div>
            <span aria-hidden="true" class=start_hint>
                <ChevronLeftIcon class="size-4" />
            </span>
            <span aria-hidden="true" class=end_hint>
                <ChevronRightIcon class="size-4" />
            </span>
            <span class="sr-only">
                <span id=hint_id>{keys_hint}</span>
                <button type="button" tabindex="-1" on:click=move |_| step(-1)>
                    "Previous quote"
                </button>
                <button type="button" tabindex="-1" on:click=move |_| step(1)>
                    "Next quote"
                </button>
            </span>
            <LiveRegion message=announcement />
        </div>
    }
    .into_any()
}

fn quotes() -> Vec<StoryQuote> {
    vec![
        StoryQuote {
            id: "board",
            text: "We stopped asking who is working on what. The board answers before the question comes up.",
            author: AMARA.name,
            role: AMARA.role,
            company: AMARA.company,
        },
        StoryQuote {
            id: "reviews",
            text: "Reviews used to wait for a meeting. Now a change gets read the hour it lands.",
            author: JONAS.name,
            role: JONAS.role,
            company: JONAS.company,
        },
        StoryQuote {
            id: "handoff",
            text: "The handoff notes come from the task itself, so a design review starts on the work.",
            author: MEI.name,
            role: MEI.role,
            company: MEI.company,
        },
        StoryQuote {
            id: "timeline",
            text: "Support reads the same timeline as engineering. One tool fewer to check before a reply.",
            author: RAFAEL.name,
            role: RAFAEL.role,
            company: RAFAEL.company,
        },
    ]
}

/// Customer quotes that play like stories, one bar segment per quote.
#[component]
pub fn Card05() -> impl IntoView {
    let box_ref = NodeRef::<Div>::new();
    use_kept_height(box_ref);
    view! {
        <div node_ref=box_ref class="min-h-[15.5rem] w-full max-w-[22rem]">
            <StoryQuotes quotes=quotes() note="Sample quote" />
        </div>
    }
}
