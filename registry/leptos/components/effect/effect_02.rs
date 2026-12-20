use leptos::html::{A, Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, HtmlElement, PointerEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::avatar::Avatar;

use super::parts::follower::{Follower, FollowerOptions, create_follower};
use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

#[derive(Clone)]
struct Layers {
    surface: HtmlElement,
    media: HtmlElement,
    text: HtmlElement,
}

/// What a demonstration asks of a `ParallaxCard`.
#[derive(Clone, Copy)]
enum LeanRequest {
    Towards { across: f64, down: f64 },
    Rest,
}

type StoredLean = StoredValue<Option<(Follower, Layers)>, LocalStorage>;

const DEFAULT_DEPTH_PX: f64 = 12.0;

/// Each layer moves this share of the depth: the surface least, the text on
/// it a little more, the picture the whole depth.
const SURFACE_SHARE: f64 = 0.25;

const TEXT_SHARE: f64 = 0.25;

const PICTURE_SHARE: f64 = 0.75;

const LIFT_SCALE: f64 = 0.02;

/// A pointer is followed closely, a demonstration glides.
const POINTER_STIFFNESS: f64 = 420.0;

const DEMO_STIFFNESS: f64 = 90.0;

const PRECISION: f64 = 0.004;

/// Across, down and lift.
const LEAN_COUNT: usize = 3;

const AT_REST: [f64; 3] = [0.0, 0.0, 0.0];

const TOUCH: &str = "touch";

const FOCUS_VISIBLE: &str = ":focus-visible";

const CARD: &str = "focus-visible:ring-ring/25 focus-visible:ring-offset-background block w-full max-w-[18rem] rounded-xl transition-[scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] focus-visible:ring-offset-4 active:scale-[0.98]";

fn shift_of(away: f64, depth: f64, share: f64) -> f64 {
    let pixels = away * depth * share;
    hundredths_of(pixels)
}

fn set_transform(layer: &HtmlElement, transform: &str) {
    let style = layer.style();
    let _ = style.set_property("transform", transform);
}

fn move_layer(layer: &HtmlElement, away_x: f64, away_y: f64, depth: f64, share: f64) {
    let x = shift_of(away_x, depth, share);
    let y = shift_of(away_y, depth, share);
    let transform = format!("translate3d({x}px, {y}px, 0)");
    set_transform(layer, &transform);
}

fn is_at_rest(values: &[f64]) -> bool {
    values.iter().all(|value| *value == 0.0)
}

fn clear_layers(layers: &Layers) {
    set_transform(&layers.surface, "");
    set_transform(&layers.media, "");
    set_transform(&layers.text, "");
}

/// The card leans away from the pointer: every layer moves the other way,
/// the deeper ones further.
fn draw_lean(layers: &Layers, values: &[f64], depth: f64) {
    if is_at_rest(values) {
        clear_layers(layers);
        return;
    }
    let across = values[0];
    let down = values[1];
    let lift = values[2];
    let away_x = -across * 2.0;
    let away_y = -down * 2.0;
    let surface_x = shift_of(away_x, depth, SURFACE_SHARE);
    let surface_y = shift_of(away_y, depth, SURFACE_SHARE);
    let scale = 1.0 + lift * LIFT_SCALE;
    let rounded_scale = (scale * 10_000.0 + 0.5).floor() / 10_000.0;
    let transform = format!("translate3d({surface_x}px, {surface_y}px, 0) scale({rounded_scale})");
    set_transform(&layers.surface, &transform);
    move_layer(&layers.media, away_x, away_y, depth, PICTURE_SHARE);
    move_layer(&layers.text, away_x, away_y, depth, TEXT_SHARE);
}

fn within_card(share: f64) -> f64 {
    let at_least = share.max(-0.5);
    at_least.min(0.5)
}

/// The picture is larger than its frame by the furthest it travels, so its
/// edge never shows.
fn picture_style_of(picture: &str, depth: f64) -> String {
    let travel = (depth * PICTURE_SHARE).ceil();
    let bleed = travel + 2.0;
    let inset = -bleed;
    format!("background-image:url({picture});inset:{inset}px")
}

fn is_keyboard_focus_of(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    let matches = element.matches(FOCUS_VISIBLE);
    matches.unwrap_or(false)
}

fn stop_lean(lean: StoredLean) {
    let ended = lean.try_update_value(Option::take).flatten();
    let Some((follower, layers)) = ended else {
        return;
    };
    follower.stop();
    clear_layers(&layers);
}

/// Leans a `ParallaxCard` from outside, for a demonstration: make one with
/// `new` and hand it to the card's `handle`.
#[derive(Clone, Copy)]
struct ParallaxCardHandle {
    request: RwSignal<Option<LeanRequest>>,
}

impl ParallaxCardHandle {
    fn new() -> Self {
        let request = RwSignal::new(None);
        Self { request }
    }

    /// Leans the card as if the pointer stood at this place, in shares of
    /// the card from its centre, -0.5 to 0.5.
    fn lean_towards(&self, across: f64, down: f64) {
        let asked = LeanRequest::Towards { across, down };
        self.request.set(Some(asked));
    }

    fn rest(&self) {
        self.request.set(Some(LeanRequest::Rest));
    }
}

/// A link card to a travel story that leans away from the pointer, its
/// picture, surface and text at three depths.
#[component]
pub fn Effect02() -> impl IntoView {
    let card = ParallaxCardHandle::new();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(1100.0, move || card.lean_towards(-0.44, -0.38)),
        AutoplayStep::new(1300.0, move || card.lean_towards(0.42, -0.22)),
        AutoplayStep::new(1200.0, move || card.lean_towards(0.3, 0.4)),
        AutoplayStep::new(1200.0, move || card.rest()),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(move || card.rest())
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let is_demo_stopped = Memo::new(move |_| {
        let autoplaying = is_autoplaying.get();
        let hovered = is_hovered.get();
        !autoplaying && !hovered
    });
    // A lean the demonstration leaves when a person takes over settles
    // back: a keyboard has no pointer to undo it.
    Effect::new(move |_| {
        let stopped = is_demo_stopped.get();
        if stopped {
            card.rest();
        }
    });

    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full justify-center"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <ParallaxCard
                handle=card
                href="#"
                kicker="Travel journal · 6 min read"
                title="Walking the coast road at first light"
                picture="/images/scenes/scene-08.svg"
                author="Mara Lindqvist"
            />
        </div>
    }
}

