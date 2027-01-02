use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowLeftIcon, CheckIcon, CircleCheckIcon, CircleXIcon, EyeIcon, EyeOffIcon, LoaderIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{Delivery, DeliveryStatus, Endpoint, HOURS, HourBucket};
use super::endpoint_list::{health_dot_of, health_word_of, move_between_rows};
use super::inspector::{Inspector, code_variant_of, code_word_of};
use super::session::{
    DayTotals, InspectorTab, RotateStatus, WebhookAction, WebhookState, deliveries_of, health_of,
    hours_of, totals_of,
};

const RATE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const HEALTH_WORDS: [&str; 3] = ["Healthy", "Retrying", "Failing"];

const SECRET_PREFIX: &str = "whsec_";

const SHOWN_TAIL: usize = 4;

const INSPECTOR_KEY: &str = "inspector";

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn dot_look() -> Look {
    Look::new()
        .size_2()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn bar_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .origin(0.5, 1.0)
        .rounded_t(px(2.0))
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
}

fn delivery_row_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn secret_code_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .h_8()
        .min_w_0()
        .flex_1()
        .truncate()
        .rounded(theme().radius_md)
        .px_2p5()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(2.0))
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn secret_box_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .h_8()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .pl_2p5()
        .pr_1()
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn health_words() -> Vec<String> {
    let words = HEALTH_WORDS.map(String::from);
    Vec::from(words)
}

fn retry_state_of(status: DeliveryStatus) -> MorphState {
    match status {
        DeliveryStatus::Failed => MorphState::Idle,
        DeliveryStatus::Pending => MorphState::Busy,
        DeliveryStatus::Done => MorphState::Done,
    }
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Retry", "Retrying", "Delivered")
}

fn masked_of(secret: &str) -> String {
    let start = secret.len().saturating_sub(SHOWN_TAIL);
    let tail = &secret[start..];
    format!("{SECRET_PREFIX}••••••••••••{tail}")
}

fn shown_secret_of(secret: &str, is_shown: bool) -> String {
    if is_shown {
        return secret.to_string();
    }
    masked_of(secret)
}

fn reveal_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide the signing secret";
    }
    "Show the signing secret"
}

fn delivered_word_of(totals: DayTotals) -> String {
    let total = totals.ok + totals.failed;
    if total == 0 {
        return String::from("No delivery in the last 24 hours");
    }
    if totals.failed == 0 {
        return format!("{total} delivered, none failed");
    }
    format!("{total} sent, {} failed", totals.failed)
}

fn max_total_of(hours: &[HourBucket]) -> u32 {
    let mut max: u32 = 1;
    for bucket in hours {
        let total = bucket.ok + bucket.failed;
        max = max.max(total);
    }
    max
}

fn bar_style_at(hours: &[HourBucket], hour: usize) -> Look {
    let Some(bucket) = hours.get(hour) else {
        return Look::new();
    };
    let max = max_total_of(hours);
    let total = bucket.ok + bucket.failed;
    let ratio = f64::from(total) / f64::from(max);
    let share = ratio.max(0.06);
    Look::new().scale_y(share as f32)
}

fn bar_tone_at(hours: &[HourBucket], hour: usize) -> Look {
    let has_failed = hours.get(hour).is_some_and(|bucket| bucket.failed > 0);
    if has_failed {
        return Look::new().bg(theme().destructive);
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn row_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().foreground.opacity(0.05));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.985)
            .bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn pressed_button_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn shows_retry(delivery: &Delivery) -> bool {
    let was_sent_again = delivery.attempt > 1;
    let is_settled = delivery.status == DeliveryStatus::Done;
    was_sent_again || !is_settled
}

fn status_key_of(status: DeliveryStatus) -> &'static str {
    match status {
        DeliveryStatus::Done => "done",
        DeliveryStatus::Failed => "failed",
        DeliveryStatus::Pending => "pending",
    }
}

fn mark_icon_of(status: DeliveryStatus) -> AnyElement {
    match status {
        DeliveryStatus::Done => CircleCheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        DeliveryStatus::Failed => CircleXIcon::new()
            .look(Look::new().text_color(theme().destructive_ink).size_4())
            .into_any_element(),
        DeliveryStatus::Pending => LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
    }
}

fn delivery_in(deliveries: &[Delivery], id: &str) -> Option<Delivery> {
    let found = deliveries.iter().find(|delivery| delivery.id == id);
    found.copied()
}

