use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

/// How the next theme is uncovered.
#[derive(Clone, Copy, Debug, PartialEq)]
enum RevealMode {
    Circle,
    Wipe,
    Fade,
}

/// The point a reveal starts from, in the coordinates of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RevealOrigin {
    x: f64,
    y: f64,
}

/// A reveal under way. Each one mounts a layer of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reveal {
    next_is_dark: bool,
    origin: RevealOrigin,
    mode: RevealMode,
}

const REVEAL_MS: f64 = 520.0;

const REVEAL_EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const SUN_BODY: &str =
    "origin-[12px_12px] transition-transform duration-300 ease-(--ease-out-strong)";

const MOON_CUTTER: &str = "transition-[translate] duration-300 ease-(--ease-out-strong)";

const RAYS: &str =
    "origin-[12px_12px] transition-[scale,rotate,opacity] duration-300 ease-(--ease-out-strong)";

const RAYS_PATH: &str = "M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M18.7 5.3l-1.4 1.4M6.7 17.3l-1.4 1.4";

const STAGE_SURFACE: &str = "bg-background text-foreground";

const BAR_HEIGHTS: [&str; 7] = ["h-6", "h-9", "h-5", "h-11", "h-8", "h-12", "h-10"];

const SWITCH_LABEL: &str = "Dark theme";

const SWITCH: &str = "switch";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn value_of(mode: RevealMode) -> &'static str {
    match mode {
        RevealMode::Circle => "circle",
        RevealMode::Wipe => "wipe",
        RevealMode::Fade => "fade",
    }
}

fn mode_of(value: &str) -> RevealMode {
    match value {
        "wipe" => RevealMode::Wipe,
        "fade" => RevealMode::Fade,
        _ => RevealMode::Circle,
    }
}

fn modes() -> Vec<Segment> {
    vec![
        Segment::new("circle", "Circle"),
        Segment::new("wipe", "Wipe"),
        Segment::new("fade", "Fade"),
    ]
}

fn body_state_of(is_dark: bool) -> &'static str {
    if is_dark {
        return "scale-[1.8]";
    }
    "scale-100"
}

fn cutter_state_of(is_dark: bool) -> &'static str {
    if is_dark {
        return "-translate-x-1.5 translate-y-2";
    }
    "translate-x-0 translate-y-0"
}

fn rays_state_of(is_dark: bool) -> &'static str {
    if is_dark {
        return "scale-50 rotate-90 opacity-0";
    }
    "scale-100 rotate-0 opacity-100"
}

/// A sun whose rays fold away while a cutter slides over its body and
/// leaves a moon.
#[component]
fn SunMoonIcon(#[prop(into)] is_dark: Signal<bool>) -> impl IntoView {
    let mask_id = use_id();
    let mask_url = format!("url(#{mask_id})");
    let cutter_class = move || cn(&[MOON_CUTTER, cutter_state_of(is_dark.get())]);
    let body_class = move || cn(&[SUN_BODY, body_state_of(is_dark.get())]);
    let rays_class = move || cn(&[RAYS, rays_state_of(is_dark.get())]);
    view! {
        <svg viewBox="0 0 24 24" aria-hidden="true" class="size-[18px]">
            <mask id=mask_id>
                <rect width="24" height="24" fill="white" />
                <circle cx="24" cy="-2" r="8.5" fill="black" class=cutter_class />
            </mask>
            <g mask=mask_url>
                <circle cx="12" cy="12" r="5" fill="currentColor" class=body_class />
            </g>
            <path
                d=RAYS_PATH
                fill="none"
                stroke="currentColor"
                stroke-width="1.75"
                stroke-linecap="round"
                class=rays_class
            />
        </svg>
    }
}

fn farthest_corner_of(origin: RevealOrigin, width: f64, height: f64) -> f64 {
    let reach_x = origin.x.max(width - origin.x);
    let reach_y = origin.y.max(height - origin.y);
    reach_x.hypot(reach_y)
}

/// The keyframes that uncover a layer of `width` by `height` from
/// `origin`, written as JSON.
fn clip_keyframes_of(mode: RevealMode, origin: RevealOrigin, width: f64, height: f64) -> String {
    match mode {
        RevealMode::Fade => r#"[{"opacity":0},{"opacity":1}]"#.to_string(),
        RevealMode::Wipe => {
            r#"[{"clipPath":"inset(0 100% 0 0)"},{"clipPath":"inset(0 0 0 0)"}]"#.to_string()
        }
        RevealMode::Circle => {
            let radius = farthest_corner_of(origin, width, height);
            let at = format!("at {}px {}px", origin.x, origin.y);
            format!(
                r#"[{{"clipPath":"circle(0px {at})"}},{{"clipPath":"circle({radius}px {at})"}}]"#
            )
        }
    }
}

fn center_of_box(element: &Element) -> RevealOrigin {
    let bounds = element.get_bounding_client_rect();
    let half_width = bounds.width() / 2.0;
    let half_height = bounds.height() / 2.0;
    RevealOrigin {
        x: bounds.left() + half_width,
        y: bounds.top() + half_height,
    }
}

