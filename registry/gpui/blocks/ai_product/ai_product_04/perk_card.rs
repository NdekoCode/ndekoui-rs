use gpui::Role;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{Perk, PerkId, share_of};
use super::perk_marks::PerkMark;

fn fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .rounded_full()
        .using(|look, vars| look.bg(vars.color("tint")))
}

fn eased_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::new().no_transition();
    }
    Look::new().transition(Moves::MOVE, 700, Curve::OutStrong)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClaimPhase {
    Open,
    Claimed,
    Full,
}

fn phase_of(has_claimed: bool, is_full: bool) -> ClaimPhase {
    if has_claimed {
        return ClaimPhase::Claimed;
    }
    if is_full {
        return ClaimPhase::Full;
    }
    ClaimPhase::Open
}

fn phase_key_of(phase: ClaimPhase) -> &'static str {
    match phase {
        ClaimPhase::Open => "open",
        ClaimPhase::Claimed => "claimed",
        ClaimPhase::Full => "full",
    }
}

fn fill_style_of(claimed: u32, cap: u32) -> Look {
    let share = share_of(claimed, cap);
    let open = 1.0 - share;
    Look::new().translate_x(relative(-open as f32))
}

fn phase_view_of(
    phase: ClaimPhase,
    perk_id: PerkId,
    is_pressed: bool,
    on_claim: EventHandler<PerkId>,
) -> AnyElement {
    match phase {
        ClaimPhase::Open => Button::new()
            .look(pressed_quiet_of(is_pressed))
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .on_click(move |_| on_claim.call(perk_id))
            .child("Claim this perk")
            .into_any_element(),
        ClaimPhase::Claimed => div()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .flex()
                    .h_8()
                    .items_center()
                    .gap_1p5()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(
                DrawnCheck::new()
                    .tone(DrawnCheckTone::Success)
                    .entrance(DrawnCheckEntrance::Draw),
            )
            .child("Claimed")
            .into_any_element(),
        ClaimPhase::Full => Button::new()
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .disabled(true)
            .child("All spots claimed")
            .into_any_element(),
    }
}

pub struct PerkCard {
    key: Key,
    perk: Perk,
    claimed: u32,
    has_claimed: bool,
    is_pressed: bool,
    on_claim: EventHandler<PerkId>,
}

component!(PerkCard);

#[allow(dead_code)]
impl PerkCard {
    #[track_caller]
    pub fn new(perk: Perk) -> Self {
        Self {
            key: Key::here(),
            perk,
            claimed: 0,
            has_claimed: false,
            is_pressed: false,
            on_claim: Callback::new(|_| {}),
        }
    }

    pub fn claimed(mut self, claimed: u32) -> Self {
        self.claimed = claimed;
        self
    }

    pub fn has_claimed(mut self, has_claimed: bool) -> Self {
        self.has_claimed = has_claimed;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_claim(mut self, on_claim: impl Fn(PerkId) + 'static) -> Self {
        self.on_claim = Callback::new(on_claim);
        self
    }
}

impl RenderOnce for PerkCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            perk,
            claimed,
            has_claimed,
            is_pressed,
            on_claim,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let eased = eased_of(should_reduce_motion());
        let own_fill_look = cn([fill_look(), eased]);
        let is_full = claimed >= perk.cap;
        let left = perk.cap.saturating_sub(claimed);
        let phase = phase_of(has_claimed, is_full);
        let fill_style = fill_style_of(claimed, perk.cap);
        let color = series_color_of(perk.series);
        let tint = Look::new().var("tint", color).var("gem", color);
        let swap_key = phase_key_of(phase);
        let action = Drawing::new({
            let perk = perk.clone();
            move || phase_view_of(phase, perk.id, is_pressed, on_claim.clone())
        });
        div()
            .look(cn([
                tint,
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_5()
                    .rounded(theme().radius_xl)
                    .using(|look, vars| look.bg(mix(vars.color("tint"), theme().card, 0.07)))
                    .p_5()
                    .at_container(px(672.0), |look| look.p_6()),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .using(|look, vars| {
                                        look.gem_plate(vars.color_or("gem", vars.current()))
                                    })
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(PerkMark::new(perk.id).look(Look::new().size_5())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(perk.title),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .child(perk.detail),
            )
            .child(
                div()
                    .look(Look::new().mt_auto().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline().gap_1p5())
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_3xl()
                                                    .line_height(rems(2.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(f64::from(claimed)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0))
                                                    .tabular(),
                                            )
                                            .child(format!("of {} claimed", perk.cap)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.1))
                                            .h_2()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .role(Role::Meter)
                                    .aria_label(format!("{}: spots claimed", perk.title))
                                    .aria_min_numeric_value(0f64)
                                    .aria_max_numeric_value((perk.cap) as f64)
                                    .aria_numeric_value((claimed) as f64)
                                    .child(div().look(cn([fill_style, own_fill_look]))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_baseline()
                                            .gap_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(MotionNumber::new().value(f64::from(left)))
                                    .child("left"),
                            ),
                    )
                    .child(
                        Swap::new()
                            .look(Look::new().self_start())
                            .swap_key(swap_key)
                            .content(move || action.clone()),
                    ),
            )
    }
}
