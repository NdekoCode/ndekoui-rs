use std::rc::Rc;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronLeftIcon, ChevronRightIcon, PauseIcon, PlayIcon, TextQuoteIcon,
};
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::visibility::use_document_visible;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::motion_presets::rise_presence_of;
use crate::components::recipes::FOCUS_RING;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::live_region::LiveRegion;

use self::parts::deck::wrap_index;
use self::parts::keys::{side_step_of, use_in_view, use_keyboard_arrival};
use self::parts::people::{AMARA, JONAS, MEI, RAFAEL};
use self::parts::sample_note::SampleNote;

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

const EMPTY: &str = "transform:scaleX(0)";

const FILL: &str = "bg-foreground block h-full origin-left rounded-full";

const SIDE_HINT: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 flex items-center opacity-0 transition-opacity duration-150 group-hover/story:opacity-100 group-focus-visible/story:opacity-100";

const ROOT: &str = "group/story bg-card hairline-ring ring-border relative flex w-full cursor-pointer flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The share of the card on screen that runs the story.
const IN_VIEW_AMOUNT: f64 = 0.3;

/// Where the scripts take the mark of the bar they fill.
const MARK_SLOT: &str = "__MARK__";

const DURATION_SLOT: &str = "__DURATION__";

const RUNNING_SLOT: &str = "__RUNNING__";

const ORDER_SLOT: &str = "__ORDER__";

/// Fills the bar as the browser's own animation, running or paused, and
/// sends `true` once it is full. Any message cancels it.
const START_FILL: &str = r#"
const bar = document.querySelector(`[data-ndekoui-fill="__MARK__"]`);
if (!bar?.animate) {
  return;
}
const fill = bar.animate(
  [{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }],
  { duration: __DURATION__, easing: "linear", fill: "forwards" }
);
fill.pause();
if (__RUNNING__) {
  fill.play();
}
fill.onfinish = () => dioxus.send(true);
bar.__ndekouiFill = fill;
await dioxus.recv();
fill.cancel();
"#;

/// Plays or pauses the fill of the bar where it stopped.
const TURN_FILL: &str = r#"
const bar = document.querySelector(`[data-ndekoui-fill="__MARK__"]`);
bar?.__ndekouiFill?.__ORDER__();
"#;

/// Cancels the fill when the segment that started it goes away.
struct FillWatch {
    watch: Eval,
}

impl Drop for FillWatch {
    fn drop(&mut self) {
        // Any message cancels the fill, and a page already gone has
        // nothing left to cancel.
        let _ = self.watch.send(false);
    }
}

fn order_of(is_running: bool) -> &'static str {
    if is_running {
        return "play";
    }
    "pause"
}

async fn follow_fill(mark: String, duration_ms: f64, is_running: bool, on_done: EventHandler<()>) {
    let duration = duration_ms.to_string();
    let running = is_running.to_string();
    let script = START_FILL.replace(MARK_SLOT, &mark);
    let script = script.replace(DURATION_SLOT, &duration);
    let script = script.replace(RUNNING_SLOT, &running);
    let watch = document::eval(&script);
    let mut fill = FillWatch { watch };
    loop {
        let received = fill.watch.recv::<bool>().await;
        if received.is_err() {
            break;
        }
        on_done.call(());
    }
}

fn turn_fill(mark: &str, is_running: bool) {
    let order = order_of(is_running);
    let script = TURN_FILL.replace(MARK_SLOT, mark);
    let script = script.replace(ORDER_SLOT, order);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

fn mark_once_mounted(mark: &str, is_mounted: bool) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(mark.to_string())
}

/// The segment of the quote on screen. The browser fills it by itself, so
/// the clock of the story costs no render: it is paused and resumed where
/// it stopped, and it says when it is full.
#[component]
fn ActiveFill(duration_ms: f64, is_running: bool, on_done: EventHandler<()>) -> Element {
    let mark = use_id();
    let mut is_mounted = use_signal(|| false);
    let mut has_started = use_hook(|| CopyValue::new(false));
    let fill_mark = mark_once_mounted(&mark, is_mounted());
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|is_running| {
        if !is_mounted() {
            return;
        }
        if has_started.cloned() {
            turn_fill(&mark, is_running);
            return;
        }
        has_started.set(true);
        let started = mark.clone();
        spawn(follow_fill(started, duration_ms, is_running, on_done));
    }));
    rsx! {
        span {
            style: EMPTY,
            class: FILL,
            "data-ndekoui-fill": fill_mark,
            onmounted: move |_| is_mounted.set(true),
        }
    }
}

