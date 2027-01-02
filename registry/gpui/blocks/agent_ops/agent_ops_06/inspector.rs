use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::json_view::JsonView;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::data::{Delivery, DeliveryStatus, headers_of, payload_of};
use super::session::{InspectorTab, tab_of};

fn inspector_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn response_body_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .block()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.0))
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn json_look() -> Look {
    Look::new()
        .bg(theme().card)
        .max_h_56()
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

pub fn code_variant_of(status: DeliveryStatus) -> BadgeVariant {
    match status {
        DeliveryStatus::Done => BadgeVariant::Success,
        DeliveryStatus::Failed => BadgeVariant::Destructive,
        DeliveryStatus::Pending => BadgeVariant::Info,
    }
}

pub fn code_word_of(delivery: &Delivery) -> String {
    let Some(code) = delivery.code else {
        return String::from("Sending");
    };
    code.to_string()
}

fn code_phrase_of(delivery: &Delivery) -> String {
    match delivery.code {
        None => String::from("Sending"),
        Some(200) => String::from("200 OK"),
        Some(500) => String::from("500 Internal Server Error"),
        Some(code) => code.to_string(),
    }
}

fn attempt_word_of(attempt: u32) -> String {
    if attempt == 1 {
        return String::from("First attempt");
    }
    format!("Attempt {attempt}")
}

fn timing_of(delivery: &Delivery) -> String {
    let attempt = attempt_word_of(delivery.attempt);
    let Some(ms) = delivery.ms else {
        return attempt;
    };
    format!("{attempt} · {ms} ms")
}

fn response_body_of(delivery: &Delivery) -> &'static str {
    if delivery.status == DeliveryStatus::Pending {
        return "Waiting for the endpoint to answer";
    }
    delivery.response_body
}

pub struct Inspector {
    key: Key,
    delivery: Delivery,
    tab: InspectorTab,
    on_tab_change: EventHandler<InspectorTab>,
}

component!(Inspector);

#[allow(dead_code)]
impl Inspector {
    #[track_caller]
    pub fn new(delivery: Delivery, tab: InspectorTab) -> Self {
        Self {
            key: Key::here(),
            delivery,
            tab,
            on_tab_change: Callback::new(|_| {}),
        }
    }

    pub fn on_tab_change(mut self, on_tab_change: impl Fn(InspectorTab) + 'static) -> Self {
        self.on_tab_change = Callback::new(on_tab_change);
        self
    }
}

impl RenderOnce for Inspector {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            delivery,
            tab,
            on_tab_change,
            ..
        } = self;

        let code_phrase = code_phrase_of(&delivery);
        let response_body = response_body_of(&delivery);
        let timing = timing_of(&delivery);
        let payload = payload_of(&delivery);
        let headers = headers_of(&delivery);
        let change_tab = move |next: String| {
            let Some(found) = tab_of(&next) else {
                return;
            };
            on_tab_change.call(found);
        };

        div()
            .look(inspector_look())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2p5()
                                    .gap_y_1(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Response"),
                            )
                            .child(
                                Badge::new()
                                    .look(Look::new().transition(
                                        Moves::COLORS,
                                        300,
                                        Curve::Default,
                                    ))
                                    .variant(code_variant_of(delivery.status))
                                    .child(
                                        Swap::new()
                                            .swap_key(code_phrase.clone())
                                            .content(move || code_phrase.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(timing),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().font_family(MONO), response_body_look()]))
                            .child(
                                Swap::new()
                                    .swap_key(response_body)
                                    .content(move || response_body),
                            ),
                    ),
            )
            .child(
                Tabs::new()
                    .look(Look::new().gap_2())
                    .value(tab.value())
                    .on_value_change(change_tab)
                    .child(
                        TabsList::new()
                            .variant(TabsListVariant::Segmented)
                            .aria_label("What was sent")
                            .child(TabsTab::new().value("payload").child("Payload"))
                            .child(TabsTab::new().value("headers").child("Headers")),
                    )
                    .child(
                        AnimatedSize::new()
                            .child(
                                TabsPanel::new()
                                    .value("payload")
                                    .child(JsonView::new().look(json_look()).value(payload)),
                            )
                            .child(
                                TabsPanel::new()
                                    .value("headers")
                                    .child(JsonView::new().look(json_look()).value(headers)),
                            ),
                    ),
            )
    }
}
