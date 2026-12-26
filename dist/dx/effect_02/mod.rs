use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::avatar::Avatar;

use self::parts::follower::FOLLOWER_JS;
use self::parts::page::use_scene;
use self::parts::rounded::ROUNDED_JS;
use self::parts::use_hover::use_hover;

#[derive(Clone, Copy, PartialEq)]
enum LeanRequest {
    Towards { across: f64, down: f64 },
    Rest,
}

const DEFAULT_DEPTH_PX: f64 = 12.0;

const PICTURE_SHARE: f64 = 0.75;

const REST_MESSAGE: f64 = 1.0;

const TOWARDS_MESSAGE: f64 = 0.0;

const CARD: &str = "focus-visible:ring-ring/25 focus-visible:ring-offset-background block w-full max-w-[18rem] rounded-xl transition-[scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] focus-visible:ring-offset-4 active:scale-[0.98]";

const FOLLOWER_SLOT: &str = "__FOLLOWER__";

const ROUNDED_SLOT: &str = "__ROUNDED__";

const DEPTH_SLOT: &str = "__DEPTH__";

const LEAN_SCRIPT: &str = r#"(card) => {
  __FOLLOWER__
  __ROUNDED__
  const DEPTH = __DEPTH__;
  const SURFACE_SHARE = 0.25;
  const TEXT_SHARE = 0.25;
  const PICTURE_SHARE = 0.75;
  const LIFT_SCALE = 0.02;
  const POINTER_STIFFNESS = 420;
  const DEMO_STIFFNESS = 90;
  const surface = card.firstElementChild;
  const media = surface?.firstElementChild?.firstElementChild;
  const text = surface?.lastElementChild;
  if (!surface || !media || !text) {
    return null;
  }
  let focusLift = 0;
  function shiftOf(away, share) {
    return hundredthsOf(away * DEPTH * share);
  }
  function moveLayer(layer, awayX, awayY, share) {
    const x = shiftOf(awayX, share);
    const y = shiftOf(awayY, share);
    layer.style.transform = `translate3d(${x}px, ${y}px, 0)`;
  }
  function clearLayers() {
    surface.style.transform = "";
    media.style.transform = "";
    text.style.transform = "";
  }
  function drawLean(values) {
    if (values.every((value) => value === 0)) {
      clearLayers();
      return;
    }
    const [across, down, lift] = values;
    const awayX = -across * 2;
    const awayY = -down * 2;
    const surfaceX = shiftOf(awayX, SURFACE_SHARE);
    const surfaceY = shiftOf(awayY, SURFACE_SHARE);
    const scale = 1 + lift * LIFT_SCALE;
    const roundedScale = Math.round(scale * 10000) / 10000;
    surface.style.transform = `translate3d(${surfaceX}px, ${surfaceY}px, 0) scale(${roundedScale})`;
    moveLayer(media, awayX, awayY, PICTURE_SHARE);
    moveLayer(text, awayX, awayY, TEXT_SHARE);
  }
  const follower = createFollower(3, drawLean, {
    stiffness: POINTER_STIFFNESS,
    precision: 0.004,
  });
  function lean(target, stiffness) {
    follower.setStiffness(stiffness);
    follower.follow(target);
  }
  function withinCard(share) {
    return Math.min(0.5, Math.max(-0.5, share));
  }
  function leanFromPointer(event) {
    if (event.pointerType === "touch") {
      return;
    }
    const box = card.getBoundingClientRect();
    if (box.width === 0 || box.height === 0) {
      return;
    }
    const across = (event.clientX - box.left) / box.width - 0.5;
    const down = (event.clientY - box.top) / box.height - 0.5;
    lean([withinCard(across), withinCard(down), 1], POINTER_STIFFNESS);
  }
  function settle() {
    lean([0, 0, focusLift], POINTER_STIFFNESS);
  }
  function liftOnKeyboardFocus(event) {
    if (!event.target.matches(":focus-visible")) {
      return;
    }
    focusLift = 1;
    lean([0, 0, 1], POINTER_STIFFNESS);
  }
  function dropFocusLift() {
    focusLift = 0;
    lean([0, 0, 0], POINTER_STIFFNESS);
  }
  card.addEventListener("pointermove", leanFromPointer);
  card.addEventListener("pointerleave", settle);
  card.addEventListener("focus", liftOnKeyboardFocus);
  card.addEventListener("blur", dropFocusLift);
  return {
    stop() {
      follower.stop();
      clearLayers();
      card.removeEventListener("pointermove", leanFromPointer);
      card.removeEventListener("pointerleave", settle);
      card.removeEventListener("focus", liftOnKeyboardFocus);
      card.removeEventListener("blur", dropFocusLift);
    },
    receive([kind, across, down]) {
      if (kind === 1) {
        lean([0, 0, focusLift], DEMO_STIFFNESS);
        return;
      }
      lean([withinCard(across), withinCard(down), 1], DEMO_STIFFNESS);
    },
  };
}"#;