/// Where the press landed, or the middle of the button for a key press,
/// which reports no click count.
fn origin_of(event: &ev::MouseEvent) -> RevealOrigin {
    let is_from_keyboard = event.detail() == 0;
    if is_from_keyboard {
        let target = event.current_target();
        let element = target.and_then(|target| target.dyn_into::<Element>().ok());
        return center_of(element);
    }
    RevealOrigin {
        x: f64::from(event.client_x()),
        y: f64::from(event.client_y()),
    }
}

fn center_of(element: Option<Element>) -> RevealOrigin {
    let Some(element) = element else {
        return RevealOrigin { x: 0.0, y: 0.0 };
    };
    center_of_box(&element)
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

/// A button that switches to the dark theme and back, its icon a sun that
/// turns into a moon. It hands the theme asked for to its parent, with the
/// point the reveal starts from.
#[component]
fn ThemeSwitch(
    #[prop(into)] is_dark: Signal<bool>,
    /// The theme asked for, and the point the reveal starts from.
    on_dark_change: Callback<(bool, RevealOrigin)>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let toggle = move |event: ev::MouseEvent| {
        let origin = origin_of(&event);
        let shown_is_dark = is_dark.get_untracked();
        let next_is_dark = !shown_is_dark;
        on_dark_change.run((next_is_dark, origin));
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["text-foreground", &caller_class])
    });
    let pressed = move || is_dark.get().to_string();
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Icon
            attr:aria-label=SWITCH_LABEL
            attr:aria-pressed=pressed
            on_click=toggle
            class=classes
        >
            <SunMoonIcon is_dark=is_dark />
        </Button>
    }
}

fn dark_class_of(is_dark: bool) -> &'static str {
    if is_dark {
        return "dark";
    }
    ""
}

fn hidden_start_of(mode: RevealMode) -> &'static str {
    match mode {
        RevealMode::Fade => "opacity-0",
        RevealMode::Wipe => "[clip-path:inset(0_100%_0_0)]",
        RevealMode::Circle => "[clip-path:circle(0px_at_50%_50%)]",
    }
}

/// The next theme drawn above the current one and uncovered by a clip, so
/// the page around it keeps its theme.
#[component]
fn RevealLayer(reveal: Reveal, on_finish: Callback<bool>, children: Children) -> impl IntoView {
    let layer = NodeRef::<Div>::new();
    let running = StoredValue::new_local(None::<JsValue>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = layer.get() else {
            return;
        };
        let Some(stage) = element.parent_element() else {
            return;
        };
        let bounds = stage.get_bounding_client_rect();
        let origin = RevealOrigin {
            x: reveal.origin.x - bounds.left(),
            y: reveal.origin.y - bounds.top(),
        };
        let keyframes = clip_keyframes_of(reveal.mode, origin, bounds.width(), bounds.height());
        let options =
            format!(r#"{{"duration":{REVEAL_MS},"easing":"{REVEAL_EASING}","fill":"forwards"}}"#);
        let Some(animation) = animate(&element, &keyframes, &options) else {
            return;
        };
        let next_is_dark = reveal.next_is_dark;
        let finished = Closure::once_into_js(move || on_finish.run(next_is_dark));
        let key = JsValue::from_str("onfinish");
        let _ = Reflect::set(&animation, &key, &finished);
        running.set_value(Some(animation));
    });
    on_cleanup(move || {
        let stopped = running.try_update_value(Option::take);
        let Some(Some(animation)) = stopped else {
            return;
        };
        cancel(&animation);
    });
    let class = cn(&[
        "absolute inset-0",
        STAGE_SURFACE,
        dark_class_of(reveal.next_is_dark),
        hidden_start_of(reveal.mode),
    ]);
    view! {
        <div node_ref=layer aria-hidden="true" class=class>
            {children()}
        </div>
    }
}

/// A page in its own theme, which a reveal uncovers in the next one while
/// the page around it keeps its theme.
#[component]
fn LocalThemeStage(
    #[prop(into)] is_dark: Signal<bool>,
    #[prop(into)] reveal: Signal<Option<Reveal>>,
    on_reveal_end: Callback<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let class = move || {
        cn(&[
            "hairline-ring ring-foreground/10 relative overflow-hidden rounded-xl",
            STAGE_SURFACE,
            dark_class_of(is_dark.get()),
        ])
    };
    let layer_children = children.clone();
    // A new reveal mounts a new layer.
    let layer = move || {
        let current = reveal.get()?;
        let content = layer_children.clone();
        let layer = view! {
            <RevealLayer reveal=current on_finish=on_reveal_end>
                {content()}
            </RevealLayer>
        };
        Some(layer)
    };
    view! {
        <div inert=true aria-hidden="true" class=class>
            {children()}
            {layer}
        </div>
    }
}

