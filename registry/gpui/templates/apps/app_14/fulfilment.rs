use gpui::{Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::model::{STEPS, Shop, Stage};

fn dot_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
        .svg_look(|look| look.size_3())
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.035))
        .rounded(theme().radius_xl)
        .p_4()
}

fn dot_look_of(is_reached: bool) -> Look {
    if is_reached {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.08))
        .text_color(theme().muted_foreground)
}

fn label_look_of(is_reached: bool) -> Look {
    if is_reached {
        return Look::new()
            .text_color(theme().foreground)
            .text_xs()
            .line_height(rems(1.0));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

fn bar_look_of(is_filled: bool) -> Look {
    if is_filled {
        return Look::new().scale_x(1.0);
    }
    Look::new().scale_x(0.0)
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

fn is_reached(stage: Stage, place: usize) -> bool {
    let is_live = stage != Stage::Cancelled;
    is_live && place <= stage.place()
}

pub struct StepTrack {
    key: Key,
    stage: Stage,
}

component!(StepTrack);

#[allow(dead_code)]
impl StepTrack {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
        }
    }
}

impl RenderOnce for StepTrack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stage, .. } = self;

        div()
            .look(Look::new().grid().grid_cols(4))
            .role(Role::List)
            .aria_label("Fulfilment steps")
            .children(STEPS.into_iter().enumerate().map(|(place, step)| {
                html::tag()
                    .key(step.id())
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1p5(),
                    )
                    .when_some(current_of(step == stage), |parent, text| {
                        parent.aria_current(text)
                    })
                    .when(place > 0, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.1))
                                        .absolute()
                                        .right(relative(0.5))
                                        .mr(rems(0.875))
                                        .top_2p5()
                                        .h_0p5()
                                        .w_calc(1.0, px(-28.0))
                                        .translate_y(relative(-0.5))
                                        .overflow_hidden()
                                        .rounded_full(),
                                )
                                .data("aria-hidden", true)
                                .child(
                                    div().look(cn([
                                        bar_look(),
                                        bar_look_of(is_reached(stage, place)),
                                    ])),
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(cn([dot_look(), dot_look_of(is_reached(stage, place))]))
                            .map(|parent| {
                                if place < stage.place() {
                                    return parent.child(CheckIcon::new());
                                }
                                parent.child((place + 1).to_string())
                            }),
                    )
                    .child(
                        div()
                            .look(label_look_of(is_reached(stage, place)))
                            .child(step.label()),
                    )
            }))
    }
}

struct PackStep {
    key: Key,
    shop: Signal<Shop>,
}

roots!(PackStep);

impl PackStep {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderRoots for PackStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { shop, .. } = self;

        let shop = shop;
        let can_pack = shop.read().can_pack();
        let hint = shop.read().pack_hint();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Pick and pack"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(hint),
            )
            .child(
                div()
                    .look(Look::new().mt_3().flex().flex_wrap().gap_2())
                    .child(
                        Button::new()
                            .disabled(!can_pack)
                            .on_click({
                                let shop = shop.clone();
                                move |_| shop.write().pack()
                            })
                            .child("Mark as packed"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| shop.write().cancel())
                            .child("Cancel order"),
                    ),
            )
    }
}

struct ShipStep {
    key: Key,
    shop: Signal<Shop>,
}

component!(ShipStep);

impl ShipStep {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for ShipStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let error = shop.read().tracking_error.clone();
        let draft = shop.read().tracking_draft.clone();
        let submit = {
            let shop = shop.clone();
            move |_: FormEvent| {
                prevent_default();
                shop.write().ship();
            }
        };
        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_3())
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(error.is_some())
                        .child(
                            FieldLabel::new()
                                .look(Look::new().mb_1p5())
                                .child("Tracking number"),
                        )
                        .child(
                            Input::new()
                                .value(draft)
                                .placeholder("FMP48215500")
                                .on_value_change({
                                    let shop = shop.clone();
                                    move |text: String| shop.write().change_tracking(text)
                                }),
                        )
                        .child(ErrorPresence::new().error(error)),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().gap_2())
                        .child(Button::new().r#type("submit").child("Mark as shipped"))
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| shop.write().cancel())
                                .child("Cancel and restock"),
                        ),
                ),
        )
    }
}

struct SettledStep {
    key: Key,
    title: &'static str,
    line: String,
    action: Option<&'static str>,
    on_action: EventHandler<()>,
}

roots!(SettledStep);

impl SettledStep {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: String::new(),
            action: None,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn action(mut self, action: &'static str) -> Self {
        self.action = Some(action);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderRoots for SettledStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            title,
            line,
            action,
            on_action,
            ..
        } = self;

        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(line),
            )
            .when_some(action, |parent, action| {
                parent.child(
                    Button::new()
                        .look(Look::new().mt_3())
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| on_action.call(()))
                        .child(action),
                )
            })
    }
}

pub struct FulfilmentCard {
    key: Key,
    shop: Signal<Shop>,
}

component!(FulfilmentCard);

#[allow(dead_code)]
impl FulfilmentCard {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for FulfilmentCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let current = shop.read().current().cloned();
        let Some(order) = current else {
            return Empty.into_any_element();
        };
        let tracking = order.tracking.unwrap_or_default();
        html::tag()
            .look(card_look())
            .tabindex(-1)
            .data("fulfilment", true)
            .child(
                AnimatedSize::new()
                    .content_look(Look::new().flex().flex_col().gap_0p5())
                    .child(match order.stage {
                        Stage::New => PackStep::new(shop).into_any_element(),
                        Stage::Packed => ShipStep::new(shop).into_any_element(),
                        Stage::Shipped => SettledStep::new()
                            .title("On the way")
                            .line(format!("Fenmark Post, {tracking}"))
                            .action("Mark as delivered")
                            .on_action(move |()| shop.write().deliver())
                            .into_any_element(),
                        Stage::Delivered => SettledStep::new()
                            .title("Delivered")
                            .line(format!("Nothing left to do. The parcel was {tracking}."))
                            .on_action(move |()| {})
                            .into_any_element(),
                        Stage::Cancelled => SettledStep::new()
                            .title("Cancelled")
                            .line("Its items are free for other orders.")
                            .action("Reopen order")
                            .on_action(move |()| shop.write().reopen())
                            .into_any_element(),
                    }),
            )
            .into_any_element()
    }
}
