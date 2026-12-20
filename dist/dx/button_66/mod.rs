use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::button::{Button, ButtonVariant};

use self::parts::living_glyphs::{LivingGlyph, LivingIconName};
use self::parts::use_hover::use_hover;
use self::parts::use_pose::{Pose, use_pose};

/// The colour of a living button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LivingTone {
    Secondary,
    Outline,
    Destructive,
    Info,
}

/// The button variant and the classes a tone draws with.
struct ToneRecipe {
    variant: ButtonVariant,
    class: &'static str,
}

/// A demonstration presses deeper than a finger does, so the press reads
/// from across the page.
const DEMO_PRESSED: &str = "scale-[0.94]";

fn recipe_of(tone: LivingTone) -> ToneRecipe {
    match tone {
        LivingTone::Secondary => ToneRecipe {
            variant: ButtonVariant::Secondary,
            class: "",
        },
        LivingTone::Outline => ToneRecipe {
            variant: ButtonVariant::Outline,
            class: "",
        },
        LivingTone::Destructive => ToneRecipe {
            variant: ButtonVariant::Destructive,
            class: "",
        },
        LivingTone::Info => ToneRecipe {
            variant: ButtonVariant::Secondary,
            class: "bg-info/10 text-info-foreground hover:bg-info/15",
        },
    }
}

fn demo_press_of(forced_pose: Option<Pose>) -> &'static str {
    if forced_pose == Some(Pose::Press) {
        return DEMO_PRESSED;
    }
    ""
}

fn shown_pose_of(forced_pose: Option<Pose>, live_pose: Pose) -> Pose {
    forced_pose.unwrap_or(live_pose)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DemoButton {
    Continue,
    Download,
    Delete,
    Remind,
}

/// The pose the demonstration holds a button in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Forced {
    button: DemoButton,
    pose: Pose,
}

struct DemoBeat {
    after: f64,
    button: DemoButton,
    pose: Pose,
}

struct ButtonSpec {
    id: DemoButton,
    icon: LivingIconName,
    tone: LivingTone,
    label: &'static str,
}

const BUTTONS: [ButtonSpec; 4] = [
    ButtonSpec {
        id: DemoButton::Continue,
        icon: LivingIconName::Arrow,
        tone: LivingTone::Secondary,
        label: "Continue",
    },
    ButtonSpec {
        id: DemoButton::Download,
        icon: LivingIconName::Download,
        tone: LivingTone::Outline,
        label: "Download",
    },
    ButtonSpec {
        id: DemoButton::Delete,
        icon: LivingIconName::Bin,
        tone: LivingTone::Destructive,
        label: "Delete",
    },
    ButtonSpec {
        id: DemoButton::Remind,
        icon: LivingIconName::Bell,
        tone: LivingTone::Info,
        label: "Remind me",
    },
];

const fn beat(after: f64, button: DemoButton, pose: Pose) -> DemoBeat {
    DemoBeat {
        after,
        button,
        pose,
    }
}

/// Each button is reached, pressed and let go in turn. The bin is reached
/// again after the press, as a hand that stays on it would.
const BEATS: [DemoBeat; 13] = [
    beat(1100.0, DemoButton::Continue, Pose::Hover),
    beat(1200.0, DemoButton::Continue, Pose::Press),
    beat(380.0, DemoButton::Continue, Pose::Rest),
    beat(700.0, DemoButton::Download, Pose::Hover),
    beat(1100.0, DemoButton::Download, Pose::Press),
    beat(380.0, DemoButton::Download, Pose::Rest),
    beat(700.0, DemoButton::Delete, Pose::Hover),
    beat(1300.0, DemoButton::Delete, Pose::Press),
    beat(420.0, DemoButton::Delete, Pose::Hover),
    beat(700.0, DemoButton::Delete, Pose::Rest),
    beat(700.0, DemoButton::Remind, Pose::Hover),
    beat(1300.0, DemoButton::Remind, Pose::Press),
    beat(700.0, DemoButton::Remind, Pose::Rest),
];

const LOOP_AFTER_MS: f64 = 1500.0;

fn forced_while(is_autoplaying: bool, forced: Option<Forced>) -> Option<Forced> {
    if is_autoplaying {
        return forced;
    }
    None
}

fn pose_of_button(forced: Option<Forced>, id: DemoButton) -> Option<Pose> {
    let forced = forced?;
    if forced.button != id {
        return None;
    }
    Some(forced.pose)
}

fn demo_steps(forced: Signal<Option<Forced>>) -> Vec<AutoplayStep> {
    BEATS
        .iter()
        .map(|beat| {
            let next = Forced {
                button: beat.button,
                pose: beat.pose,
            };
            AutoplayStep::new(beat.after, move || {
                let mut forced = forced;
                forced.set(Some(next));
            })
        })
        .collect()
}

/// A row of buttons whose icons act out their verbs, reached and pressed
/// in turn by a demonstration until a pointer rests on the row.
#[component]
pub fn Button66() -> Element {
    let mut forced = use_signal(|| None::<Forced>);
    let hover = use_hover();
    let autoplay = use_autoplay(
        demo_steps(forced),
        AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || forced.set(None))
            .enabled(!hover.is_hovered()),
    );
    let shown = forced_while(autoplay.is_autoplaying(), forced());
    rsx! {
        div {
            class: "@container w-full max-w-[34rem]",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            div { class: "grid grid-cols-2 justify-items-center gap-3 @lg:flex @lg:flex-wrap @lg:justify-center",
                for spec in BUTTONS.iter() {
                    LivingButton {
                        key: "{spec.label}",
                        icon: spec.icon,
                        tone: spec.tone,
                        pose: pose_of_button(shown, spec.id),
                        {spec.label}
                    }
                }
            }
        }
    }
}

/// A button whose icon acts out its verb when the hand reaches it and when
/// it is pressed, once and never in a loop. The keyboard gets the same
/// answers as the pointer. The arrow follows the label; the other icons
/// come before it.
#[component]
fn LivingButton(
    icon: LivingIconName,
    tone: LivingTone,
    /// Holds the icon in a pose, for a demonstration that plays it without
    /// a pointer.
    pose: Option<Pose>,
    children: Element,
) -> Element {
    let handlers = use_pose();
    let shown_pose = shown_pose_of(pose, handlers.pose());
    let recipe = recipe_of(tone);
    let pressed = demo_press_of(pose);
    let class = cn(&[recipe.class, pressed]);
    let follows_label = icon == LivingIconName::Arrow;
    rsx! {
        span {
            class: "contents",
            onpointerenter: move |event| handlers.hover_starts(event),
            onpointerleave: move |_| handlers.hover_ends(),
            onpointerdown: move |_| handlers.pointer_presses(),
            onpointerup: move |_| handlers.pointer_releases(),
            onpointercancel: move |_| handlers.pointer_releases(),
            onfocusin: move |_| handlers.focus_starts(),
            onfocusout: move |_| handlers.focus_ends(),
            onkeydown: move |event| handlers.key_presses(event),
            onkeyup: move |event| handlers.key_releases(event),
            Button { variant: recipe.variant, class,
                if !follows_label {
                    LivingGlyph { icon, pose: shown_pose }
                }
                {children}
                if follows_label {
                    LivingGlyph { icon, pose: shown_pose }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
