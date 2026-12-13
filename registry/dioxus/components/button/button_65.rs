use std::rc::Rc;

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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
    id: u32,
    next_is_dark: bool,
    origin: RevealOrigin,
    mode: RevealMode,
}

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

const CLOSE: &str = "close";

/// Uncovers the layer from the point of the press, over 520ms, and says
/// when it is done. The stage is the layer's parent, so the point is
/// measured from the stage's corner. The script runs in the page, since
/// Dioxus desktop and mobile run Rust outside the webview.
const REVEAL_SCRIPT: &str = r#"
await new Promise(requestAnimationFrame);
const layer = document.querySelector(`[data-ndekoui-reveal="__MARK__"]`);
const stage = layer?.parentElement;
if (!layer || !stage) {
  return;
}
const box = stage.getBoundingClientRect();
const x = __X__ - box.left;
const y = __Y__ - box.top;
const reachX = Math.max(x, box.width - x);
const reachY = Math.max(y, box.height - y);
const radius = Math.hypot(reachX, reachY);
const keyframesByMode = {
  fade: [{ opacity: 0 }, { opacity: 1 }],
  wipe: [{ clipPath: "inset(0 100% 0 0)" }, { clipPath: "inset(0 0 0 0)" }],
  circle: [
    { clipPath: `circle(0px at ${x}px ${y}px)` },
    { clipPath: `circle(${radius}px at ${x}px ${y}px)` },
  ],
};
const animation = layer.animate(keyframesByMode["__MODE__"], {
  duration: 520,
  easing: "cubic-bezier(0.23, 1, 0.32, 1)",
  fill: "forwards",
});
animation.onfinish = () => dioxus.send(true);
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
}
animation.cancel();
"#;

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
fn SunMoonIcon(is_dark: bool) -> Element {
    let mask_id = use_id();
    let mask_url = format!("url(#{mask_id})");
    let cutter_class = cn(&[MOON_CUTTER, cutter_state_of(is_dark)]);
    let body_class = cn(&[SUN_BODY, body_state_of(is_dark)]);
    let rays_class = cn(&[RAYS, rays_state_of(is_dark)]);
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "aria-hidden": "true",
            class: "size-[18px]",
            mask { id: "{mask_id}",
                rect { "width": "24", "height": "24", "fill": "white" }
                circle {
                    "cx": "24",
                    "cy": "-2",
                    "r": "8.5",
                    "fill": "black",
                    class: cutter_class,
                }
            }
            g { "mask": mask_url,
                circle {
                    "cx": "12",
                    "cy": "12",
                    "r": "5",
                    "fill": "currentColor",
                    class: body_class,
                }
            }
            path {
                "d": RAYS_PATH,
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "1.75",
                "stroke-linecap": "round",
                class: rays_class,
            }
        }
    }
}

/// The middle of an element on the page, or the corner of the window
/// before it has mounted.
async fn center_of(element: Option<Rc<MountedData>>) -> RevealOrigin {
    let corner = RevealOrigin { x: 0.0, y: 0.0 };
    let Some(element) = element else {
        return corner;
    };
    let Ok(bounds) = element.get_client_rect().await else {
        return corner;
    };
    let half_width = bounds.size.width / 2.0;
    let half_height = bounds.size.height / 2.0;
    RevealOrigin {
        x: bounds.origin.x + half_width,
        y: bounds.origin.y + half_height,
    }
}

/// A button that switches to the dark theme and back, its icon a sun that
/// turns into a moon. It hands the theme asked for to its parent, with the
/// point the reveal starts from: where the press landed, or the middle of
/// the button for a key press, which reports no place.
#[component]
fn ThemeSwitch(
    is_dark: bool,
    /// The theme asked for, and the point the reveal starts from.
    on_dark_change: Callback<(bool, RevealOrigin)>,
    /// The button once it is on the page, as React's `buttonRef`.
    button: Signal<Option<Rc<MountedData>>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let next_is_dark = !is_dark;
    let toggle = move |event: MouseEvent| {
        let point = event.client_coordinates();
        let is_from_keyboard = point.x == 0.0 && point.y == 0.0;
        if !is_from_keyboard {
            let origin = RevealOrigin {
                x: point.x,
                y: point.y,
            };
            on_dark_change.call((next_is_dark, origin));
            return;
        }
        let mounted = button.peek().clone();
        spawn(async move {
            let origin = center_of(mounted).await;
            on_dark_change.call((next_is_dark, origin));
        });
    };
    let keep_button = move |event: MountedEvent| {
        let mut button = button;
        button.set(Some(event.data()));
    };
    let caller_class = class.unwrap_or_default();
    let classes = cn(&["text-foreground", &caller_class]);
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            aria_label: SWITCH_LABEL,
            aria_pressed: "{is_dark}",
            onclick: toggle,
            onmounted: keep_button,
            class: classes,
            SunMoonIcon { is_dark }
        }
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

fn reveal_script_of(reveal: &Reveal, mark: &str) -> String {
    let x = reveal.origin.x.to_string();
    let y = reveal.origin.y.to_string();
    let script = REVEAL_SCRIPT.replace("__MARK__", mark);
    let script = script.replace("__X__", &x);
    let script = script.replace("__Y__", &y);
    script.replace("__MODE__", value_of(reveal.mode))
}

