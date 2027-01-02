use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, PlusIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::toggle::{Toggle, ToggleSize, ToggleVariant};

use super::data::{EVENT_NAMES, Endpoint, EventName};
use super::session::{
    DayTotals, FormPhase, FormState, Health, WebhookAction, WebhookState, health_of, hours_of,
    totals_of,
};

const RATE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn dot_look() -> Look {
    Look::new()
        .size_2()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn list_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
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

pub fn health_word_of(health: Health) -> &'static str {
    match health {
        Health::Healthy => "Healthy",
        Health::Retrying => "Retrying",
        Health::Failing => "Failing",
    }
}

pub fn health_dot_of(health: Health) -> Look {
    match health {
        Health::Healthy => Look::new().bg(theme().success),
        Health::Retrying => Look::new().bg(theme().info).animate(Animation::Pulse),
        Health::Failing => Look::new().bg(theme().destructive),
    }
}

fn rate_text_of(rate: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &RATE_FORMAT);
    let Ok(format) = format else {
        return format!("{rate}%");
    };
    let text = format.format(rate);
    format!("{text}%")
}

pub fn short_url_of(url: &str) -> String {
    url.replacen("https://", "", 1)
}

fn row_tone_of(is_selected: bool) -> Look {
    if is_selected {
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

fn step_of(key: &WebKey) -> isize {
    if *key == WebKey::ArrowDown {
        return 1;
    }
    if *key == WebKey::ArrowUp {
        return -1;
    }
    0
}

pub fn move_between_rows(event: KeyDownEvent, index: usize, count: usize) {
    let step = step_of(&html::key_of(&event));
    if step == 0 {
        return;
    }
    let Some(next) = index.checked_add_signed(step) else {
        return;
    };
    if next >= count {
        return;
    }
    prevent_default();
    move_between_rows_script(step);
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RowLook {
    health: Health,
    totals: DayTotals,
    is_selected: bool,
}

fn row_look_of(state: &WebhookState, endpoint: &Endpoint) -> RowLook {
    let health = health_of(state, &endpoint.id);
    let hours = hours_of(state, endpoint);
    let totals = totals_of(&hours);
    let is_selected = state.selected_id == endpoint.id;
    RowLook {
        health,
        totals,
        is_selected,
    }
}

fn created_secret_of(form: &FormState) -> Option<&'static str> {
    if form.phase != FormPhase::Created {
        return None;
    }
    form.secret
}

fn endpoint_id_of(endpoint: &Endpoint) -> String {
    endpoint.id.clone()
}

struct EndpointItem {
    key: Key,
    endpoint: Endpoint,
    index: usize,
    count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: WebhookState,
    pressed: Option<&'static str>,
    on_select: EventHandler<String>,
}

component!(EndpointItem);

impl EndpointItem {
    #[track_caller]
    pub fn new(
        endpoint: Endpoint,
        presence: PresenceRow,
        motion: PresenceMotion,
        state: WebhookState,
    ) -> Self {
        Self {
            key: Key::here(),
            endpoint,
            index: 0,
            count: 0,
            presence,
            motion,
            state,
            pressed: None,
            on_select: Callback::new(|_| {}),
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

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for EndpointItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            endpoint,
            index,
            count,
            presence,
            motion,
            state,
            pressed,
            on_select,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let look = row_look_of(&state, &endpoint);
        let id = endpoint.id.clone();
        let selected_id = id.clone();
        let control = format!("endpoint-{id}");
        let is_pressed = pressed == Some(control.as_str());
        let tone = row_tone_of(look.is_selected);
        let own_row_look = cn([row_look(), tone, pressed_quiet_of(is_pressed)]);
        let own_dot_look = cn([dot_look(), health_dot_of(look.health)]);
        let health_word = health_word_of(look.health);
        let short_url = short_url_of(&endpoint.url);
        let total = look.totals.ok + look.totals.failed;
        let has_traffic = total > 0;
        let rate = rate_text_of(look.totals.rate);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                html::button()
                    .look(own_row_look)
                    .data("row", true)
                    .data(format!("endpoint={id}"), true)
                    .aria_pressed(look.is_selected)
                    .on_click(move |_| on_select.call(selected_id.clone()))
                    .on_key_down(move |event| move_between_rows(event, index, count))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(div().look(own_dot_look).data("aria-hidden", true))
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
                                    .child(short_url),
                            )
                            .child(div().look(Look::new().sr_only()).child(health_word))
                            .map(|parent| {
                                if has_traffic {
                                    return parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(rate),
                                    );
                                }
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("No delivery yet"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1().pl_4())
                            .children(endpoint.events.iter().map(|event| {
                                Badge::new()
                                    .key(event.name())
                                    .look(Look::new().font_family(MONO).text_size(px(11.0)))
                                    .variant(BadgeVariant::Secondary)
                                    .child(event.name())
                            })),
                    ),
            )
            .carried(presence)
    }
}

struct EventToggle {
    key: Key,
    event: EventName,
    is_on: bool,
    on_action: EventHandler<WebhookAction>,
}

component!(EventToggle);

impl EventToggle {
    #[track_caller]
    pub fn new(event: EventName) -> Self {
        Self {
            key: Key::here(),
            event,
            is_on: false,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(WebhookAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for EventToggle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            event,
            is_on,
            on_action,
            ..
        } = self;

        Toggle::new()
            .look(
                Look::new()
                    .gap_1()
                    .rounded_full()
                    .px_2p5()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .size(ToggleSize::Sm)
            .variant(ToggleVariant::Outline)
            .pressed(is_on)
            .on_pressed_change({
                let event = event.clone();
                move |_: bool| on_action.call(WebhookAction::EventToggled(event))
            })
            .when(is_on, |parent| {
                parent.child(CheckIcon::new().look(Look::new().size_3()))
            })
            .child(event.name())
    }
}

struct EndpointForm {
    key: Key,
    form: FormState,
    pressed: Option<&'static str>,
    on_action: EventHandler<WebhookAction>,
    on_close: EventHandler<()>,
}

component!(EndpointForm);

impl EndpointForm {
    #[track_caller]
    pub fn new(form: FormState) -> Self {
        Self {
            key: Key::here(),
            form,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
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

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for EndpointForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            form,
            pressed,
            on_action,
            on_close,
            ..
        } = self;

        let url_id = use_id(window, cx);
        let url_for = url_id.clone();
        let is_invalid = form.error.is_some();
        let is_create_pressed = pressed == Some("create");
        let create_look = pressed_solid_of(is_create_pressed);
        let submit = {
            let on_action = on_action.clone();
            move |_: FormEvent| {
                prevent_default();
                on_action.call(WebhookAction::Created);
            }
        };

        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_3())
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(Label::new().r#for(url_for).child("Endpoint URL"))
                        .child(
                            Input::new()
                                .look(Look::new().font_family(MONO))
                                .id(url_id)
                                .data("form-first", true)
                                .r#type("url")
                                .placeholder("https://example.com/hooks")
                                .aria_invalid(is_invalid)
                                .value(form.url.clone())
                                .on_value_change({
                                    let on_action = on_action.clone();
                                    move |text: String| {
                                        on_action.call(WebhookAction::UrlTyped(text))
                                    }
                                }),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .line_height(relative(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Events"),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_wrap().gap_1())
                                .role(Role::Group)
                                .aria_label("Events")
                                .children(EVENT_NAMES.into_iter().map(|event| {
                                    EventToggle::new(event)
                                        .key(event.name())
                                        .is_on(form.events.contains(&event))
                                        .on_action({
                                            let on_action = on_action.clone();
                                            move |event| on_action.call(event)
                                        })
                                })),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().empty(|look| look.hidden()))
                        .when_some(form.error, |parent, error| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(error),
                            )
                        }),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_end().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_close.call(()))
                                .child("Cancel"),
                        )
                        .child(
                            Button::new()
                                .look(create_look)
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .child("Create endpoint"),
                        ),
                ),
        )
    }
}