fn script_of(is_still: bool, depth: f64) -> Option<String> {
    if is_still {
        return None;
    }
    let depth = depth.to_string();
    let script = LEAN_SCRIPT.replace(FOLLOWER_SLOT, FOLLOWER_JS);
    let script = script.replace(ROUNDED_SLOT, ROUNDED_JS);
    let script = script.replace(DEPTH_SLOT, &depth);
    Some(script)
}

fn message_of(request: LeanRequest) -> Vec<f64> {
    let LeanRequest::Towards { across, down } = request else {
        return vec![REST_MESSAGE];
    };
    vec![TOWARDS_MESSAGE, across, down]
}

fn picture_style_of(picture: &str, depth: f64) -> String {
    let travel = (depth * PICTURE_SHARE).ceil();
    let bleed = travel + 2.0;
    let inset = -bleed;
    format!("background-image:url({picture});inset:{inset}px")
}

#[derive(Clone, Copy, PartialEq)]
struct ParallaxCardHandle {
    request: Signal<Option<LeanRequest>>,
}

impl ParallaxCardHandle {
    fn lean_towards(&self, across: f64, down: f64) {
        let asked = LeanRequest::Towards { across, down };
        let mut request = self.request;
        request.set(Some(asked));
    }

    fn rest(&self) {
        let mut request = self.request;
        request.set(Some(LeanRequest::Rest));
    }
}

fn use_parallax_card() -> ParallaxCardHandle {
    let request = use_signal(|| None);
    ParallaxCardHandle { request }
}

#[component]
fn ParallaxCard(
    #[props(into)] href: String,
    #[props(into)] title: String,
    #[props(into)] kicker: Option<String>,
    #[props(into)] picture: String,
    #[props(into)] author: Option<String>,
    #[props(default = DEFAULT_DEPTH_PX)] depth: f64,
    handle: Option<ParallaxCardHandle>,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let scene = use_scene(script_of(is_still, depth));
    use_effect(move || {
        let Some(handle) = handle else {
            return;
        };
        let request = handle.request;
        let Some(asked) = request() else {
            return;
        };
        let message = message_of(asked);
        scene.send(&message);
    });
    let picture_style = picture_style_of(&picture, depth);
    let author_line = author.map(|author| {
        let seed = author.clone();
        rsx! {
            span { class: "flex min-w-0 items-center gap-2 pt-2",
                Avatar { seed, class: "size-5" }
                span { class: "text-muted-foreground truncate text-xs", "{author}" }
            }
        }
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CARD, &caller_classes]);

    rsx! {
        a {
            href,
            class: classes,
            "data-ndekoui-effect": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            span { class: "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                span { class: "relative block aspect-[16/10] overflow-hidden rounded-[calc(var(--radius-xl)-0.375rem)]",
                    span {
                        "aria-hidden": "true",
                        style: picture_style,
                        class: "absolute bg-cover bg-center",
                    }
                }
                span { class: "flex flex-col gap-1 px-2 pb-2",
                    if let Some(kicker) = kicker {
                        span { class: "text-muted-foreground text-xs", "{kicker}" }
                    }
                    span { class: "text-sm leading-snug font-medium text-balance", "{title}" }
                    {author_line}
                }
            }
        }
    }
}

#[component]
pub fn Effect02() -> Element {
    let card = use_parallax_card();
    let hover = use_hover();
    let steps = vec![
        AutoplayStep::new(1100.0, move || card.lean_towards(-0.44, -0.38)),
        AutoplayStep::new(1300.0, move || card.lean_towards(0.42, -0.22)),
        AutoplayStep::new(1200.0, move || card.lean_towards(0.3, 0.4)),
        AutoplayStep::new(1200.0, move || card.rest()),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(move || card.rest())
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    let is_autoplaying = autoplay.is_autoplaying();
    let is_hovered = hover.is_hovered();
    let is_demo_stopped = !is_autoplaying && !is_hovered;
    use_effect(use_reactive!(|is_demo_stopped| {
        if is_demo_stopped {
            card.rest();
        }
    }));

    rsx! {
        div {
            class: "flex w-full justify-center",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            ParallaxCard {
                handle: card,
                href: "#",
                kicker: "Travel journal · 6 min read",
                title: "Walking the coast road at first light",
                picture: "/images/scenes/scene-08.svg",
                author: "Mara Lindqvist",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
