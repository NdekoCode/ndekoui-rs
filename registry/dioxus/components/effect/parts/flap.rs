use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;

use super::page::use_scene;

#[derive(Clone, Copy, PartialEq)]
enum HalfSide {
    Top,
    Bottom,
}

#[derive(Clone, PartialEq)]
struct Fold {
    from: String,
    to: String,
}

/// What a flap shows until its clock has a reading, so the server and the
/// browser print the same text.
pub const FLAP_PLACEHOLDER: &str = "--";

/// The fall and the landing, one after the other.
const FOLD_MS: u64 = 340;

/// The lower leaf waits edge-on until it is its turn to land.
const WAITING_LEAF: &str = "transform:perspective(14em) rotateX(90deg)";

/// The old upper half falls forward over the hinge, speeding up, then the
/// new lower half, its next sibling, lands and slows down, so the card
/// keeps one speed through the vertical.
const FOLD_SCRIPT: &str = r#"(falling) => {
  const landing = falling.nextElementSibling;
  if (!landing) {
    return null;
  }
  const fall = falling.animate(
    [
      { transform: "perspective(14em) rotateX(0deg)", filter: "brightness(1)" },
      { transform: "perspective(14em) rotateX(-90deg)", filter: "brightness(0.82)" },
    ],
    { duration: 170, easing: "cubic-bezier(0.4, 0, 1, 1)", fill: "forwards" },
  );
  const land = landing.animate(
    [
      { transform: "perspective(14em) rotateX(90deg)", filter: "brightness(0.82)" },
      { transform: "perspective(14em) rotateX(0deg)", filter: "brightness(1)" },
    ],
    { duration: 170, delay: 170, easing: "cubic-bezier(0.23, 1, 0.32, 1)", fill: "both" },
  );
  return () => {
    fall.cancel();
    land.cancel();
  };
}"#;

const HALF: &str = "absolute inset-x-0 h-1/2 overflow-hidden";

const GLYPH: &str = "absolute inset-x-0 flex h-[200%] items-center justify-center";

const CARD: &str = "hairline-ring ring-border text-foreground relative block h-[1.8em] w-[1.5em] rounded-xl leading-none font-semibold tabular-nums shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

fn plate_of(side: HalfSide) -> &'static str {
    if side == HalfSide::Top {
        return "top-0 origin-bottom rounded-t-xl bg-card";
    }
    "bottom-0 origin-top rounded-b-xl bg-muted dark:bg-background"
}

fn glyph_side_of(side: HalfSide) -> &'static str {
    if side == HalfSide::Top {
        return "top-0";
    }
    "bottom-0"
}

/// One half of a card: the figure is laid out over the whole card and this
/// window shows its upper or its lower part.
#[component]
fn Half(
    digits: String,
    side: HalfSide,
    /// The mark of a leaf that runs its fold in the page.
    mark: Option<String>,
    on_mounted: Option<EventHandler<MountedEvent>>,
    style: Option<&'static str>,
    class: Option<&'static str>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HALF, plate_of(side), caller_classes]);
    let glyph_classes = cn(&[GLYPH, glyph_side_of(side)]);
    rsx! {
        span {
            "aria-hidden": "true",
            style,
            class: classes,
            "data-ndekoui-effect": mark,
            onmounted: move |event| {
                if let Some(handler) = on_mounted {
                    handler.call(event);
                }
            },
            span { class: glyph_classes, "{digits}" }
        }
    }
}

/// The two leaves of one fold: the old upper half falls forward, then the
/// new lower half lands. They exist only while the fold plays.
#[component]
fn Leaves(from: String, to: String, on_done: EventHandler<()>) -> Element {
    let scene = use_scene(Some(FOLD_SCRIPT.to_string()));
    let timeouts = use_timeouts();
    use_hook(move || timeouts.schedule(move || on_done.call(()), FOLD_MS));
    rsx! {
        Half {
            digits: from,
            side: HalfSide::Top,
            class: "z-10",
            mark: scene.mark(),
            on_mounted: move |event| scene.on_mounted(event),
        }
        Half {
            digits: to,
            side: HalfSide::Bottom,
            style: WAITING_LEAF,
            class: "z-20",
        }
    }
}

fn lower_digits_of(fold: Option<&Fold>, settled: String) -> String {
    let Some(fold) = fold else {
        return settled;
    };
    fold.from.clone()
}

/// A split flap card. When its figure changes the old upper half falls
/// forward over the hinge and the new lower half lands behind it, in
/// perspective. The first reading after the placeholder and any change
/// under reduced motion simply appear. Its size follows the font size of
/// its parent.
#[component]
pub fn Flap(
    /// The figure on the card, two characters wide.
    #[props(into)]
    value: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first = value.clone();
    let mut settled = use_signal(move || first);
    let mut fold = use_signal(|| None::<Fold>);
    let is_still = should_reduce_motion();
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|value, is_still| {
        let current = settled.peek().clone();
        let has_changed = value != current;
        if !has_changed {
            return;
        }
        let had_reading = current != FLAP_PLACEHOLDER;
        let can_fold = had_reading && !is_still;
        settled.set(value.clone());
        if can_fold {
            let started = Fold {
                from: current,
                to: value,
            };
            fold.set(Some(started));
            return;
        }
        fold.set(None);
    }));
    let upper = settled();
    let playing = fold();
    let lower = lower_digits_of(playing.as_ref(), upper.clone());
    let leaves = playing.map(|playing| {
        let fold_key = format!("{}:{}", playing.from, playing.to);
        rsx! {
            Leaves {
                key: "{fold_key}",
                from: playing.from,
                to: playing.to,
                on_done: move |()| fold.set(None),
            }
        }
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CARD, &caller_classes]);

    rsx! {
        span { class: classes,
            Half { digits: upper, side: HalfSide::Top }
            Half { digits: lower, side: HalfSide::Bottom }
            {leaves}
            span {
                "aria-hidden": "true",
                class: "bg-foreground/10 absolute inset-x-0 top-1/2 z-30 h-(--hairline) -translate-y-1/2",
            }
        }
    }
}