struct CreatedNotice {
    key: Key,
    secret: &'static str,
    on_done: EventHandler<()>,
}

component!(CreatedNotice);

impl CreatedNotice {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            secret: "",
            on_done: Callback::new(|_| {}),
        }
    }

    pub fn secret(mut self, secret: &'static str) -> Self {
        self.secret = secret;
        self
    }

    pub fn on_done(mut self, on_done: impl Fn(()) + 'static) -> Self {
        self.on_done = Callback::new(on_done);
        self
    }
}

impl RenderOnce for CreatedNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            secret, on_done, ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        CheckIcon::new().look(
                            Look::new()
                                .text_color(theme().success_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child("Endpoint created"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Its signing secret is shown once. Copy it before you close this."),
            )
            .child(
                div()
                    .look(secret_box_look())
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
                            .child(secret),
                    )
                    .child(
                        CopyButton::new()
                            .text(secret)
                            .label("Copy the signing secret"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().self_end())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_done.call(()))
                    .child("Done"),
            )
    }
}

pub struct EndpointList {
    key: Key,
    state: WebhookState,
    pressed: Option<&'static str>,
    on_action: EventHandler<WebhookAction>,
    on_select: EventHandler<String>,
    on_open_form: EventHandler<()>,
    on_close_form: EventHandler<()>,
}