/// One segment of the story's bar: full for a quote already read, filling
/// for the quote on screen.
#[component]
fn StorySegment(
    position: usize,
    active_position: usize,
    /// Nothing fills by itself: the segment of the quote on screen is drawn
    /// full.
    is_still: bool,
    duration_ms: f64,
    is_running: bool,
    on_done: EventHandler<()>,
) -> Element {
    let is_active = position == active_position;
    let is_past = position < active_position;
    let is_held_full = is_active && is_still;
    let is_full = is_past || is_held_full;
    let is_filling = is_active && !is_still;
    rsx! {
        span { class: "bg-foreground/10 block h-1 flex-1 overflow-hidden rounded-full",
            if is_full {
                span { class: FILL }
            }
            if is_filling {
                ActiveFill { duration_ms, is_running, on_done }
            }
        }
    }
}

/// The quote on screen, rising in as the one before leaves.
#[component]
fn QuoteFigure(quote: StoryQuote, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        figure {
            class: "flex min-h-36 flex-col justify-between gap-4",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            blockquote { class: "text-base leading-6 font-medium text-balance", "{quote.text}" }
            figcaption { class: "flex items-center gap-2.5",
                Avatar { seed: quote.author.to_string() }
                span { class: "min-w-0",
                    span { class: "block truncate text-[13px] font-medium", "{quote.author}" }
                    span { class: "text-muted-foreground flex flex-wrap items-center gap-x-1.5 text-xs",
                        span { class: "truncate", "{quote.role}" }
                        span { class: "flex min-w-0 items-center gap-1.5",
                            CompanyMark {
                                seed: quote.company.to_string(),
                                size: CompanyMarkSize::Sm,
                            }
                            span { class: "truncate", "{quote.company}" }
                        }
                    }
                }
            }
        }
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

fn is_space(key: &Key) -> bool {
    *key == Key::Character(" ".to_string())
}

/// The side of the card a click lands on: -1 for the left half, 1 for the
/// right one.
async fn side_of(card: Option<Rc<MountedData>>, pointer_x: f64) -> Option<isize> {
    let card = card?;
    let bounds = card.get_client_rect().await.ok()?;
    let half = bounds.size.width / 2.0;
    let middle = bounds.origin.x + half;
    if pointer_x < middle {
        return Some(-1);
    }
    Some(1)
}

/// Quotes that follow one another like stories: a bar fills under each
/// one, a click on a side or an arrow key steps, and Space pauses. The
/// story runs only while the card is on screen.
#[component]
fn StoryQuotes(
    quotes: Vec<StoryQuote>,
    /// How long each quote stays before the next one, in milliseconds.
    #[props(default = DEFAULT_DURATION_MS)]
    duration_ms: f64,
    /// Says the quotes are made up. Leave it out for real ones.
    #[props(into)]
    note: Option<String>,
    #[props(into, default = "Quotes".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let hint_id = use_id();
    let mut index = use_signal(|| 0_isize);
    let mut is_paused = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let mut root = use_signal(|| None::<Rc<MountedData>>);
    let card_selector = format!("[aria-describedby=\"{hint_id}\"]");
    let is_in_view = use_in_view(card_selector.clone(), IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Nothing changes under a keyboard that has just arrived: the story
    // holds, and Space plays it. Focus that moves inside the card changes
    // nothing.
    let hold = use_callback(move |_: ()| is_paused.set(true));
    use_keyboard_arrival(card_selector, hold);
    let count = quotes.len();
    let active_index = wrap_index(index(), count);
    let stepped_quotes = quotes.clone();
    // A person who steps is reading at their own pace: the story holds
    // until they play it again.
    let step = use_callback(move |direction: isize| {
        let current = wrap_index(*index.peek(), count) as isize;
        let stepped = current + direction;
        let next_index = wrap_index(stepped, count);
        let next_position = next_index + 1;
        index.set(next_index as isize);
        is_paused.set(true);
        let Some(next_quote) = stepped_quotes.get(next_index) else {
            return;
        };
        let spoken = spoken_quote_of(next_quote, next_position, count);
        announcement.set(spoken);
    });
    let toggle_pause = use_callback(move |_: ()| {
        let will_pause = !*is_paused.peek();
        is_paused.set(will_pause);
        let message = paused_message_of(will_pause);
        announcement.set(message.to_string());
    });
    let Some(quote) = quotes.get(active_index).copied() else {
        return rsx! {
            p { class: "hairline-border border-foreground/20 text-muted-foreground flex h-40 w-full items-center justify-center rounded-xl border-dashed text-[13px]",
                "No quotes yet"
            }
        };
    };
    let list = use_swap(&quote, quote_key_of);
    let rows = list.rows();
    let paused = is_paused();
    let reduces_motion = should_reduce_motion();
    let is_on_screen = is_in_view() && is_visible();
    let is_running = is_on_screen && !paused;
    let can_play = !reduces_motion;
    let keys_hint = keys_hint_of(can_play);
    let rise = rise_presence_of(reduces_motion);
    let advance = move |_: ()| {
        let current = active_index as isize;
        let stepped = current + 1;
        let next_index = wrap_index(stepped, count);
        index.set(next_index as isize);
    };
    // A control inside the card answers its own clicks and does not step.
    let step_from_side = move |event: MouseEvent| {
        let pointer_x = event.client_coordinates().x;
        let card = root.cloned();
        spawn(async move {
            let side = side_of(card, pointer_x).await;
            let Some(direction) = side else {
                return;
            };
            step.call(direction);
        });
    };
    let act_on_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let direction = side_step_of(&key);
        if direction != 0 {
            event.prevent_default();
            step.call(direction as isize);
            return;
        }
        let can_pause = is_space(&key) && can_play;
        if can_pause {
            event.prevent_default();
            toggle_pause.call(());
        }
    };
    // Space on the button presses it, and must not reach the card.
    let keep_space = move |event: KeyboardEvent| {
        if is_space(&event.key()) {
            event.stop_propagation();
        }
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, FOCUS_RING, &caller_classes]);
    let start_hint = cn(&[SIDE_HINT, "start-0.5"]);
    let end_hint = cn(&[SIDE_HINT, "end-0.5"]);
    let swap_key = paused.to_string();
    let described_by = hint_id.clone();
    rsx! {
        div {
            role: "group",
            "aria-roledescription": "carousel",
            "aria-label": label,
            "aria-describedby": described_by,
            tabindex: "0",
            onclick: step_from_side,
            onkeydown: act_on_keys,
            onmounted: move |event| root.set(Some(event.data())),
            class: classes,
            div { class: "flex h-7 items-center justify-between gap-2",
                div { class: "flex min-w-0 items-center gap-2",
                    span { class: "keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md",
                        TextQuoteIcon { class: "size-3.5" }
                    }
                    if let Some(text) = note {
                        SampleNote { text, class: "truncate" }
                    }
                }
                if can_play {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: pause_label_of(paused),
                        onclick: move |event: MouseEvent| {
                            event.stop_propagation();
                            toggle_pause.call(());
                        },
                        onkeydown: keep_space,
                        class: "text-muted-foreground -me-1.5",
                        Swap { swap_key,
                            if paused {
                                PlayIcon {}
                            }
                            if !paused {
                                PauseIcon {}
                            }
                        }
                    }
                }
            }
            div { class: "relative min-h-36",
                for row in rows {
                    QuoteFigure {
                        key: "{row.key}",
                        quote: row.item,
                        presence: row.presence,
                        motion: rise,
                    }
                }
            }
            div { "aria-hidden": "true", class: "flex gap-1",
                for (position, candidate) in quotes.iter().enumerate() {
                    StorySegment {
                        key: "{candidate.id}",
                        position,
                        active_position: active_index,
                        is_still: reduces_motion,
                        duration_ms,
                        is_running,
                        on_done: advance,
                    }
                }
            }
            span { "aria-hidden": "true", class: start_hint,
                ChevronLeftIcon { class: "size-4" }
            }
            span { "aria-hidden": "true", class: end_hint,
                ChevronRightIcon { class: "size-4" }
            }
            span { class: "sr-only",
                span { id: hint_id, "{keys_hint}" }
                button {
                    r#type: "button",
                    tabindex: "-1",
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        step.call(-1);
                    },
                    "Previous quote"
                }
                button {
                    r#type: "button",
                    tabindex: "-1",
                    onclick: move |event: MouseEvent| {
                        event.stop_propagation();
                        step.call(1);
                    },
                    "Next quote"
                }
            }
            LiveRegion { message: announcement() }
        }
    }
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
pub fn Card05() -> Element {
    let kept = use_kept_height();
    rsx! {
        div {
            class: "min-h-[15.5rem] w-full max-w-[22rem]",
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| kept.on_mounted(event),
            StoryQuotes { quotes: quotes(), note: "Sample quote" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
