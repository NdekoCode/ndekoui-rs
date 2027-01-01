use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page, paint};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

#[derive(Clone, Copy, PartialEq)]
enum CodeStatus {
    Entry,
    Invalid,
    Verified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Entry,
    Verified,
}

const CORRECT_CODE: &str = "6548";

const CODE_LENGTH: usize = 4;

const LATER_POSITIONS: [usize; 3] = [2, 3, 4];

fn brand_style_look() -> Look {
    Look::new().var("gem", theme().primary)
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const MARK_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const MARK_VARIANTS: PresenceMotion = PresenceMotion {
    initial: MARK_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: MARK_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const CONTENT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const CONTENT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: CONTENT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: CONTENT_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn mark_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    MARK_VARIANTS
}

fn content_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CONTENT_VARIANTS
}

fn step_of(status: CodeStatus) -> Step {
    if status == CodeStatus::Verified {
        return Step::Verified;
    }
    Step::Entry
}

fn title_of(step: Step) -> &'static str {
    match step {
        Step::Entry => "Enter the confirmation code",
        Step::Verified => "Email confirmed",
    }
}

fn description_of(step: Step) -> String {
    match step {
        Step::Entry => {
            format!(
                "We sent a 4-digit code to amara@example.com. For this preview, use {CORRECT_CODE}."
            )
        }
        Step::Verified => "Your address is verified. You can close this window.".to_string(),
    }
}

fn digit_label_of(position: usize) -> String {
    format!("Digit {position} of {CODE_LENGTH}")
}

fn focus_by_id(id: &str) {
    page::focus_id(id);
}

#[derive(Clone, PartialEq)]
struct CodeEntry {
    code: Signal<String>,
    status: Signal<CodeStatus>,
    otp_id: String,
    close_id: String,
    content_variants: PresenceMotion,
}

struct AcmeMark {
    key: Key,
}

component!(AcmeMark);

impl AcmeMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AcmeMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([
                brand_style_look(),
                Look::new()
                    .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                    .flex()
                    .size_10()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_xl),
            ]))
            .data("aria-hidden", true)
            .child(
                paint::vector(24.0, 24.0)
                    .look(cn([
                        Look::new().stroke_width(px(2.25)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                        Look::new().size_5(),
                    ]))
                    .shape(
                        paint::path("M12 4.5 20 19H4l8-14.5Z")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    )
                    .shape(
                        paint::path("M8.75 14h6.5")
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round"),
                    ),
            )
    }
}

struct MarkSwap {
    key: Key,
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(MarkSwap);

impl MarkSwap {
    #[track_caller]
    pub fn new(step: Step, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
        }
    }
}

impl RenderOnce for MarkSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .map(|parent| {
                if step == Step::Verified {
                    return parent.child(StatusOrb::new().tone(StatusOrbTone::Success));
                }
                parent.child(AcmeMark::new())
            })
            .carried(presence)
    }
}

struct TitleSwap {
    key: Key,
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(TitleSwap);

impl TitleSwap {
    #[track_caller]
    pub fn new(step: Step, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
        }
    }
}

impl RenderOnce for TitleSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let title = title_of(step);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(title)
            .carried(presence)
    }
}

struct DescriptionSwap {
    key: Key,
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(DescriptionSwap);

impl DescriptionSwap {
    #[track_caller]
    pub fn new(step: Step, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
        }
    }
}

impl RenderOnce for DescriptionSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let description = description_of(step);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(description)
            .carried(presence)
    }
}

struct BodySwap {
    key: Key,
    step: Step,
    presence: PresenceRow,
    entry: CodeEntry,
}

component!(BodySwap);

impl BodySwap {
    #[track_caller]
    pub fn new(step: Step, presence: PresenceRow, entry: CodeEntry) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            entry,
        }
    }
}

impl RenderOnce for BodySwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            entry,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, entry.content_variants);
        let close_look = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        if step == Step::Verified {
            return div()
                .look(cn([Look::new().flex().justify_center(), presence.look()]))
                .child(
                    DialogClose::new()
                        .look(close_look)
                        .id(entry.close_id.clone())
                        .child("Close"),
                )
                .carried(presence)
                .into_any_element();
        }
        div()
            .look(cn([
                Look::new().flex().flex_col().items_center().gap_3(),
                presence.look(),
            ]))
            .children(CodeFields::new(entry).roots(window, cx))
            .carried(presence)
            .into_any_element()
    }
}

struct CodeFields {
    key: Key,
    entry: CodeEntry,
}

roots!(CodeFields);

impl CodeFields {
    #[track_caller]
    pub fn new(entry: CodeEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
        }
    }
}

impl RenderRoots for CodeFields {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { entry, .. } = self;