/// A small dashboard, drawn in the stage's theme.
#[component]
fn MiniPage() -> impl IntoView {
    let bars = BAR_HEIGHTS
        .into_iter()
        .map(|height| {
            let class = cn(&["bg-primary/70 w-2 rounded-sm", height]);
            view! { <span class=class /> }
        })
        .collect_view();
    view! {
        <div class="flex h-44 flex-col gap-3 p-4">
            <div class="flex items-center justify-between">
                <div class="flex flex-col">
                    <span class="text-sm font-medium">"This week"</span>
                    <span class="text-muted-foreground text-xs">"Illustrative figures"</span>
                </div>
                <span class="bg-primary text-primary-foreground flex h-7 items-center rounded-full px-3 text-xs font-medium">
                    "Export"
                </span>
            </div>
            <div class="flex items-end justify-between gap-4">
                <span class="text-2xl font-semibold tabular-nums">"2,480"</span>
                <div class="flex h-12 items-end gap-1.5">{bars}</div>
            </div>
            <div class="flex gap-2">
                <span class="bg-foreground/[0.06] h-3 w-1/3 rounded-full" />
                <span class="bg-foreground/[0.06] h-3 w-1/4 rounded-full" />
            </div>
        </div>
    }
}

fn shown_dark_of(reveal: Option<Reveal>, is_dark: bool) -> bool {
    let Some(reveal) = reveal else {
        return is_dark;
    };
    reveal.next_is_dark
}

fn announcement_of(next_is_dark: bool) -> &'static str {
    if next_is_dark {
        return "Dark theme on";
    }
    "Dark theme off"
}

/// A theme switch that uncovers the next theme over a small page, by a
/// circle from the press, a wipe or a fade. Under reduced motion the theme
/// changes at once.
#[component]
pub fn Button65() -> impl IntoView {
    let mode = RwSignal::new(RevealMode::Circle);
    let is_dark = RwSignal::new(false);
    let reveal = RwSignal::new(None::<Reveal>);
    let announcement = RwSignal::new(String::new());
    let row = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let (pressed, press) = use_press::<&'static str>();
    let shown_is_dark = Signal::derive(move || shown_dark_of(reveal.get(), is_dark.get()));

    let finish_reveal = Callback::new(move |next_is_dark: bool| {
        is_dark.set(next_is_dark);
        reveal.set(None);
    });

    let change_theme = move |next_is_dark: bool, origin: RevealOrigin| {
        let reduce = should_reduce_motion.get_untracked();
        if reduce {
            is_dark.set(next_is_dark);
            return;
        }
        let started = Reveal {
            next_is_dark,
            origin,
            mode: mode.get_untracked(),
        };
        reveal.set(Some(started));
    };

    let change_from_person = Callback::new(move |(next_is_dark, origin): (bool, RevealOrigin)| {
        change_theme(next_is_dark, origin);
        let message = announcement_of(next_is_dark);
        announcement.set(message.to_string());
    });

    let toggle_from_demo = move || {
        let selector = format!("[aria-label=\"{SWITCH_LABEL}\"]");
        let switch = row.get_untracked().and_then(|row| {
            let found = row.query_selector(&selector);
            found.ok().flatten()
        });
        let origin = center_of(switch);
        let shown = shown_is_dark.get_untracked();
        change_theme(!shown, origin);
    };

    let start_over = move || {
        mode.set(RevealMode::Circle);
        is_dark.set(false);
        reveal.set(None);
    };

    let press_switch = move || press.run(SWITCH);
    let steps = vec![
        AutoplayStep::new(2200.0, press_switch),
        AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
        AutoplayStep::new(3000.0, press_switch),
        AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
        AutoplayStep::new(1600.0, move || mode.set(RevealMode::Wipe)),
        AutoplayStep::new(900.0, press_switch),
        AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
        AutoplayStep::new(2800.0, press_switch),
        AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
        AutoplayStep::new(1600.0, move || mode.set(RevealMode::Fade)),
        AutoplayStep::new(900.0, press_switch),
        AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
        AutoplayStep::new(2600.0, press_switch),
        AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(start_over);
    let demo = use_autoplay::<Div>(steps, options);

    let mode_value = Signal::derive(move || value_of(mode.get()).to_string());
    let pick_mode = Callback::new(move |value: String| mode.set(mode_of(&value)));
    let switch_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(SWITCH);
        pressed_quiet_of(is_pressed).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-sm flex-col gap-3">
            <div node_ref=row class="flex items-center justify-between gap-3">
                <Segments
                    label="Reveal"
                    value=mode_value
                    segments=modes()
                    on_value_change=pick_mode
                />
                <ThemeSwitch
                    is_dark=shown_is_dark
                    on_dark_change=change_from_person
                    class=switch_class
                />
            </div>
            <LocalThemeStage is_dark=is_dark reveal=reveal on_reveal_end=finish_reveal>
                <MiniPage />
            </LocalThemeStage>
            <LiveRegion message=announcement />
        </div>
    }
}
