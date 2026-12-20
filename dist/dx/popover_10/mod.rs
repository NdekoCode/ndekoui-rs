use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::focus_trap::InitialFocusTarget;
use ndekoui_dioxus::icons::SmileIcon;
use ndekoui_dioxus::popover::{
    Align, InteractionType, OpenChangeReason, PopoverPopup, PopoverPortal, PopoverPositioner,
    PopoverRoot, PopoverTrigger, Side,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::emoji_data::{Cell, EmojiItem, matching_emoji};
use self::parts::emoji_field::{EmojiField, use_emoji_field_handle};
use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::hold;
use crate::components::recipes::POPUP_TRANSITION;
use crate::components::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;

const FLIGHT_SIZE_PX: f64 = 36.0;

const INITIAL_TEXT: &str = "Great work on the launch ";

const PARTY: &str = "\u{1F389}";

const ROCKET: &str = "\u{1F680}";

const HEART: &str = "\u{2764}\u{FE0F}";

const GHOST: &str = "bg-foreground/60 pointer-events-none absolute top-[7px] left-0 h-[18px] w-px";

const TRIGGER: &str = "text-muted-foreground hover:text-foreground absolute end-0.5 top-0.5 size-7";

const POPUP: &str = "surface-raised flex w-[18.5rem] flex-col items-center gap-2 rounded-xl p-3 text-[13px] outline-none";

const FLYING: &str =
    "pointer-events-none absolute top-0 left-0 z-[70] flex items-center justify-center text-xl";

/// Finds the message field inside the piece.
const MESSAGE_FIELD: &str = "input[aria-label=\"Message\"]";

const CLOSE: &str = "close";

/// Where the caret stands inside an input: after its padding and border,
/// past the text before it measured on a canvas, less what it scrolled.
const CARET_OFFSET: &str = r#"
function caretOffsetOf(input, caret) {
  const style = getComputedStyle(input);
  const left = parseFloat(style.paddingLeft) + parseFloat(style.borderLeftWidth);
  const top = parseFloat(style.borderTopWidth);
  const context = document.createElement("canvas").getContext("2d");
  let width = 0;
  if (context) {
    context.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    width = context.measureText(input.value.slice(0, caret)).width;
  }
  return { x: left + width - input.scrollLeft, y: top + input.clientHeight / 2 };
}
"#;

/// Puts the ghost caret of the piece the sent selector finds where the
/// sent caret stands.
const PLACE_GHOST: &str = r#"
const [rootSelector, caret] = await dioxus.recv();
const root = document.querySelector(rootSelector);
const input = root?.querySelector('input[aria-label="Message"]');
const ghost = input?.parentElement?.querySelector(":scope > span");
if (input && ghost) {
  const { x } = caretOffsetOf(input, caret);
  ghost.style.transform = `translateX(${x}px)`;
}
"#;

/// Sends the flight of an emoji from the centre of its button to the
/// caret, in the coordinates of the piece, or null.
const FLIGHT_PATH: &str = r#"
const [rootSelector, buttonSelector, caret] = await dioxus.recv();
const root = document.querySelector(rootSelector);
const input = root?.querySelector('input[aria-label="Message"]');
const button = document.querySelector(buttonSelector);
if (!root || !input || !button) {
  dioxus.send(null);
  return;
}
const rootBox = root.getBoundingClientRect();
const inputBox = input.getBoundingClientRect();
const source = button.getBoundingClientRect();
const offset = caretOffsetOf(input, caret);
dioxus.send([
  source.left + source.width / 2 - rootBox.left,
  source.top + source.height / 2 - rootBox.top,
  inputBox.left + offset.x - rootBox.left,
  inputBox.top + offset.y - rootBox.top,
]);
"#;

/// Flies an emoji from its start to just after the caret over 420ms, and
/// says when it landed.
const FLY: &str = r#"
const [mark, startX, startY, endX, endY] = await dioxus.recv();
const element = document.querySelector(`[data-ndekoui-flight="${mark}"]`);
if (!element) {
  return;
}
const animation = element.animate(
  [
    { transform: `translate(${startX}px, ${startY}px) scale(1.5)` },
    { transform: `translate(${endX}px, ${endY}px) scale(0.65)` },
  ],
  { duration: 420, easing: "cubic-bezier(0.23, 1, 0.32, 1)", fill: "forwards" }
);
animation.onfinish = () => dioxus.send(true);
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
}
animation.cancel();
"#;