/// A card that leans away from the pointer: its surface shifts a few pixels
/// and grows to 102% while the text and the picture move further, so they
/// read at three depths. One animation frame runs while it moves and none
/// at rest; it stays still under a finger and under reduced motion.
#[component]
fn ParallaxCard(
    #[prop(into)] href: String,
    #[prop(into)] title: String,
    /// A short line above the title: what the card opens and how long it
    /// takes.
    #[prop(into, optional)]
    kicker: Option<String>,
    /// The picture at the top of the card. It bleeds past the edges of its
    /// frame and travels the furthest.
    #[prop(into)]
    picture: String,
    /// Who wrote it. Their picture is drawn from their name.
    #[prop(into, optional)]
    author: Option<String>,
    /// How far the picture travels at the edge of the card, in pixels. The
    /// surface moves a quarter of it and the text half.
    #[prop(default = DEFAULT_DEPTH_PX)]
    depth: f64,
    /// Leans the card from outside, for a demonstration.
    #[prop(optional)]
    handle: Option<ParallaxCardHandle>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let card = NodeRef::<A>::new();
    let surface = NodeRef::<Span>::new();
    let media = NodeRef::<Span>::new();
    let text = NodeRef::<Span>::new();
    let lean: StoredLean = StoredValue::new_local(None);
    let focus_lift = StoredValue::new(0.0);
    let is_still = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(surface) = surface.get() else {
            return;
        };
        let Some(media) = media.get() else {
            return;
        };
        let Some(text) = text.get() else {
            return;
        };
        let layers = Layers {
            surface: surface.into(),
            media: media.into(),
            text: text.into(),
        };
        let drawn = layers.clone();
        let options = FollowerOptions {
            stiffness: POINTER_STIFFNESS,
            precision: PRECISION,
        };
        let created = create_follower(
            LEAN_COUNT,
            move |values| draw_lean(&drawn, values, depth),
            options,
        );
        stop_lean(lean);
        lean.set_value(Some((created, layers)));
    });
    on_cleanup(move || stop_lean(lean));
    Effect::new(move |_| {
        let still = is_still.get();
        if !still {
            return;
        }
        lean.with_value(|running| {
            let Some((follower, _)) = running else {
                return;
            };
            follower.place(&AT_REST);
        });
    });
    let lean_to = move |target: [f64; 3], stiffness: f64| {
        let still = is_still.get_untracked();
        if still {
            return;
        }
        lean.with_value(|running| {
            let Some((follower, _)) = running else {
                return;
            };
            follower.set_stiffness(stiffness);
            follower.follow(&target);
        });
    };
    let lean_from_pointer = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        let Some(element) = card.get_untracked() else {
            return;
        };
        let bounds = element.get_bounding_client_rect();
        let has_no_width = bounds.width() == 0.0;
        let has_no_height = bounds.height() == 0.0;
        if has_no_width || has_no_height {
            return;
        }
        let client_x = f64::from(event.client_x());
        let client_y = f64::from(event.client_y());
        let across = (client_x - bounds.left()) / bounds.width() - 0.5;
        let down = (client_y - bounds.top()) / bounds.height() - 0.5;
        let target = [within_card(across), within_card(down), 1.0];
        lean_to(target, POINTER_STIFFNESS);
    };
    let settle = move |_: PointerEvent| {
        let lift = focus_lift.get_value();
        lean_to([0.0, 0.0, lift], POINTER_STIFFNESS);
    };
    let lift_on_keyboard_focus = move |event: FocusEvent| {
        let is_keyboard_focus = is_keyboard_focus_of(&event);
        if !is_keyboard_focus {
            return;
        }
        focus_lift.set_value(1.0);
        lean_to([0.0, 0.0, 1.0], POINTER_STIFFNESS);
    };
    let drop_focus_lift = move |_: FocusEvent| {
        focus_lift.set_value(0.0);
        lean_to(AT_REST, POINTER_STIFFNESS);
    };
    if let Some(handle) = handle {
        Effect::new(move |_| {
            let Some(request) = handle.request.get() else {
                return;
            };
            let LeanRequest::Towards { across, down } = request else {
                let lift = focus_lift.get_value();
                lean_to([0.0, 0.0, lift], DEMO_STIFFNESS);
                return;
            };
            let target = [within_card(across), within_card(down), 1.0];
            lean_to(target, DEMO_STIFFNESS);
        });
    }
    let picture_style = picture_style_of(&picture, depth);
    let kicker_line = kicker.map(|kicker| {
        view! { <span class="text-muted-foreground text-xs">{kicker}</span> }
    });
    let author_line = author.map(|author| {
        let seed = author.clone();
        view! {
            <span class="flex min-w-0 items-center gap-2 pt-2">
                <Avatar seed=seed class="size-5" />
                <span class="text-muted-foreground truncate text-xs">{author}</span>
            </span>
        }
    });
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CARD, &caller_classes])
    };

    view! {
        <a
            node_ref=card
            href=href
            on:pointermove=lean_from_pointer
            on:pointerleave=settle
            on:focus=lift_on_keyboard_focus
            on:blur=drop_focus_lift
            class=classes
        >
            <span
                node_ref=surface
                class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <span class="relative block aspect-[16/10] overflow-hidden rounded-[calc(var(--radius-xl)-0.375rem)]">
                    <span
                        node_ref=media
                        aria-hidden="true"
                        style=picture_style
                        class="absolute bg-cover bg-center"
                    ></span>
                </span>
                <span node_ref=text class="flex flex-col gap-1 px-2 pb-2">
                    {kicker_line}
                    <span class="text-sm leading-snug font-medium text-balance">{title}</span>
                    {author_line}
                </span>
            </span>
        </a>
    }
}
