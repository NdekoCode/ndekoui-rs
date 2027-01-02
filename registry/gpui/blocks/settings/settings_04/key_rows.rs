use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, HourglassIcon, KeyIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::data::{ApiKey, Environment, IDLE_AFTER_DAYS};
use super::hold_button::HoldButton;
use super::session::masked_key_of;

pub const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions::new();

fn row_toggle_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto])
        .items_start()
        .gap_x_3()
        .px_4()
        .py_3()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn chevron_box_look() -> Look {
    Look::new()
        .flex()
        .size_7()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .w_full()
        .max_w_4()
        .origin(0.5, 1.0)
        .scale_y(1.0)
        .rounded_t(px(3.0))
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.scale_y(0.0))
}

const LOWEST_BAR_PERCENT: f64 = 6.0;

const BAR_STAGGER_MS: usize = 18;

fn count_text_of(value: u32) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &COUNT_FORMAT);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

fn environment_color_of(environment: Environment) -> &'static str {
    match environment {
        Environment::Live => "var(--success)",
        Environment::Test => "var(--info)",
    }
}

fn is_idle(key: &ApiKey) -> bool {
    key.idle_days.is_some_and(|days| days >= IDLE_AFTER_DAYS)
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

fn total_of(values: &[u32]) -> u32 {
    values.iter().sum()
}

fn highest_of(values: &[u32]) -> u32 {
    let highest = values.iter().max();
    highest.copied().unwrap_or(0)
}

fn requests_line_of(total: u32) -> String {
    if total == 1 {
        return "1 request".to_string();
    }
    let count = count_text_of(total);
    format!("{count} requests")
}

fn spend_of(key: &ApiKey) -> f64 {
    let cents = f64::from(key.spend_cents);
    cents / 100.0
}

fn idle_badge_text_of(key: &ApiKey) -> Option<String> {
    if !is_idle(key) {
        return None;
    }
    let days = key.idle_days?;
    Some(format!("Idle for {days} days"))
}

fn idle_note_of(key: &ApiKey) -> Option<String> {
    if !is_idle(key) {
        return None;
    }
    let last_used = key.last_used;
    Some(format!(
        "No request since {last_used}. If nothing needs it any more, revoke it."
    ))
}

fn bar_style_of(count: u32, highest: u32, index: usize) -> Look {
    let share = f64::from(count) / f64::from(highest);
    let share_percent = share * 100.0;
    let percent = share_percent.max(LOWEST_BAR_PERCENT);
    let delay = index * BAR_STAGGER_MS;
    Look::new()
        .h(relative(percent as f32 / 100.0))
        .transition_delay(delay as u64)
}

fn is_id(current: &Option<String>, id: &str) -> bool {
    current.as_deref() == Some(id)
}

fn key_id_of(key: &ApiKey) -> String {
    key.id.clone()
}

struct UsageBars {
    key: Key,
    requests: [u32; 14],
}

component!(UsageBars);

impl UsageBars {
    #[track_caller]
    pub fn new(requests: [u32; 14]) -> Self {
        Self {
            key: Key::here(),
            requests,
        }
    }
}

impl RenderOnce for UsageBars {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { requests, .. } = self;

        let highest = highest_of(&requests);
        let total = total_of(&requests);
        let has_requests = highest > 0;
        if !has_requests {
            return div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.03))
                        .text_color(theme().muted_foreground)
                        .flex()
                        .h_10()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_md)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("No requests in the last 14 days")
                .into_any_element();
        }
        let total_line = requests_line_of(total);
        let busiest = count_text_of(highest);
        let summary = format!("{total_line} over the last 14 days, {busiest} on the busiest day");
        div()
            .look(Look::new().flex().h_10().items_end().gap_1())
            .role(Role::Image)
            .aria_label(summary)
            .children(requests.iter().enumerate().map(|(index, count)| {
                div()
                    .id(format!("day-{index}"))
                    .look(cn([bar_style_of(*count, highest, index), bar_look()]))
            }))
            .into_any_element()
    }
}

struct KeyDetails {
    key: Key,
    api_key: ApiKey,
    is_demo_holding: bool,
    on_revoke: EventHandler<String>,
}

component!(KeyDetails);

impl KeyDetails {
    #[track_caller]
    pub fn new(api_key: ApiKey) -> Self {
        Self {
            key: Key::here(),
            api_key,
            is_demo_holding: false,
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn is_demo_holding(mut self, is_demo_holding: bool) -> Self {
        self.is_demo_holding = is_demo_holding;
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for KeyDetails {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            api_key,
            is_demo_holding,
            on_revoke,
            ..
        } = self;

        let scopes = api_key.access.scopes();
        let total = total_of(&api_key.requests);
        let requests_line = requests_line_of(total);
        let idle_note = idle_note_of(&api_key);
        let created_line = format!("{}, {}", api_key.created_by, api_key.created_on);
        let hint = format!("Press and hold for two seconds to revoke {}", api_key.name);
        let key_id = api_key.id.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .px_4()
                    .pt_1()
                    .pb_4()
                    .at_container(px(576.0), |look| look.pl(rems(3.75))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_x_6()
                            .gap_y_3()
                            .at_container(px(576.0), |look| look.grid_cols(2)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Scopes"),
                            )
                            .child(div().look(Look::new().flex().flex_wrap().gap_1()).children(
                                scopes.iter().map(|scope| {
                                    Badge::new()
                                        .key(*scope)
                                        .look(
                                            Look::new()
                                                .font_family(MONO)
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .variant(BadgeVariant::Secondary)
                                        .child(*scope)
                                }),
                            )),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Created"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_5())
                                            .seed(api_key.created_by),
                                    )
                                    .child(div().look(Look::new().truncate()).child(created_line)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(div().look(Look::new()).child("Requests, last 14 days"))
                            .child(div().look(Look::new().tabular()).child(requests_line)),
                    )
                    .child(UsageBars::new(api_key.requests)),
            )
            .when_some(idle_note, |parent, note| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(note),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(12.0))
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Apps that use this key stop working at once"),
                    )
                    .children(
                        HoldButton::new()
                            .label("Hold to revoke")
                            .hint(hint)
                            .is_demo_holding(is_demo_holding)
                            .on_complete(move |_| on_revoke.call(key_id.clone()))
                            .roots(window, cx),
                    ),
            )
    }
}