fn shown_delivery_of(deliveries: &[Delivery], open_id: Option<&'static str>) -> Vec<Delivery> {
    let Some(id) = open_id else {
        return Vec::new();
    };
    let found = delivery_in(deliveries, id);
    found.into_iter().collect()
}

struct HourStrip {
    key: Key,
    hours: Vec<HourBucket>,
    summary: String,
}

component!(HourStrip);

impl HourStrip {
    #[track_caller]
    pub fn new(hours: Vec<HourBucket>) -> Self {
        Self {
            key: Key::here(),
            hours,
            summary: String::new(),
        }
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }
}

impl RenderOnce for HourStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hours, summary, .. } = self;

        let label = format!("Deliveries per hour over 24 hours. {summary}");

        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().h_10().items_end().gap(px(3.0)))
                    .role(Role::Image)
                    .aria_label(label)
                    .children((0..HOURS).map(|hour| {
                        div().id(hour).look(cn([
                            bar_style_at(&hours, hour),
                            cn([bar_look(), bar_tone_at(&hours, hour)]),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .text_size(px(11.0)),
                    )
                    .data("aria-hidden", true)
                    .child(div().child("24 h ago"))
                    .child(div().child("Now")),
            )
    }
}

struct DeliveryRow {
    key: Key,
    delivery: Delivery,
    index: usize,
    count: usize,
    is_open: bool,
    has_retry_column: bool,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
    on_retry: EventHandler<&'static str>,
}

component!(DeliveryRow);

impl DeliveryRow {
    #[track_caller]
    pub fn new(delivery: Delivery) -> Self {
        Self {
            key: Key::here(),
            delivery,
            index: 0,
            count: 0,
            is_open: false,
            has_retry_column: false,
            pressed: None,
            on_open: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn has_retry_column(mut self, has_retry_column: bool) -> Self {
        self.has_retry_column = has_retry_column;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(&'static str) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for DeliveryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            delivery,
            index,
            count,
            is_open,
            has_retry_column,
            pressed,
            on_open,
            on_retry,
            ..
        } = self;

        let id = delivery.id;
        let open_control = format!("delivery-{id}");
        let is_open_pressed = pressed == Some(open_control.as_str());
        let tone = row_tone_of(is_open);
        let row_look = cn([delivery_row_look(), tone, pressed_quiet_of(is_open_pressed)]);
        let retry_control = format!("retry-{id}");
        let is_retry_pressed = pressed == Some(retry_control.as_str());
        let retry_look = pressed_button_of(is_retry_pressed);
        let code_word = code_word_of(&delivery);
        let status_key = status_key_of(delivery.status);
        let shows_retry_now = shows_retry(&delivery);

        div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(
                html::button()
                    .look(row_look)
                    .data("row", true)
                    .aria_expanded(is_open)
                    .on_click({
                        let id = id;
                        move |_| on_open.call(id)
                    })
                    .on_key_down(move |event| move_between_rows(event, index, count))
                    .child(
                        Swap::new()
                            .look(Look::new().size_4().flex_shrink_0())
                            .swap_key(status_key)
                            .content({
                                let delivery = delivery.clone();
                                move || mark_icon_of(delivery.status)
                            }),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .child(delivery.event.name()),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().tabular().transition(
                                Moves::COLORS,
                                300,
                                Curve::Default,
                            ))
                            .variant(code_variant_of(delivery.status))
                            .child(
                                Swap::new()
                                    .swap_key(code_word.clone())
                                    .content(move || code_word.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .w_16()
                                    .flex_shrink_0()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular()
                                    .at_container(px(384.0), |look| look.block()),
                            )
                            .child(delivery.time),
                    ),
            )
            .when(has_retry_column, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .w(rems(5.5))
                                .flex_shrink_0()
                                .justify_end(),
                        )
                        .when(shows_retry_now, |parent| {
                            parent.child(
                                MorphButton::new()
                                    .look(retry_look)
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .state(retry_state_of(delivery.status))
                                    .labels(retry_labels())
                                    .on_click(move |_| on_retry.call(id)),
                            )
                        }),
                )
            })
    }
}

struct SecretRow {
    key: Key,
    secret: &'static str,
    is_shown: bool,
    rotate: RotateStatus,
    on_action: EventHandler<WebhookAction>,
}

component!(SecretRow);

impl SecretRow {
    #[track_caller]
    pub fn new(rotate: RotateStatus) -> Self {
        Self {
            key: Key::here(),
            secret: "",
            is_shown: false,
            rotate,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn secret(mut self, secret: &'static str) -> Self {
        self.secret = secret;
        self
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WebhookAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for SecretRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            secret,
            is_shown,
            rotate,
            on_action,
            ..
        } = self;

        let is_asking = rotate == RotateStatus::Asking;
        let is_rotated = rotate == RotateStatus::Rotated;
        let shown_secret = shown_secret_of(secret, is_shown);
        let reveal_label = reveal_label_of(is_shown);

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Signing secret"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        div()
                            .look(
                                cn([Look::new().font_family(MONO), secret_code_look()]),
                            )
                            .child(shown_secret),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_pressed(is_shown)
                            .aria_label(reveal_label)
                            .on_click({
                                let on_action = on_action.clone();
                                move |_| on_action.call(WebhookAction::SecretToggled)
                            })
                            .child(
                                Swap::new()
                                    .swap_key(is_shown.to_string())
                                    .content(move || {
                                        if is_shown {
                                            EyeOffIcon::new().into_any_element()
                                        } else {
                                            EyeIcon::new().into_any_element()
                                        }
                                    }),
                            ),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .aria_expanded(is_asking)
                            .disabled(is_rotated)
                            .on_click({
                                let on_action = on_action.clone();
                                move |_| on_action.call(WebhookAction::RotateAsked)
                            })
                            .child("Rotate"),
                    ),
            )
            .child(
                Fold::new()
                    .open(is_asking)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().destructive.opacity(0.1))
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_3()
                                    .gap_y_2()
                                    .rounded(theme().radius_lg)
                                    .p_2p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_48()
                                            .flex_1()
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        "Rotate the secret? Deliveries signed with the old one are refused from that moment.",
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Destructive)
                                            .on_click({
                                                let on_action = on_action.clone();
                                                move |_| on_action.call(WebhookAction::Rotated)
                                            })
                                            .child("Rotate secret"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click({
                                                let on_action = on_action.clone();
                                                move |_| on_action.call(WebhookAction::RotateCancelled)
                                            })
                                            .child("Keep it"),
                                    ),
                            ),
                    ),
            )
            .child(
                Fold::new()
                    .open(is_rotated)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .flex_col()
                                    .gap_2p5()
                                    .rounded(theme().radius_lg)
                                    .p_2p5()
                                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        CheckIcon::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().success_foreground)
                                                    .size_3p5()
                                                    .flex_shrink_0(),
                                            ),
                                    )
                                    .child(
                                        "New secret, shown once. Copy it before you close this",
                                    ),
                            )
                            .child(
                                div()
                                    .look(secret_box_look())
                                    .child(
                                        div()
                                            .look(
                                                cn([
                                                    Look::new().font_family(MONO),
                                                    Look::new()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .truncate()
                                                        .font_family(MONO)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                ]),
                                            )
                                            .child(secret),
                                    )
                                    .child(
                                        CopyButton::new()
                                            .text(secret)
                                            .label("Copy the new signing secret"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().self_end())
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| {
                                        on_action.call(WebhookAction::RotateDone)
                                    })
                                    .child("Done"),
                            ),
                    ),
            )
    }
}

