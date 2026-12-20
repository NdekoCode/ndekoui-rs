use leptos::ev;
use leptos::html::{Div, Input as InputElement, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use leptos::web_sys::{Element, HtmlElement, HtmlInputElement};
use ndekoui_leptos::focus_trap::InitialFocusTarget;
use ndekoui_leptos::icons::SmileIcon;
use ndekoui_leptos::popover::{
    Align, InteractionType, OpenChangeReason, PopoverPopup, PopoverPortal, PopoverPositioner,
    PopoverRoot, PopoverTrigger, Side,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::emoji_data::{Cell, EmojiItem, matching_emoji};
use super::parts::emoji_field::{EmojiField, EmojiFieldHandle};
use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::recipes::POPUP_TRANSITION;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

const FLIGHT_MS: f64 = 420.0;

const FLIGHT_SIZE_PX: f64 = 36.0;

const FLIGHT_START_SCALE: f64 = 1.5;

const FLIGHT_END_SCALE: f64 = 0.65;

const LANDING_GAP_PX: f64 = 8.0;

const FLIGHT_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const INITIAL_TEXT: &str = "Great work on the launch ";

const PARTY: &str = "\u{1F389}";

const ROCKET: &str = "\u{1F680}";

const HEART: &str = "\u{2764}\u{FE0F}";

const GHOST: &str = "bg-foreground/60 pointer-events-none absolute top-[7px] left-0 h-[18px] w-px";

const TRIGGER: &str = "text-muted-foreground hover:text-foreground absolute end-0.5 top-0.5 size-7";

const POPUP: &str = "surface-raised flex w-[18.5rem] flex-col items-center gap-2 rounded-xl p-3 text-[13px] outline-none";

const FLYING: &str =
    "pointer-events-none absolute top-0 left-0 z-[70] flex items-center justify-center text-xl";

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

fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// `element.animate(keyframes, options)`, both written as JSON. It is
/// `None` when the page refuses them.
fn animate(element: &Element, keyframes: &str, options: &str) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

fn cancel(animation: &JsValue) {
    let Some(cancel) = method_of(animation, "cancel") else {
        return;
    };
    let _ = cancel.call0(animation);
}

fn pixels_of(style: &web_sys::CssStyleDeclaration, name: &str) -> f64 {
    let value = style.get_property_value(name).unwrap_or_default();
    let number = value.trim_end_matches("px");
    number.parse().unwrap_or(0.0)
}

/// How wide `text` is in the input's font, measured on a canvas.
fn measured_width_of(input: &Element, text: &str) -> Option<f64> {
    let style = window().get_computed_style(input).ok()??;
    let weight = style.get_property_value("font-weight").ok()?;
    let size = style.get_property_value("font-size").ok()?;
    let family = style.get_property_value("font-family").ok()?;
    let font = format!("{weight} {size} {family}");
    let canvas = document().create_element("canvas").ok()?;
    let canvas = JsValue::from(canvas);
    let get_context = method_of(&canvas, "getContext")?;
    let kind = JsValue::from_str("2d");
    let context = get_context.call1(&canvas, &kind).ok()?;
    if context.is_null() {
        return None;
    }
    let font_key = JsValue::from_str("font");
    let font_value = JsValue::from_str(&font);
    Reflect::set(&context, &font_key, &font_value).ok()?;
    let measure_text = method_of(&context, "measureText")?;
    let measured = JsValue::from_str(text);
    let metrics = measure_text.call1(&context, &measured).ok()?;
    let width_key = JsValue::from_str("width");
    let width = Reflect::get(&metrics, &width_key).ok()?;
    width.as_f64()
}

/// Where the caret stands inside the input: after its padding and border,
/// past the text before it, less what the input scrolled.
fn caret_offset_of(input: &HtmlInputElement, caret: usize) -> Cell {
    let Ok(Some(style)) = window().get_computed_style(input) else {
        return Cell::default();
    };
    let padding_left = pixels_of(&style, "padding-left");
    let border_left = pixels_of(&style, "border-left-width");
    let left = padding_left + border_left;
    let top = pixels_of(&style, "border-top-width");
    let value = input.value();
    let end = byte_of(&value, caret);
    let before = &value[..end];
    let width = measured_width_of(input, before).unwrap_or(0.0);
    let scrolled = f64::from(input.scroll_left());
    let height = f64::from(input.client_height());
    Cell {
        x: left + width - scrolled,
        y: top + height / 2.0,
    }
}

/// The flight of an emoji from the centre of its button to the caret, in
/// the coordinates of the piece.
fn flight_path_of(
    input: NodeRef<InputElement>,
    root: NodeRef<Div>,
    caret: usize,
    source: Cell,
) -> Option<(Cell, Cell)> {
    let input = input.get_untracked()?;
    let root = root.get_untracked()?;
    let root_box = root.get_bounding_client_rect();
    let input_box = input.get_bounding_client_rect();
    let caret_offset = caret_offset_of(&input, caret);
    let from = Cell {
        x: source.x - root_box.left(),
        y: source.y - root_box.top(),
    };
    let to = Cell {
        x: input_box.left() + caret_offset.x - root_box.left(),
        y: input_box.top() + caret_offset.y - root_box.top(),
    };
    Some((from, to))
}

fn caret_of(input: NodeRef<InputElement>) -> Option<usize> {
    let input = input.get_untracked()?;
    let caret = input.selection_start().ok()??;
    usize::try_from(caret).ok()
}

/// A message field with an emoji picker. Its emoji sit in a round field
/// that a drag throws and the arrow keys walk; a picked emoji flies from
/// the field to the caret and lands in the text there.
#[component]
pub fn Popover10() -> impl IntoView {
    let draft = RwSignal::new(rest_draft());
    let query = RwSignal::new(String::new());
    let is_open = RwSignal::new(true);
    let focuses_on_open = RwSignal::new(false);
    let is_focused = RwSignal::new(false);
    let flights = RwSignal::new(Vec::<Flight>::new());
    let announcement = RwSignal::new(String::new());
    let input_ref = NodeRef::<InputElement>::new();
    let search_ref = NodeRef::<InputElement>::new();
    let ghost_ref = NodeRef::<Span>::new();
    let field = EmojiFieldHandle::default();
    let flight_count = StoredValue::new(0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let items = Memo::new(move |_| query.with(|typed| matching_emoji(typed)));
    let shows_ghost = move || {
        let is_blurred = !is_focused.get();
        is_open.get() && is_blurred
    };
    let land = Callback::new(move |(id, glyph): (u32, &'static str)| {
        flights.update(|current| current.retain(|flight| flight.id != id));
        draft.update(|current| *current = with_inserted(current, glyph));
    });
    // Places the ghost caret, shown while the popover holds the focus.
    Effect::new(move |_| {
        let caret = draft.with(|current| current.caret);
        let Some(ghost) = ghost_ref.get() else {
            return;
        };
        let Some(input) = input_ref.get() else {
            return;
        };
        let offset = caret_offset_of(&input, caret);
        let transform = format!("translateX({}px)", offset.x);
        let style = HtmlElement::style(&ghost);
        let _ = style.set_property("transform", &transform);
    });
    let change_open = Callback::new(move |(next, _reason): (bool, OpenChangeReason)| {
        if next {
            focuses_on_open.set(true);
        }
        is_open.set(next);
    });
    let start_over = move || {
        draft.set(rest_draft());
        query.set(String::new());
        flights.set(Vec::new());
        is_open.set(true);
    };
    let write_query = Callback::new(move |typed: String| query.set(typed));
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
    steps.extend(typing_steps("heart", write_query, typing));
    steps.push(AutoplayStep::new(1100.0, move || field.pick(HEART)));
    steps.push(AutoplayStep::new(1600.0, move || query.set(String::new())));
    steps.push(AutoplayStep::new(1800.0, hold));
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(start_over);
    let Autoplay {
        node_ref: root_ref,
        is_autoplaying,
        ..
    } = use_autoplay::<Div>(steps, options);
    use_kept_height(root_ref);
    let root_element = Signal::derive_local(move || {
        let root = root_ref.get();
        root.map(Element::from)
    });
    let insert = move |glyph: &'static str| {
        draft.update(|current| *current = with_inserted(current, glyph));
    };
    let launch = move |item: EmojiItem, source: Cell| {
        let reduces_motion = should_reduce_motion.get_untracked();
        let caret = draft.with_untracked(|current| current.caret);
        let path = flight_path_of(input_ref, root_ref, caret, source);
        let path = path.filter(|_| !reduces_motion);
        let Some((from, to)) = path else {
            insert(item.glyph);
            return;
        };
        flight_count.update_value(|count| *count += 1);
        let flight = Flight {
            id: flight_count.get_value(),
            glyph: item.glyph,
            from,
            to,
        };
        flights.update(|current| current.push(flight));
    };
    let pick_from_field = Callback::new(move |(item, source): (EmojiItem, Cell)| {
        launch(item, source);
        if !is_autoplaying.get_untracked() {
            announcement.set(format!("{} added to the message", item.name));
        }
    });
    let keep_caret = move || {
        let Some(caret) = caret_of(input_ref) else {
            return;
        };
        let is_same = draft.with_untracked(|current| current.caret == caret);
        if is_same {
            return;
        }
        draft.update(|current| current.caret = caret);
    };
    let change_message = move |text: String| {
        let length = text.encode_utf16().count();
        let caret = caret_of(input_ref).unwrap_or(length);
        draft.set(Draft { text, caret });
    };
    let focus_search_on_open = Callback::new(move |_: Option<InteractionType>| {
        if !focuses_on_open.get_untracked() {
            return InitialFocusTarget::Unchanged;
        }
        let Some(search) = search_ref.get_untracked() else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(search.into())
    });
    let reach_field_from_search = move |event: ev::KeyboardEvent| {
        if event.key() != "ArrowDown" {
            return;
        }
        event.prevent_default();
        field.focus_first();
    };
    let text = Signal::derive(move || draft.with(|current| current.text.clone()));
    let ghost = move || {
        shows_ghost().then(|| {
            view! { <span node_ref=ghost_ref aria-hidden="true" class=GHOST></span> }
        })
    };
    let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_look, TRIGGER]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);
    let popup_class = StoredValue::new(popup_class);
    view! {
        <div node_ref=root_ref class="relative min-h-[27rem] w-full max-w-xs">
            <PopoverRoot open=is_open on_open_change=change_open>
                <div class="relative">
                    <Input
                        node_ref=input_ref
                        attr:aria-label="Message"
                        value=text
                        on_value_change=change_message
                        on:select=move |_| keep_caret()
                        on:keyup=move |_| keep_caret()
                        on:mouseup=move |_| keep_caret()
                        on:focus=move |_| is_focused.set(true)
                        on:blur=move |_| is_focused.set(false)
                        attr:autocomplete="off"
                        class="pe-10"
                    />
                    {ghost}
                    <PopoverTrigger
                        class=trigger_class
                        attr:data-slot="button"
                        attr:aria-label="Add an emoji"
                    >
                        <SmileIcon class="size-4" />
                    </PopoverTrigger>
                </div>
                <PopoverPortal container=root_element>
                    <PopoverPositioner
                        side=Side::Bottom
                        align=Align::End
                        side_offset=8.0
                        class="z-50"
                    >
                        <PopoverPopup
                            initial_focus=focus_search_on_open
                            final_focus=focuses_on_open
                            attr:aria-label="Emoji"
                            class=popup_class.get_value()
                        >
                            <Input
                                node_ref=search_ref
                                attr:r#type="search"
                                attr:aria-label="Search emoji"
                                attr:placeholder="Search emoji"
                                value=query
                                on_value_change=move |typed: String| query.set(typed)
                                on:keydown=reach_field_from_search
                                attr:autocomplete="off"
                            />
                            <EmojiField
                                items=items
                                query=query
                                on_pick=pick_from_field
                                handle=field
                            />
                            <p class="text-muted-foreground text-xs">
                                "Drag to move, tap or press Enter to add"
                            </p>
                        </PopoverPopup>
                    </PopoverPositioner>
                </PopoverPortal>
            </PopoverRoot>
            <For each=move || flights.get() key=|flight| flight.id let:flight>
                <FlyingEmoji flight=flight on_landed=land />
            </For>
            <LiveRegion message=announcement />
        </div>
    }
}