/// Hands the theme over once the reveal is done. A reveal that stops
/// before its end hands nothing.
async fn finish_on_end(mut script: Eval, on_finish: Callback<bool>, next_is_dark: bool) {
    loop {
        let received = script.recv::<bool>().await;
        match received {
            Ok(_) => {
                on_finish.call(next_is_dark);
                return;
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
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

/// The next theme drawn above the current one and uncovered by a clip, so
/// the page around it keeps its theme.
#[component]
fn RevealLayer(reveal: Reveal, on_finish: Callback<bool>) -> Element {
    let mark = use_id();
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let started_mark = mark.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let source = reveal_script_of(&reveal, &started_mark);
        let opened = document::eval(&source);
        let mut stored = script;
        stored.set(Some(opened));
        spawn(finish_on_end(opened, on_finish, reveal.next_is_dark));
    });
    use_drop(move || close(script));
    let class = cn(&[
        "absolute inset-0",
        STAGE_SURFACE,
        dark_class_of(reveal.next_is_dark),
        hidden_start_of(reveal.mode),
    ]);
    rsx! {
        div { "aria-hidden": "true", class, "data-ndekoui-reveal": mark, MiniPage {} }
    }
}

/// A small page in its own theme, which a reveal uncovers in the next one
/// while the page around it keeps its theme. The layer draws its own copy
/// of the page, since one Dioxus element mounts in one place.
#[component]
fn LocalThemeStage(
    is_dark: bool,
    reveal: Option<Reveal>,
    on_reveal_end: Callback<bool>,
) -> Element {
    let class = cn(&[
        "hairline-ring ring-foreground/10 relative overflow-hidden rounded-xl",
        STAGE_SURFACE,
        dark_class_of(is_dark),
    ]);
    rsx! {
        div { inert: true, "aria-hidden": "true", class,
            MiniPage {}
            if let Some(current) = reveal {
                RevealLayer {
                    key: "{current.id}",
                    reveal: current,
                    on_finish: on_reveal_end,
                }
            }
        }
    }
}

/// A small dashboard, drawn in the stage's theme.
#[component]
fn MiniPage() -> Element {
    rsx! {
        div { class: "flex h-44 flex-col gap-3 p-4",
            div { class: "flex items-center justify-between",
                div { class: "flex flex-col",
                    span { class: "text-sm font-medium", "This week" }
                    span { class: "text-muted-foreground text-xs", "Illustrative figures" }
                }
                span { class: "bg-primary text-primary-foreground flex h-7 items-center rounded-full px-3 text-xs font-medium",
                    "Export"
                }
            }
            div { class: "flex items-end justify-between gap-4",
                span { class: "text-2xl font-semibold tabular-nums", "2,480" }
                div { class: "flex h-12 items-end gap-1.5",
                    for (index, height) in BAR_HEIGHTS.into_iter().enumerate() {
                        span {
                            key: "{index}-{height}",
                            class: cn(&["bg-primary/70 w-2 rounded-sm", height]),
                        }
                    }
                }
            }
            div { class: "flex gap-2",
                span { class: "bg-foreground/[0.06] h-3 w-1/3 rounded-full" }
                span { class: "bg-foreground/[0.06] h-3 w-1/4 rounded-full" }
            }
        }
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
pub fn Button65() -> Element {
    let mut mode = use_signal(|| RevealMode::Circle);
    let mut is_dark = use_signal(|| false);
    let mut reveal = use_signal(|| None::<Reveal>);
    let mut announcement = use_signal(String::new);
    let mut reveal_count = use_hook(|| CopyValue::new(0_u32));
    let switch = use_signal(|| None::<Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let (pressed, press) = use_press::<&'static str>();
    let shown_is_dark = shown_dark_of(reveal(), is_dark());

    let finish_reveal = use_callback(move |next_is_dark: bool| {
        is_dark.set(next_is_dark);
        reveal.set(None);
    });

    let change_theme = use_callback(move |(next_is_dark, origin): (bool, RevealOrigin)| {
        let reduce = *should_reduce_motion.peek();
        if reduce {
            is_dark.set(next_is_dark);
            return;
        }
        let id = *reveal_count.peek() + 1;
        reveal_count.set(id);
        let current_mode = *mode.peek();
        let started = Reveal {
            id,
            next_is_dark,
            origin,
            mode: current_mode,
        };
        reveal.set(Some(started));
    });

    let change_from_person = use_callback(move |(next_is_dark, origin): (bool, RevealOrigin)| {
        change_theme.call((next_is_dark, origin));
        let message = announcement_of(next_is_dark);
        announcement.set(message.to_string());
    });

    let toggle_from_demo = move || {
        let shown = shown_dark_of(*reveal.peek(), *is_dark.peek());
        let next_is_dark = !shown;
        let mounted = switch.peek().clone();
        spawn(async move {
            let origin = center_of(mounted).await;
            change_theme.call((next_is_dark, origin));
        });
    };

    let start_over = move || {
        mode.set(RevealMode::Circle);
        is_dark.set(false);
        reveal.set(None);
    };

    let press_switch = move || press.call(SWITCH);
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
    let demo = use_autoplay(steps, options);

    let mode_value = value_of(mode());
    let is_switch_pressed = pressed() == Some(SWITCH);
    let switch_class = pressed_quiet_of(is_switch_pressed);
    rsx! {
        div {
            class: "flex w-full max-w-sm flex-col gap-3",
            "data-ndekoui-autoplay": demo.mark(),
            onmounted: move |event| demo.on_mounted(event),
            div { class: "flex items-center justify-between gap-3",
                Segments {
                    label: "Reveal",
                    value: mode_value,
                    segments: modes(),
                    on_value_change: move |value: String| mode.set(mode_of(&value)),
                }
                ThemeSwitch {
                    is_dark: shown_is_dark,
                    on_dark_change: change_from_person,
                    button: switch,
                    class: switch_class,
                }
            }
            LocalThemeStage {
                is_dark: is_dark(),
                reveal: reveal(),
                on_reveal_end: finish_reveal,
            }
            LiveRegion { message: announcement() }
        }
    }
}