struct InspectorItem {
    key: Key,
    delivery: Delivery,
    presence: PresenceRow,
    motion: PresenceMotion,
    tab: InspectorTab,
    on_tab_change: EventHandler<InspectorTab>,
}

component!(InspectorItem);

impl InspectorItem {
    #[track_caller]
    pub fn new(
        delivery: Delivery,
        presence: PresenceRow,
        motion: PresenceMotion,
        tab: InspectorTab,
    ) -> Self {
        Self {
            key: Key::here(),
            delivery,
            presence,
            motion,
            tab,
            on_tab_change: Callback::new(|_| {}),
        }
    }

    pub fn on_tab_change(mut self, on_tab_change: impl Fn(InspectorTab) + 'static) -> Self {
        self.on_tab_change = Callback::new(on_tab_change);
        self
    }
}

impl RenderOnce for InspectorItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            delivery,
            presence,
            motion,
            tab,
            on_tab_change,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                Inspector::new(delivery, tab).on_tab_change(move |event| on_tab_change.call(event)),
            )
            .carried(presence)
    }
}

pub struct EndpointDetail {
    key: Key,
    endpoint: Endpoint,
    state: WebhookState,
    pressed: Option<&'static str>,
    on_action: EventHandler<WebhookAction>,
    on_back: EventHandler<()>,
    on_retry: EventHandler<&'static str>,
}