struct KeyRow {
    key: Key,
    api_key: ApiKey,
    is_open: bool,
    pressed: Option<&'static str>,
    is_demo_holding: bool,
    on_toggle: EventHandler<String>,
    on_revoke: EventHandler<String>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(KeyRow);

impl KeyRow {
    #[track_caller]
    pub fn new(api_key: ApiKey, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            api_key,
            is_open: false,
            pressed: None,
            is_demo_holding: false,
            on_toggle: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
            presence,
            motion,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_demo_holding(mut self, is_demo_holding: bool) -> Self {
        self.is_demo_holding = is_demo_holding;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for KeyRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            api_key,
            is_open,
            pressed,
            is_demo_holding,
            on_toggle,
            on_revoke,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let details = use_presence(window, cx, is_open, motion);
        let row_control = format!("row-{}", api_key.id);
        let is_pressed = pressed.is_some_and(|control| control == row_control);
        let masked = masked_key_of(api_key.environment, api_key.tail);
        let idle_badge = idle_badge_text_of(&api_key);
        let spend = spend_of(&api_key);
        let press = pressed_quiet_of(is_pressed);
        let own_chevron_box_look = cn([chevron_box_look(), press]);
        let turn = chevron_turn_of(is_open);
        let own_chevron_look = cn([chevron_look(), turn]);
        let color = environment_color_of(api_key.environment);
        let environment_label = api_key.environment.label();
        let toggled_id = api_key.id.clone();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        html::button()
                            .look(row_toggle_look())
                            .data(format!("row-toggle={}", api_key.id), true)
                            .aria_expanded(is_open)
                            .on_click(move |_| on_toggle.call(toggled_id.clone()))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_8()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(KeyIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_2()
                                                    .gap_y_1(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .min_w_0()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(api_key.name.clone()),
                                            )
                                            .child(
                                                Chip::new()
                                                    .color(css_color(color))
                                                    .child(environment_label),
                                            )
                                            .when_some(idle_badge, |parent, text| {
                                                parent.child(
                                                    Badge::new()
                                                        .variant(BadgeVariant::Warning)
                                                        .child(HourglassIcon::new())
                                                        .child(text),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_2()
                                                    .gap_y_0p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([
                                                        Look::new().font_family(MONO),
                                                        Look::new().font_family(MONO),
                                                    ]))
                                                    .child(masked),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new())
                                                    .data("aria-hidden", true)
                                                    .child("·"),
                                            )
                                            .child(
                                                div().child(format!(
                                                    "Created {}",
                                                    api_key.created_on
                                                )),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new())
                                                    .data("aria-hidden", true)
                                                    .child("·"),
                                            )
                                            .child(
                                                div().child(format!(
                                                    "Last used {}",
                                                    api_key.last_used
                                                )),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().items_end())
                                            .child(
                                                MotionNumber::new()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .value(spend)
                                                    .format(MONEY_FORMAT),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("this month"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(own_chevron_box_look)
                                            .child(ChevronDownIcon::new().look(own_chevron_look)),
                                    ),
                            ),
                    )
                    .when(details.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().overflow_hidden(), details.look()]))
                                .child(
                                    KeyDetails::new(api_key.clone())
                                        .is_demo_holding(is_demo_holding)
                                        .on_revoke(move |event| on_revoke.call(event)),
                                )
                                .carried(details),
                        )
                    }),
            )
            .carried(presence)
    }
}

pub struct KeyList {
    key: Key,
    keys: Vec<ApiKey>,
    open_id: Option<String>,
    pressed: Option<&'static str>,
    demo_holding_id: Option<String>,
    on_toggle: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(KeyList);

#[allow(dead_code)]
impl KeyList {
    #[track_caller]
    pub fn new(keys: Vec<ApiKey>) -> Self {
        Self {
            key: Key::here(),
            keys,
            open_id: None,
            pressed: None,
            demo_holding_id: None,
            on_toggle: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn open_id(mut self, open_id: Option<String>) -> Self {
        self.open_id = open_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn demo_holding_id(mut self, demo_holding_id: Option<String>) -> Self {
        self.demo_holding_id = demo_holding_id;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for KeyList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            keys,
            open_id,
            pressed,
            demo_holding_id,
            on_toggle,
            on_revoke,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(window, cx, &keys, key_id_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .children_look(|look| {
                        look.not_last(|look| {
                            look.border_b(theme().hairline).border_color(theme().border)
                        })
                    })
                    .flex()
                    .flex_col(),
            )
            .role(Role::List)
            .children(rows.into_iter().map(|row| {
                KeyRow::new(row.item.clone(), row.presence, motion)
                    .key(row.key.clone())
                    .is_open(is_id(&open_id, &row.key))
                    .pressed(pressed)
                    .is_demo_holding(is_id(&demo_holding_id, &row.key))
                    .on_toggle({
                        let on_toggle = on_toggle.clone();
                        move |event| on_toggle.call(event)
                    })
                    .on_revoke({
                        let on_revoke = on_revoke.clone();
                        move |event| on_revoke.call(event)
                    })
            }))
    }
}