/// Sends the caret of the field the sent selector finds, in UTF-16 units.
const READ_CARET: &str = r#"
const selector = await dioxus.recv();
const field = document.querySelector(selector);
dioxus.send(field ? field.selectionStart : null);
"#;

/// Where the landing sits past the caret, in pixels.
const LANDING_GAP_PX: f64 = 8.0;

/// The message and where its caret stands, in UTF-16 units as the input
/// counts them.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    text: String,
    caret: usize,
}

/// An emoji flying from the field to the caret, in the coordinates of the
/// piece.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    id: u32,
    glyph: &'static str,
    from: Cell,
    to: Cell,
}

fn rest_draft() -> Draft {
    let text = INITIAL_TEXT.to_string();
    let caret = INITIAL_TEXT.encode_utf16().count();
    Draft { text, caret }
}

/// The byte where a caret stands, from its place in UTF-16 units.
fn byte_of(text: &str, caret: usize) -> usize {
    let mut units = 0;
    for (byte, character) in text.char_indices() {
        if units >= caret {
            return byte;
        }
        units += character.len_utf16();
    }
    text.len()
}

fn with_inserted(draft: &Draft, glyph: &str) -> Draft {
    let at = byte_of(&draft.text, draft.caret);
    let (before, after) = draft.text.split_at(at);
    let text = format!("{before}{glyph}{after}");
    let caret = draft.caret + glyph.encode_utf16().count();
    Draft { text, caret }
}

fn place_ghost(root: String, caret: usize) {
    let source = format!("{CARET_OFFSET}{PLACE_GHOST}");
    let script = document::eval(&source);
    let _ = script.send((root, caret));
}

/// The flight from the button the selector finds to the caret, when the
/// page can measure both.
async fn flight_path_of(root: String, button: String, caret: usize) -> Option<(Cell, Cell)> {
    let source = format!("{CARET_OFFSET}{FLIGHT_PATH}");
    let mut script = document::eval(&source);
    let sent = script.send((root, button, caret));
    if sent.is_err() {
        return None;
    }
    let answer = script.recv::<Option<[f64; 4]>>().await;
    let [from_x, from_y, to_x, to_y] = answer.ok().flatten()?;
    let from = Cell {
        x: from_x,
        y: from_y,
    };
    let to = Cell { x: to_x, y: to_y };
    Some((from, to))
}

/// The caret of the field the selector finds, when the page can tell.
async fn caret_of(selector: String) -> Option<usize> {
    let script = document::eval(READ_CARET);
    let sent = script.send(selector);
    if sent.is_err() {
        return None;
    }
    let answer = script.join::<Option<usize>>().await;
    answer.ok().flatten()
}

