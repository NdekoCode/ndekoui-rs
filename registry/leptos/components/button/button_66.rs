use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::living_glyphs::{LivingGlyph, LivingIconName};
use super::parts::use_hover::use_hover;
use super::parts::use_pose::{Pose, use_pose};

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

fn demo_steps(forced: RwSignal<Option<Forced>>) -> Vec<AutoplayStep> {
    BEATS
        .iter()
        .map(|beat| {
            let next = Forced {
                button: beat.button,
                pose: beat.pose,
            };
            AutoplayStep::new(beat.after, move || forced.set(Some(next)))
        })
        .collect()
}

/// A row of buttons whose icons act out their verbs, reached and pressed
/// in turn by a demonstration until a pointer rests on the row.
#[component]
pub fn Button66() -> impl IntoView {
    let forced = RwSignal::new(None::<Forced>);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let is_enabled = Signal::derive(move || !is_hovered.get());
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || forced.set(None))
        .enabled(is_enabled);
    let autoplay = use_autoplay::<Div>(demo_steps(forced), options);
    let is_autoplaying = autoplay.is_autoplaying;
    let shown = Signal::derive(move || forced_while(is_autoplaying.get(), forced.get()));
    let buttons = move || {
        BUTTONS
            .iter()
            .map(|spec| {
                let id = spec.id;
                let label = spec.label;
                let pose = Signal::derive(move || pose_of_button(shown.get(), id));
                view! {
                    <LivingButton icon=spec.icon tone=spec.tone pose=pose>
                        {label}
                    </LivingButton>
                }
            })
            .collect_view()
    };
    view! {
        <div
            node_ref=autoplay.node_ref
            class="@container w-full max-w-[34rem]"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <div class="grid grid-cols-2 justify-items-center gap-3 @lg:flex @lg:flex-wrap @lg:justify-center">
                {buttons}
            </div>
        </div>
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
    pose: Signal<Option<Pose>>,
    children: Children,
) -> impl IntoView {
    let handlers = use_pose();
    let live_pose = handlers.pose();
    let shown_pose = Signal::derive(move || shown_pose_of(pose.get(), live_pose.get()));
    let recipe = recipe_of(tone);
    let tone_class = recipe.class;
    let class = Signal::derive(move || {
        let pressed = demo_press_of(pose.get());
        cn(&[tone_class, pressed])
    });
    let follows_label = icon == LivingIconName::Arrow;
    let leads_label = !follows_label;
    view! {
        <span
            class="contents"
            on:pointerenter=move |event| handlers.hover_starts(&event)
            on:pointerleave=move |_| handlers.hover_ends()
            on:pointerdown=move |_| handlers.pointer_presses()
            on:pointerup=move |_| handlers.pointer_releases()
            on:pointercancel=move |_| handlers.pointer_releases()
            on:focusin=move |event| handlers.focus_starts(&event)
            on:focusout=move |_| handlers.focus_ends()
            on:keydown=move |event| handlers.key_presses(&event)
            on:keyup=move |event| handlers.key_releases(&event)
        >
            <Button variant=recipe.variant class=class>
                {leads_label.then(|| view! { <LivingGlyph icon=icon pose=shown_pose /> })}
                {children()}
                {follows_label.then(|| view! { <LivingGlyph icon=icon pose=shown_pose /> })}
            </Button>
        </span>
    }
}