        let CodeEntry {
            code,
            status,
            otp_id,
            ..
        } = entry;
        let is_invalid = status() == CodeStatus::Invalid;
        let error = use_presence(window, cx, is_invalid, FADE_VARIANTS);
        let focus_id = otp_id.clone();
        let update_code = {
            let code = code.clone();
            let status = status.clone();
            move |next_code: String| {
                let is_retyping = !next_code.is_empty();
                code.set(next_code);
                let was_invalid = *status.peek() == CodeStatus::Invalid;
                if was_invalid && is_retyping {
                    status.set(CodeStatus::Entry);
                }
            }
        };
        let verify_code = {
            let code = code.clone();
            move |complete_code: String| {
                if complete_code == CORRECT_CODE {
                    status.set(CodeStatus::Verified);
                    return;
                }
                status.set(CodeStatus::Invalid);
                code.set(String::new());
                focus_by_id(&focus_id);
            }
        };
        Roots::new()
            .child(
                html::label()
                    .look(Look::new().sr_only())
                    .r#for(otp_id.clone())
                    .child("Confirmation code"),
            )
            .child(
                OtpField::new()
                    .id(otp_id)
                    .length(CODE_LENGTH)
                    .value(code())
                    .on_value_change(update_code)
                    .on_value_complete(verify_code)
                    .child(OtpFieldInput::new().aria_invalid(is_invalid))
                    .children(LATER_POSITIONS.into_iter().map(|position| {
                        OtpFieldInput::new()
                            .key(position)
                            .aria_label(digit_label_of(position))
                            .aria_invalid(is_invalid)
                    })),
            )
            .when(error.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                            error.look(),
                        ]))
                        .role(Role::Alert)
                        .child("That code does not match. Check the email and try again.")
                        .carried(error),
                )
            })
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Link)
                    .size(ButtonSize::Sm)
                    .child("Resend code"),
            )
    }
}

pub struct Dialog12 {
    key: Key,
}

component!(Dialog12);
ndekoui_gpui::default_new!(Dialog12);

#[allow(dead_code)]
impl Dialog12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let otp_id = use_id(window, cx);
        let close_id = format!("{otp_id}-close");
        let code = use_signal(window, cx, String::new);
        let status = use_signal(window, cx, || CodeStatus::Entry);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let mark_variants = mark_variants_of(should_reduce_motion());
        let content_variants = content_variants_of(should_reduce_motion());
        let step = step_of(status());
        let mark_swap = use_swap(window, cx, &step, |step: &Step| *step);
        let mark_rows = mark_swap.rows();
        let title_swap = use_swap(window, cx, &step, |step: &Step| *step);
        let title_rows = title_swap.rows();
        let description_swap = use_swap(window, cx, &step, |step: &Step| *step);
        let description_rows = description_swap.rows();
        let body_swap = use_swap(window, cx, &step, |step: &Step| *step);
        let body_rows = body_swap.rows();
        let focus_id = close_id.clone();
        use_effect(window, cx, {
            let status = status.clone();
            move || {
                let is_verified = status() == CodeStatus::Verified;
                if !is_verified {
                    return;
                }
                focus_by_id(&focus_id);
            }
        });
        let entry = CodeEntry {
            code,
            status,
            otp_id,
            close_id,
            content_variants,
        };
        let reset_on_open = move |open: bool| {
            if !open {
                return;
            }
            code.set(String::new());
            status.set(CodeStatus::Entry);
        };
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        Dialog::new()
            .on_open_change(reset_on_open)
            .child(
                DialogTrigger::new()
                    .look(trigger_look)
                    .child("Confirm email"),
            )
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .content_look(Look::new().relative().gap_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_4())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .flex()
                                            .size_10()
                                            .items_center()
                                            .justify_center(),
                                    )
                                    .children(mark_rows.into_iter().map(|row| {
                                        MarkSwap::new(row.item, row.presence, mark_variants)
                                            .key(format!("{:?}", row.key))
                                    })),
                            )
                            .child(
                                DialogHeader::new()
                                    .look(Look::new().px_8().text_center())
                                    .child(
                                        DialogTitle::new().look(Look::new().relative()).children(
                                            title_rows.into_iter().map(|row| {
                                                TitleSwap::new(
                                                    row.item,
                                                    row.presence,
                                                    content_variants,
                                                )
                                                .key(format!("{:?}", row.key))
                                            }),
                                        ),
                                    )
                                    .child(
                                        DialogDescription::new()
                                            .look(Look::new().relative())
                                            .children(description_rows.into_iter().map(|row| {
                                                DescriptionSwap::new(
                                                    row.item,
                                                    row.presence,
                                                    content_variants,
                                                )
                                                .key(format!("{:?}", row.key))
                                            })),
                                    ),
                            ),
                    )
                    .children(body_rows.into_iter().map(|row| {
                        BodySwap::new(row.item, row.presence, entry.clone())
                            .key(format!("{:?}", row.key))
                    })),
            )
    }
}