async fn land_on_finish(
    mut script: Eval,
    on_landed: Callback<(u32, &'static str)>,
    flight: Flight,
) {
    loop {
        let received = script.recv::<bool>().await;
        match received {
            Ok(_) => {
                on_landed.call((flight.id, flight.glyph));
                return;
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// Follows the caret of the message field the selector finds, as the
/// person moves it.
fn keep_caret(selector: Option<String>, draft: Signal<Draft>) {
    let Some(selector) = selector else {
        return;
    };
    spawn(async move {
        let Some(caret) = caret_of(selector).await else {
            return;
        };
        let is_same = draft.peek().caret == caret;
        if is_same {
            return;
        }
        let mut kept = draft;
        kept.write().caret = caret;
    });
}

fn close(script: CopyValue<Option<Eval>>) {
    let stored = script.try_peek();
    let Ok(stored) = stored else {
        return;
    };
    let Some(opened) = *stored else {
        return;
    };
    let _ = opened.send(CLOSE);
}

/// A message field with an emoji picker. Its emoji sit in a round field
/// that a drag throws and the arrow keys walk; a picked emoji flies from
/// the field to the caret and lands in the text there.
#[component]
pub fn Popover10() -> Element {
    let mut draft = use_signal(rest_draft);
    let mut query = use_signal(String::new);
    let mut is_open = use_signal(|| true);
    let mut focuses_on_open = use_signal(|| false);
    let mut is_focused = use_signal(|| false);
    let mut flights = use_signal(Vec::<Flight>::new);
    let mut announcement = use_signal(String::new);
    let mut flight_count = use_hook(|| CopyValue::new(0_u32));
    let search_id = use_id();
    let field = use_emoji_field_handle();
    let should_reduce_motion = use_prefers_reduced_motion();
    let items = matching_emoji(&query());
    let shows_ghost = is_open() && !is_focused();
    let typing = TypingOptions {
        start_after: 300.0,
        character_ms: 110.0,
    };
    let mut steps = vec![
        AutoplayStep::new(2600.0, move || field.glide_to(PARTY)),
        AutoplayStep::new(1100.0, move || field.pick(PARTY)),
        AutoplayStep::new(1900.0, move || field.glide_to(ROCKET)),
        AutoplayStep::new(1100.0, move || field.pick(ROCKET)),
        AutoplayStep::new(1700.0, hold),
    ];
    steps.extend(typing_steps("heart", move |typed| query.set(typed), typing));
    steps.push(AutoplayStep::new(1100.0, move || field.pick(HEART)));
    steps.push(AutoplayStep::new(1600.0, move || query.set(String::new())));
    steps.push(AutoplayStep::new(1800.0, hold));
    let start_over = move || {
        draft.set(rest_draft());
        query.set(String::new());
        flights.set(Vec::new());
        is_open.set(true);
    };
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(start_over);
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let root = autoplay
        .mark()
        .map(|mark| format!("[data-ndekoui-autoplay=\"{mark}\"]"));
    let input_selector = root.as_ref().map(|root| format!("{root} {MESSAGE_FIELD}"));
    let current_draft = draft();
    // Places the ghost caret, shown while the popover holds the focus.
    use_effect(use_reactive(
        (&current_draft, &shows_ghost, &root),
        move |(current, shows, root)| {
            let Some(root) = root else {
                return;
            };
            if !shows {
                return;
            }
            place_ghost(root, current.caret);
        },
    ));
    let land = use_callback(move |(id, glyph): (u32, &'static str)| {
        flights.write().retain(|flight| flight.id != id);
        let current = draft.cloned();
        draft.set(with_inserted(&current, glyph));
    });
    let change_open = use_callback(move |(next, _reason): (bool, OpenChangeReason)| {
        if next {
            focuses_on_open.set(true);
        }
        is_open.set(next);
    });
    let flight_root = root.clone();
    let pick_from_field = move |(item, button): (EmojiItem, String)| {
        if !autoplay.is_autoplaying() {
            announcement.set(format!("{} added to the message", item.name));
        }
        let reduces_motion = should_reduce_motion();
        let root = flight_root.clone().filter(|_| !reduces_motion);
        let Some(root) = root else {
            let current = draft.cloned();
            draft.set(with_inserted(&current, item.glyph));
            return;
        };
        spawn(async move {
            let caret = draft.peek().caret;
            let path = flight_path_of(root, button, caret).await;
            let Some((from, to)) = path else {
                let current = draft.cloned();
                draft.set(with_inserted(&current, item.glyph));
                return;
            };
            let id = flight_count.cloned() + 1;
            flight_count.set(id);
            let flight = Flight {
                id,
                glyph: item.glyph,
                from,
                to,
            };
            flights.write().push(flight);
        });
    };
    let changed_field = input_selector.clone();
    let change_message = move |text: String| {
        let caret = text.encode_utf16().count();
        draft.set(Draft { text, caret });
        keep_caret(changed_field.clone(), draft);
    };
    let keyed_field = input_selector.clone();
    let clicked_field = input_selector;
    let focused_search = search_id.clone();
    let focus_search_on_open = use_callback(move |_: Option<InteractionType>| {
        let focuses = *focuses_on_open.peek();
        if !focuses {
            return InitialFocusTarget::Unchanged;
        }
        InitialFocusTarget::Element(focused_search.clone())
    });
    let reach_field_from_search = move |event: KeyboardEvent| {
        if event.key() != Key::ArrowDown {
            return;
        }
        event.prevent_default();
        field.focus_first();
    };
    let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_look, TRIGGER]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);
    let shown_flights = flights();
    rsx! {
        div {
            class: "relative min-h-[27rem] w-full max-w-xs",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            PopoverRoot { open: is_open(), on_open_change: change_open,
                div { class: "relative",
                    Input {
                        "aria-label": "Message",
                        value: current_draft.text.clone(),
                        on_value_change: change_message,
                        onkeyup: move |_| keep_caret(keyed_field.clone(), draft),
                        onclick: move |_| keep_caret(clicked_field.clone(), draft),
                        onfocus: move |_| is_focused.set(true),
                        onblur: move |_| is_focused.set(false),
                        autocomplete: "off",
                        class: "pe-10",
                    }
                    if shows_ghost {
                        span { "aria-hidden": "true", class: GHOST }
                    }
                    PopoverTrigger {
                        class: trigger_class,
                        "data-slot": "button",
                        "aria-label": "Add an emoji",
                        SmileIcon { class: "size-4" }
                    }
                }
                if let Some(container) = root.clone() {
                    PopoverPortal { container,
                        PopoverPositioner {
                            side: Side::Bottom,
                            align: Align::End,
                            side_offset: 8.0,
                            class: "z-50",
                            PopoverPopup {
                                initial_focus: focus_search_on_open,
                                final_focus: focuses_on_open(),
                                "aria-label": "Emoji",
                                class: popup_class,
                                Input {
                                    id: search_id,
                                    r#type: "search",
                                    "aria-label": "Search emoji",
                                    placeholder: "Search emoji",
                                    value: query(),
                                    on_value_change: move |typed: String| query.set(typed),
                                    onkeydown: reach_field_from_search,
                                    autocomplete: "off",
                                }
                                EmojiField {
                                    items,
                                    query: query(),
                                    on_pick: pick_from_field,
                                    handle: field,
                                }
                                p { class: "text-muted-foreground text-xs",
                                    "Drag to move, tap or press Enter to add"
                                }
                            }
                        }
                    }
                }
            }
            for flight in shown_flights {
                FlyingEmoji { key: "{flight.id}", flight, on_landed: land }
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// An emoji on its way from the field to the caret, landing after 420ms.
#[component]
fn FlyingEmoji(flight: Flight, on_landed: Callback<(u32, &'static str)>) -> Element {
    let mark = use_id();
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let half = FLIGHT_SIZE_PX / 2.0;
    let start_x = flight.from.x - half;
    let start_y = flight.from.y - half;
    // Effects run after mount, and never on the server.
    let flown = mark.clone();
    use_effect(move || {
        let landing_x = flight.to.x + LANDING_GAP_PX - half;
        let landing_y = flight.to.y - half;
        let opened = document::eval(FLY);
        let _ = opened.send((flown.clone(), start_x, start_y, landing_x, landing_y));
        let mut stored = script;
        stored.set(Some(opened));
        spawn(land_on_finish(opened, on_landed, flight));
    });
    use_drop(move || close(script));
    let style = format!("width:36px;height:36px;transform:translate({start_x}px, {start_y}px)");
    rsx! {
        span {
            "aria-hidden": "true",
            "data-ndekoui-flight": mark,
            class: FLYING,
            style,
            "{flight.glyph}"
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