/// An emoji on its way from the field to the caret, landing after 420ms.
#[component]
fn FlyingEmoji(flight: Flight, on_landed: Callback<(u32, &'static str)>) -> impl IntoView {
    let element_ref = NodeRef::<Span>::new();
    let running = StoredValue::new_local(None::<JsValue>);
    let half = FLIGHT_SIZE_PX / 2.0;
    let start_x = flight.from.x - half;
    let start_y = flight.from.y - half;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = element_ref.get() else {
            return;
        };
        let start = format!("translate({start_x}px, {start_y}px) scale({FLIGHT_START_SCALE})");
        let landing_x = flight.to.x + LANDING_GAP_PX - half;
        let landing_y = flight.to.y - half;
        let end = format!("translate({landing_x}px, {landing_y}px) scale({FLIGHT_END_SCALE})");
        let keyframes = format!(r#"[{{"transform":"{start}"}},{{"transform":"{end}"}}]"#);
        let options =
            format!(r#"{{"duration":{FLIGHT_MS},"easing":"{FLIGHT_EASING}","fill":"forwards"}}"#);
        let Some(animation) = animate(&element, &keyframes, &options) else {
            return;
        };
        let landed = Closure::once_into_js(move || on_landed.run((flight.id, flight.glyph)));
        let key = JsValue::from_str("onfinish");
        let _ = Reflect::set(&animation, &key, &landed);
        running.set_value(Some(animation));
    });
    on_cleanup(move || {
        let stopped = running.try_update_value(Option::take);
        let Some(Some(animation)) = stopped else {
            return;
        };
        cancel(&animation);
    });
    let style = format!("width:36px;height:36px;transform:translate({start_x}px, {start_y}px)");
    view! {
        <span node_ref=element_ref aria-hidden="true" class=FLYING style=style>
            {flight.glyph}
        </span>
    }
}