component!(EndpointList);

#[allow(dead_code)]
impl EndpointList {
    #[track_caller]
    pub fn new(state: WebhookState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_select: Callback::new(|_| {}),
            on_open_form: Callback::new(|_| {}),
            on_close_form: Callback::new(|_| {}),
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

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_open_form(mut self, on_open_form: impl Fn(()) + 'static) -> Self {
        self.on_open_form = Callback::new(on_open_form);
        self
    }

    pub fn on_close_form(mut self, on_close_form: impl Fn(()) + 'static) -> Self {
        self.on_close_form = Callback::new(on_close_form);
        self
    }
}

impl RenderOnce for EndpointList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_action,
            on_select,
            on_open_form,
            on_close_form,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(
            window,
            cx,
            &state.endpoints,
            endpoint_id_of,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let count = rows.len();
        let is_form_open = state.form.phase != FormPhase::Closed;
        let created_secret = created_secret_of(&state.form);
        let is_add_pressed = pressed == Some("add");
        let add_look = pressed_solid_of(is_add_pressed);

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Endpoints")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child("Webhooks"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Where agent events are sent"),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(add_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .data("add-endpoint", true)
                            .aria_expanded(is_form_open)
                            .disabled(is_form_open)
                            .on_click(move |_| on_open_form.call(()))
                            .child(PlusIcon::new())
                            .child("Add endpoint"),
                    ),
            )
            .child(
                Fold::new().open(is_form_open).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .rounded(theme().radius_xl)
                                .p_3()
                                .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                        )
                        .map(|parent| {
                            if let Some(secret) = created_secret {
                                return parent.child(
                                    CreatedNotice::new()
                                        .secret(secret)
                                        .on_done(move |event| on_close_form.call(event)),
                                );
                            }
                            parent.child(
                                EndpointForm::new(state.form.clone())
                                    .pressed(pressed)
                                    .on_action(move |event| on_action.call(event))
                                    .on_close(move |event| on_close_form.call(event)),
                            )
                        }),
                ),
            )
            .child(
                div().look(list_card_look()).child(
                    div()
                        .look(Look::new().flex().flex_col().gap_0p5())
                        .role(Role::List)
                        .children(rows.into_iter().enumerate().map(|(index, row)| {
                            EndpointItem::new(row.item, row.presence, motion, state.clone())
                                .key(row.key.clone())
                                .index(index)
                                .count(count)
                                .pressed(pressed)
                                .on_select({
                                    let on_select = on_select.clone();
                                    move |event| on_select.call(event)
                                })
                        })),
                ),
            )
    }
}

pub(super) fn move_between_rows_script(step: isize) {
    page::step_among("[data-row]", step as i64);
}