component!(EndpointDetail);

#[allow(dead_code)]
impl EndpointDetail {
    #[track_caller]
    pub fn new(endpoint: Endpoint, state: WebhookState) -> Self {
        Self {
            key: Key::here(),
            endpoint,
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_back: Callback::new(|_| {}),
            on_retry: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WebhookAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_back(mut self, on_back: impl Fn(()) + 'static) -> Self {
        self.on_back = Callback::new(on_back);
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(&'static str) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }
}

impl RenderOnce for EndpointDetail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            endpoint,
            state,
            pressed,
            on_action,
            on_back,
            on_retry,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let health = health_of(&state, &endpoint.id);
        let hours = hours_of(&state, &endpoint);
        let totals = totals_of(&hours);
        let deliveries = deliveries_of(&state, &endpoint.id);
        let count = deliveries.len();
        let has_deliveries = count > 0;
        let has_retry_column = deliveries.iter().any(shows_retry);
        let summary = delivered_word_of(totals);
        let shown_delivery = shown_delivery_of(&deliveries, state.open_delivery_id);
        let inspector = use_presence_list(
            window,
            cx,
            &shown_delivery,
            |_| INSPECTOR_KEY,
            PresenceMode::Sync,
        );
        let own_dot_look = cn([dot_look(), health_dot_of(health)]);
        let health_word = health_word_of(health);
        let is_back_pressed = pressed == Some("back");
        let back_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .ml_neg_2()
                .self_start()
                .at_container(px(896.0), |look| look.hidden()),
            pressed_button_of(is_back_pressed),
        ]);
        let open_delivery = {
            let on_action = on_action.clone();
            move |id: &'static str| on_action.call(WebhookAction::DeliveryOpened(id))
        };
        let change_tab = {
            let on_action = on_action.clone();
            move |tab: InspectorTab| on_action.call(WebhookAction::Tab(tab))
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .role(Role::Region)
            .aria_label("Endpoint")
            .child(
                Button::new()
                    .look(back_look)
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .data("back", true)
                    .on_click(move |_| on_back.call(()))
                    .child(ArrowLeftIcon::new())
                    .child("Endpoints"),
            )
            .child(
                div()
                    .look(card_look())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(own_dot_look).data("aria-hidden", true))
                                    .child(
                                        WordRoll::new().text(health_word).labels(health_words()),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .font_family(MONO)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(endpoint.url.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_baseline()
                                            .gap_x_2p5()
                                            .gap_y_1(),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .value(totals.rate)
                                            .format(RATE_FORMAT)
                                            .suffix("%"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("answered with a success in 24 hours"),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(Look::new().ml_auto())
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative"),
                                    ),
                            )
                            .child(HourStrip::new(hours).summary(summary.clone()))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(summary),
                            ),
                    )
                    .child(
                        SecretRow::new(state.rotate)
                            .secret(endpoint.secret)
                            .is_shown(state.is_secret_shown)
                            .on_action(move |event| on_action.call(event)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Recent deliveries"),
                            )
                            .when(
                                !has_deliveries,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0)),
                                                )
                                                .child(
                                                    "Nothing was sent here yet. The first event shows up in this list.",
                                                ),
                                        )
                                },
                            )
                            .child(
                                div()
                                    .look(Look::new().mx_neg_2().flex().flex_col())
                                    .role(Role::List)
                                    .children(
                                        deliveries
                                            .into_iter()
                                            .enumerate()
                                            .map(|(index, delivery)| {
                                                div()
                                                    .id(delivery.id)
                                                    .child(
                                                        DeliveryRow::new(delivery)
                                                            .index(index)
                                                            .count(count)
                                                            .is_open(state.open_delivery_id == Some(delivery.id))
                                                            .has_retry_column(has_retry_column)
                                                            .pressed(pressed)
                                                            .on_open(open_delivery.clone())
                                                            .on_retry({
                                                                let on_retry = on_retry.clone();
                                                                move |event| on_retry.call(event)
                                                            }),
                                                    )
                                            }),
                                    ),
                            )
                            .children(
                                inspector
                                    .rows()
                                    .into_iter()
                                    .map(|row| {
                                        InspectorItem::new(
                                                row.item,
                                                row.presence,
                                                motion,
                                                state.tab,
                                            )
                                            .key(row.key)
                                            .on_tab_change(change_tab.clone())
                                    }),
                            ),
                    ),
            )
    }
}
