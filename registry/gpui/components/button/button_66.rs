use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::living_glyphs::{LivingGlyph, LivingIconName};
use super::parts::use_hover::use_hover;
use super::parts::use_pose::{Pose, use_pose};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LivingTone {
    Secondary,
    Outline,
    Destructive,
    Info,
}

#[derive(Clone)]
struct ToneRecipe {
    variant: ButtonVariant,
    look: fn() -> Look,
}

fn demo_pressed_look() -> Look {
    Look::new().scale(0.94)
}

fn recipe_of(tone: LivingTone) -> ToneRecipe {
    match tone {
        LivingTone::Secondary => ToneRecipe {
            variant: ButtonVariant::Secondary,
            look: || Look::new(),
        },
        LivingTone::Outline => ToneRecipe {
            variant: ButtonVariant::Outline,
            look: || Look::new(),
        },
        LivingTone::Destructive => ToneRecipe {
            variant: ButtonVariant::Destructive,
            look: || Look::new(),
        },
        LivingTone::Info => ToneRecipe {
            variant: ButtonVariant::Secondary,
            look: || {
                Look::new()
                    .bg(theme().info.opacity(0.1))
                    .text_color(theme().info_foreground)
                    .hover(|look| look.bg(theme().info.opacity(0.15)))
            },
        },
    }
}

fn demo_press_of(forced_pose: Option<Pose>) -> Look {
    if forced_pose == Some(Pose::Press) {
        return demo_pressed_look();
    }
    Look::new()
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Forced {
    button: DemoButton,
    pose: Pose,
}

#[derive(Clone)]
struct DemoBeat {
    after: f64,
    button: DemoButton,
    pose: Pose,
}

#[derive(Clone)]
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
            AutoplayStep::new(beat.after, {
                let forced = forced.clone();
                move || {
                    let forced = forced;
                    forced.set(Some(next));
                }
            })
        })
        .collect()
}

pub struct Button66 {
    key: Key,
}

component!(Button66);
ndekoui_gpui::default_new!(Button66);

#[allow(dead_code)]
impl Button66 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button66 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let forced = use_signal(window, cx, || None::<Forced>);
        let hover = use_hover(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            demo_steps(forced),
            AutoplayOptions::new()
                .loop_after(LOOP_AFTER_MS)
                .on_reset({
                    let forced = forced.clone();
                    move || forced.set(None)
                })
                .enabled(!hover.is_hovered()),
        );
        let shown = forced_while(autoplay.is_autoplaying(), forced());
        html::tag()
            .look(Look::new().container().w_full().max_w(rems(34.0)))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_3()
                            .at_container(px(512.0), |look| {
                                look.flex().flex_wrap().justify_center()
                            }),
                    )
                    .children(BUTTONS.iter().map(|spec| {
                        LivingButton::new(spec.icon, spec.tone)
                            .key(spec.label)
                            .when_some(pose_of_button(shown, spec.id), |parent, pose| {
                                parent.pose(pose)
                            })
                            .child(spec.label)
                    })),
            )
            .child(autoplay.probe())
    }
}

struct LivingButton {
    key: Key,
    icon: LivingIconName,
    tone: LivingTone,
    pose: Option<Pose>,
    children: Vec<AnyElement>,
}

component!(LivingButton);

impl LivingButton {
    #[track_caller]
    pub fn new(icon: LivingIconName, tone: LivingTone) -> Self {
        Self {
            key: Key::here(),
            icon,
            tone,
            pose: None,
            children: Vec::new(),
        }
    }

    pub fn pose(mut self, pose: Pose) -> Self {
        self.pose = Some(pose);
        self
    }
}

impl ParentElement for LivingButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LivingButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            icon,
            tone,
            pose,
            children,
            ..
        } = self;

        let handlers = use_pose(window, cx);
        let shown_pose = shown_pose_of(pose, handlers.pose());
        let recipe = recipe_of(tone);
        let pressed = demo_press_of(pose);
        let look = cn([(recipe.look)(), pressed]);
        let follows_label = icon == LivingIconName::Arrow;
        html::tag()
            .on_pointer_enter({
                let handlers = handlers.clone();
                move |event| handlers.hover_starts(event)
            })
            .on_pointer_leave({
                let handlers = handlers.clone();
                move |_| handlers.hover_ends()
            })
            .on_pointer_down({
                let handlers = handlers.clone();
                move |_| handlers.pointer_presses()
            })
            .on_pointer_up({
                let handlers = handlers.clone();
                move |_| handlers.pointer_releases()
            })
            .on_pointer_cancel({
                let handlers = handlers.clone();
                move |_| handlers.pointer_releases()
            })
            .on_focus_in({
                let handlers = handlers.clone();
                move |_| handlers.focus_starts()
            })
            .on_focus_out({
                let handlers = handlers.clone();
                move |_| handlers.focus_ends()
            })
            .on_key_down({
                let handlers = handlers.clone();
                move |event| handlers.key_presses(event)
            })
            .on_key_up(move |event| handlers.key_releases(event))
            .child(
                Button::new()
                    .look(look)
                    .variant(recipe.variant)
                    .when(!follows_label, |parent| {
                        parent.child(LivingGlyph::new(icon, shown_pose))
                    })
                    .children(children)
                    .when(follows_label, |parent| {
                        parent.child(LivingGlyph::new(icon, shown_pose))
                    }),
            )
    }
}
