use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{CallStatus, format_cost};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::{ClockGate, use_live_now};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::{Wash, WashShape};

use super::parts::use_open_state::use_open_state;

#[derive(Clone, Copy, Debug, PartialEq)]
struct StepRate {
    since: f64,
    tokens_per_second: f64,
    usd_per_second: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CostStep {
    id: &'static str,
    title: &'static str,
    model: &'static str,
    brand: BrandSlug,
    status: CallStatus,
    input_tokens: f64,
    cached_tokens: f64,
    output_tokens: f64,
    cost_usd: f64,
    rate: Option<StepRate>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Totals {
    input_tokens: f64,
    cached_tokens: f64,
    output_tokens: f64,
    cost_usd: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Figure {
    Input,
    Output,
    Cost,
}

const TOKEN_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const PERCENT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const LIVE_TICK_MS: u64 = 125;

const MIN_BAR_SCALE_USD: f64 = 0.001;

const LOOP_AFTER_MS: f64 = 3000.0;

fn bar_fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .h_full()
        .w_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn figure_tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .min_w_0()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn format_count(count: f64) -> String {
    let rounded = count.round();
    let format = NumberFormat::new(NumberLocale::EnUs, &TOKEN_FORMAT);
    let Ok(format) = format else {
        return rounded.to_string();
    };
    format.format(rounded)
}

fn is_done(step: &CostStep) -> bool {
    step.status == CallStatus::Done
}

fn is_running(step: &CostStep) -> bool {
    step.status == CallStatus::Running
}

fn running_step_of(steps: &[CostStep]) -> Option<CostStep> {
    let running = steps.iter().find(|step| is_running(step));
    running.copied()
}

fn totals_of(steps: &[CostStep]) -> Totals {
    let mut totals = Totals::default();
    for step in steps.iter().filter(|step| is_done(step)) {
        totals.input_tokens += step.input_tokens;
        totals.cached_tokens += step.cached_tokens;
        totals.output_tokens += step.output_tokens;
        totals.cost_usd += step.cost_usd;
    }
    totals
}

fn cache_share_of(totals: Totals) -> f64 {
    if totals.input_tokens == 0.0 {
        return 0.0;
    }
    let share = totals.cached_tokens / totals.input_tokens;
    share * 100.0
}

fn seconds_since(now: f64, since: f64) -> f64 {
    let elapsed = (now - since).max(0.0);
    elapsed / 1000.0
}

fn live_output_of(step: &CostStep, now: f64) -> f64 {
    let Some(rate) = step.rate else {
        return step.output_tokens;
    };
    let seconds = seconds_since(now, rate.since);
    step.output_tokens + rate.tokens_per_second * seconds
}

fn live_cost_of(step: &CostStep, now: f64) -> f64 {
    let Some(rate) = step.rate else {
        return step.cost_usd;
    };
    let seconds = seconds_since(now, rate.since);
    step.cost_usd + rate.usd_per_second * seconds
}

fn live_text_of(step: &CostStep, figure: Figure, now: f64) -> String {
    match figure {
        Figure::Input => format_count(step.input_tokens),
        Figure::Output => format_count(live_output_of(step, now)),
        Figure::Cost => format_cost(live_cost_of(step, now)),
    }
}

fn bar_scale_of(steps: &[CostStep]) -> f64 {
    let mut largest = MIN_BAR_SCALE_USD;
    for step in steps {
        largest = largest.max(step.cost_usd);
    }
    largest
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn step_position_of(steps: &[CostStep], step: &CostStep) -> usize {
    let index = steps.iter().position(|candidate| candidate.id == step.id);
    let index = index.unwrap_or(0);
    index + 1
}

fn status_line_of(steps: &[CostStep]) -> String {
    if let Some(running) = running_step_of(steps) {
        let position = step_position_of(steps, &running);
        return format!("Step {position} of {}: {}", steps.len(), running.title);
    }
    let done_count = steps.iter().filter(|step| is_done(step)).count();
    if done_count == steps.len() {
        let count = count_of(steps.len(), "step", None);
        return format!("Done, {count}");
    }
    if done_count == 0 {
        return "Waiting for the first step".to_string();
    }
    format!("Step {done_count} of {} done", steps.len())
}

fn bar_style_of(share: f64) -> Look {
    let bounded = share.clamp(0.0, 1.0);
    Look::new().scale_x(bounded as f32)
}

struct LiveDelta {
    key: Key,
    step: CostStep,
    figure: Figure,
}

component!(LiveDelta);

impl LiveDelta {
    #[track_caller]
    pub fn new(step: CostStep, figure: Figure) -> Self {
        Self {
            key: Key::here(),
            step,
            figure,
        }
    }
}

impl RenderOnce for LiveDelta {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { step, figure, .. } = self;

        let now = use_live_now(window, cx, LIVE_TICK_MS, true);
        let text = live_text_of(&step, figure, now());
        div()
            .look(
                Look::new()
                    .text_color(theme().primary_ink)
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(format!("+{text}"))
    }
}

struct LiveAmount {
    key: Key,
    step: CostStep,
    figure: Figure,
}

component!(LiveAmount);

impl LiveAmount {
    #[track_caller]
    pub fn new(step: CostStep, figure: Figure) -> Self {
        Self {
            key: Key::here(),
            step,
            figure,
        }
    }
}

impl RenderOnce for LiveAmount {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { step, figure, .. } = self;

        let now = use_live_now(window, cx, LIVE_TICK_MS, true);
        let text = live_text_of(&step, figure, now());
        text
    }
}

struct LiveBar {
    key: Key,
    step: CostStep,
    scale_usd: f64,
}

component!(LiveBar);

impl LiveBar {
    #[track_caller]
    pub fn new(step: CostStep) -> Self {
        Self {
            key: Key::here(),
            step,
            scale_usd: 0.0,
        }
    }

    pub fn scale_usd(mut self, scale_usd: f64) -> Self {
        self.scale_usd = scale_usd;
        self
    }
}

impl RenderOnce for LiveBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step, scale_usd, ..
        } = self;

        let now = use_live_now(window, cx, LIVE_TICK_MS, true);
        let cost = live_cost_of(&step, now());
        let share = cost / scale_usd;
        let style = bar_style_of(share);
        div().look(cn([style, bar_fill_look()]))
    }
}

struct StepBar {
    key: Key,
    step: CostStep,
    scale_usd: f64,
}

component!(StepBar);

impl StepBar {
    #[track_caller]
    pub fn new(step: CostStep) -> Self {
        Self {
            key: Key::here(),
            step,
            scale_usd: 0.0,
        }
    }

    pub fn scale_usd(mut self, scale_usd: f64) -> Self {
        self.scale_usd = scale_usd;
        self
    }
}

impl RenderOnce for StepBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step, scale_usd, ..
        } = self;

        if is_running(&step) {
            return LiveBar::new(step).scale_usd(scale_usd).into_any_element();
        }
        let share = step.cost_usd / scale_usd;
        let style = bar_style_of(share);
        div().look(cn([style, bar_fill_look()])).into_any_element()
    }
}

struct StepOutput {
    key: Key,
    step: CostStep,
}

roots!(StepOutput);

impl StepOutput {
    #[track_caller]
    pub fn new(step: CostStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderRoots for StepOutput {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { step, .. } = self;

        if is_running(&step) {
            return Roots::new()
                .child(LiveAmount::new(step, Figure::Output))
                .child(" out");
        }
        if is_done(&step) {
            let output = format_count(step.output_tokens);
            return Roots::new().child(format!("{output} out"));
        }
        Roots::new().child("Waiting")
    }
}

struct StepCost {
    key: Key,
    step: CostStep,
}

component!(StepCost);

impl StepCost {
    #[track_caller]
    pub fn new(step: CostStep) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for StepCost {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        if is_running(&step) {
            return LiveAmount::new(step, Figure::Cost).into_any_element();
        }
        if is_done(&step) {
            let cost = format_cost(step.cost_usd);
            return cost.into_any_element();
        }
        div()
            .look(Look::new().text_color(theme().muted_foreground))
            .child("-")
            .into_any_element()
    }
}

struct StepRow {
    key: Key,
    step: CostStep,
    scale_usd: f64,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(step: CostStep) -> Self {
        Self {
            key: Key::here(),
            step,
            scale_usd: 0.0,
        }
    }

    pub fn scale_usd(mut self, scale_usd: f64) -> Self {
        self.scale_usd = scale_usd;
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step, scale_usd, ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Rem(1.0), Track::Fr(1.0), Track::Auto])
                    .items_center()
                    .gap_x_3()
                    .gap_y_1p5()
                    .px_1()
                    .py_2(),
            )
            .child(CallStatusMark::new().status(step.status))
            .child(
                div()
                    .look(Look::new().min_w_0().truncate().text_size(px(13.0)))
                    .child(step.title),
            )
            .child(
                div()
                    .look(Look::new().text_right().text_size(px(13.0)).tabular())
                    .child(StepCost::new(step)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .col_start(2)
                            .flex()
                            .min_w_0()
                            .items_center()
                            .gap_2(),
                    )
                    .child(BrandTile::new().brand(step.brand).size(BrandTileSize::Sm))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(step.model),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .children(StepOutput::new(step).roots(window, cx)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.1))
                            .col_start(3)
                            .h_1()
                            .w(rems(3.5))
                            .overflow_hidden()
                            .rounded_full()
                            .at_container(px(448.0), |look| look.w_24()),
                    )
                    .data("aria-hidden", true)
                    .child(StepBar::new(step).scale_usd(scale_usd)),
            )
    }
}

struct FigureTile {
    key: Key,
    label: &'static str,
    running: Option<CostStep>,
    live: Option<Figure>,
    children: Vec<AnyElement>,
}

component!(FigureTile);

impl FigureTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            running: None,
            live: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn running(mut self, running: CostStep) -> Self {
        self.running = Some(running);
        self
    }

    pub fn live(mut self, live: Figure) -> Self {
        self.live = Some(live);
        self
    }
}

impl ParentElement for FigureTile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FigureTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            running,
            live,
            children,
            ..
        } = self;

        let kept = use_hook(window, cx, || CopyValue::new(None::<CostStep>));
        if running.is_some() {
            kept.set(running);
        }
        let is_shown = live.is_some() && running.is_some();
        let delta = use_presence(window, cx, is_shown, fade_presence());
        let kept_step = kept.cloned();
        div()
            .look(figure_tile_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_baseline().gap_x_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .children(children),
                    )
                    .when(delta.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex(), delta.look()]))
                                .map(|parent| {
                                    if let (Some(step), Some(figure)) = (kept_step, live) {
                                        return parent.child(LiveDelta::new(step, figure));
                                    }
                                    parent
                                })
                                .carried(delta),
                        )
                    }),
            )
    }
}

fn rate_line_of(running: Option<CostStep>) -> Option<String> {
    let rate = running?.rate?;
    let count = format_count(rate.tokens_per_second);
    Some(count)
}

struct CostTracker {
    key: Key,
    steps: Vec<CostStep>,
    is_open: bool,
    on_open_change: EventHandler<bool>,
    is_toggle_pressed: bool,
}

component!(CostTracker);

impl CostTracker {
    #[track_caller]
    pub fn new(steps: Vec<CostStep>) -> Self {
        Self {
            key: Key::here(),
            steps,
            is_open: false,
            on_open_change: Callback::new(|_| {}),
            is_toggle_pressed: false,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn is_toggle_pressed(mut self, is_toggle_pressed: bool) -> Self {
        self.is_toggle_pressed = is_toggle_pressed;
        self
    }
}

impl RenderOnce for CostTracker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            steps,
            is_open,
            on_open_change,
            is_toggle_pressed,
            ..
        } = self;

        let table_id = use_id(window, cx);
        let open_state = use_open_state(window, cx, Some(is_open), false, Some(on_open_change));
        let shown_open = open_state.is_open;
        let totals = totals_of(&steps);
        let cache_share = cache_share_of(totals);
        let running = running_step_of(&steps);
        let is_streaming = running.is_some();
        let status_line = status_line_of(&steps);
        let scale_usd = bar_scale_of(&steps);
        let rate_line = rate_line_of(running);
        let toggle_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_toggle_pressed),
        ]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(shown_open)]);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Run cost")
            .child(
                Wash::new()
                    .shape(WashShape::Top)
                    .color(theme().info)
                    .is_shown(is_streaming),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_1())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Run cost"),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Outline)
                                            .child("Illustrative"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().truncate())
                                            .child(WordRoll::new().text(status_line)),
                                    )
                                    .when_some(rate_line, |parent, count| {
                                        parent.child(
                                            div()
                                                .look(Look::new().flex_shrink_0().tabular())
                                                .child(format!("{count} tokens/s")),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(toggle_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_expanded(shown_open)
                            .on_click(move |_: ClickEvent| open_state.toggle())
                            .child("Per step")
                            .child(ChevronDownIcon::new().look(own_chevron_look)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_2()
                            .at_container(px(576.0), |look| look.grid_cols(4)),
                    )
                    .child(
                        FigureTile::new()
                            .label("Tokens in")
                            .when_some(running, |parent, running| parent.running(running))
                            .live(Figure::Input)
                            .child(
                                MotionNumber::new()
                                    .value(totals.input_tokens)
                                    .format(TOKEN_FORMAT),
                            ),
                    )
                    .child(
                        FigureTile::new()
                            .label("Tokens out")
                            .when_some(running, |parent, running| parent.running(running))
                            .live(Figure::Output)
                            .child(
                                MotionNumber::new()
                                    .value(totals.output_tokens)
                                    .format(TOKEN_FORMAT),
                            ),
                    )
                    .child(
                        FigureTile::new()
                            .label("From cache")
                            .when_some(running, |parent, running| parent.running(running))
                            .child(
                                MotionNumber::new()
                                    .value(cache_share)
                                    .format(PERCENT_FORMAT)
                                    .suffix("%"),
                            ),
                    )
                    .child(
                        FigureTile::new()
                            .label("Cost")
                            .when_some(running, |parent, running| parent.running(running))
                            .live(Figure::Cost)
                            .child(
                                MotionNumber::new()
                                    .value(totals.cost_usd)
                                    .format(COST_FORMAT),
                            ),
                    ),
            )
            .child(
                Fold::new().open(shown_open).id(table_id).child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .aria_label("Cost per step")
                        .children(
                            steps
                                .into_iter()
                                .map(|step| StepRow::new(step).key(step.id).scale_usd(scale_usd)),
                        ),
                ),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StepSpec {
    id: &'static str,
    title: &'static str,
    model: &'static str,
    brand: BrandSlug,
    input_tokens: f64,
    cached_tokens: f64,
    output_tokens: f64,
    cost_usd: f64,
    tokens_per_second: f64,
    usd_per_second: f64,
}

const SPECS: [StepSpec; 5] = [
    StepSpec {
        id: "read",
        title: "Read the request",
        model: "Claude Haiku",
        brand: BrandSlug::Claude,
        input_tokens: 3180.0,
        cached_tokens: 2400.0,
        output_tokens: 224.0,
        cost_usd: 0.003,
        tokens_per_second: 145.0,
        usd_per_second: 0.00194,
    },
    StepSpec {
        id: "search",
        title: "Search the supplier sites",
        model: "Gemini Flash",
        brand: BrandSlug::Gemini,
        input_tokens: 5940.0,
        cached_tokens: 0.0,
        output_tokens: 330.0,
        cost_usd: 0.004,
        tokens_per_second: 145.0,
        usd_per_second: 0.00176,
    },
    StepSpec {
        id: "pages",
        title: "Read the pricing pages",
        model: "Claude Sonnet",
        brand: BrandSlug::Claude,
        input_tokens: 18420.0,
        cached_tokens: 12100.0,
        output_tokens: 212.0,
        cost_usd: 0.046,
        tokens_per_second: 79.0,
        usd_per_second: 0.01716,
    },
    StepSpec {
        id: "draft",
        title: "Draft the credit request",
        model: "Claude Opus",
        brand: BrandSlug::Claude,
        input_tokens: 9760.0,
        cached_tokens: 7300.0,
        output_tokens: 138.0,
        cost_usd: 0.171,
        tokens_per_second: 48.0,
        usd_per_second: 0.0592,
    },
    StepSpec {
        id: "review",
        title: "Review the draft",
        model: "Claude Sonnet",
        brand: BrandSlug::Claude,
        input_tokens: 11200.0,
        cached_tokens: 9950.0,
        output_tokens: 176.0,
        cost_usd: 0.031,
        tokens_per_second: 78.0,
        usd_per_second: 0.01367,
    },
];

fn queued_step(spec: StepSpec) -> CostStep {
    CostStep {
        id: spec.id,
        title: spec.title,
        model: spec.model,
        brand: spec.brand,
        status: CallStatus::Queued,
        input_tokens: 0.0,
        cached_tokens: 0.0,
        output_tokens: 0.0,
        cost_usd: 0.0,
        rate: None,
    }
}

fn running_step(spec: StepSpec, now: f64) -> CostStep {
    let rate = StepRate {
        since: now,
        tokens_per_second: spec.tokens_per_second,
        usd_per_second: spec.usd_per_second,
    };
    CostStep {
        status: CallStatus::Running,
        input_tokens: spec.input_tokens,
        cached_tokens: spec.cached_tokens,
        rate: Some(rate),
        ..queued_step(spec)
    }
}

fn done_step(spec: StepSpec) -> CostStep {
    CostStep {
        status: CallStatus::Done,
        input_tokens: spec.input_tokens,
        cached_tokens: spec.cached_tokens,
        output_tokens: spec.output_tokens,
        cost_usd: spec.cost_usd,
        ..queued_step(spec)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct TrackerState {
    steps: Vec<CostStep>,
    is_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum TrackerAction {
    Start(&'static str),
    Finish(&'static str),
    Open(bool),
    Hold,
}

type TrackerStep = SessionStep<TrackerState, TrackerAction>;

fn initial() -> TrackerState {
    let steps = SPECS.iter().map(|spec| queued_step(*spec)).collect();
    TrackerState {
        steps,
        is_open: false,
    }
}

fn spec_of(id: &str) -> Option<StepSpec> {
    let found = SPECS.iter().find(|spec| spec.id == id);
    found.copied()
}

fn status_in(state: &TrackerState, id: &str) -> Option<CallStatus> {
    let current = state.steps.iter().find(|step| step.id == id)?;
    Some(current.status)
}

fn replaced_of(step: CostStep, next: CostStep) -> CostStep {
    if step.id == next.id {
        return next;
    }
    step
}

fn with_step_replaced(state: &TrackerState, next: CostStep) -> TrackerState {
    let steps = state
        .steps
        .iter()
        .map(|step| replaced_of(*step, next))
        .collect();
    TrackerState {
        steps,
        is_open: state.is_open,
    }
}

fn started(state: &TrackerState, id: &str, now: f64) -> TrackerState {
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let is_queued = status_in(state, id) == Some(CallStatus::Queued);
    if !is_queued {
        return state.clone();
    }
    with_step_replaced(state, running_step(spec, now))
}

fn finished(state: &TrackerState, id: &str) -> TrackerState {
    let Some(spec) = spec_of(id) else {
        return state.clone();
    };
    let is_running = status_in(state, id) == Some(CallStatus::Running);
    if !is_running {
        return state.clone();
    }
    with_step_replaced(state, done_step(spec))
}

fn apply_at(state: &TrackerState, action: &TrackerAction, now: f64) -> TrackerState {
    match action {
        TrackerAction::Start(id) => started(state, id, now),
        TrackerAction::Finish(id) => finished(state, id),
        TrackerAction::Open(is_open) => TrackerState {
            is_open: *is_open,
            ..state.clone()
        },
        TrackerAction::Hold => state.clone(),
    }
}

fn reducer(state: &TrackerState, action: &TrackerAction) -> TrackerState {
    apply_at(state, action, now_ms())
}

fn start_step(after: f64, id: &'static str) -> TrackerStep {
    SessionStep::new(after, TrackerAction::Start(id))
}

fn finish_step(after: f64, id: &'static str) -> TrackerStep {
    SessionStep::new(after, TrackerAction::Finish(id))
}

fn script() -> Vec<TrackerStep> {
    let open_rows = SessionStep::new(400.0, TrackerAction::Open(true))
        .by(StepBy::Demo)
        .press("rows");
    vec![
        start_step(900.0, "read"),
        finish_step(1500.0, "read"),
        open_rows,
        start_step(600.0, "search"),
        finish_step(2200.0, "search"),
        start_step(500.0, "pages"),
        finish_step(2600.0, "pages"),
        start_step(500.0, "draft"),
        finish_step(2800.0, "draft"),
        start_step(500.0, "review"),
        finish_step(2200.0, "review"),
        SessionStep::new(4500.0, TrackerAction::Hold),
    ]
}

fn session_config() -> SessionConfig<TrackerState, TrackerAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(steps: &[CostStep]) -> String {
    if let Some(running) = running_step_of(steps) {
        let position = step_position_of(steps, &running);
        return format!(
            "Step {position} of {} started: {}",
            steps.len(),
            running.title
        );
    }
    let done_steps: Vec<&CostStep> = steps.iter().filter(|step| is_done(step)).collect();
    let Some(last) = done_steps.last() else {
        return String::new();
    };
    let totals = totals_of(steps);
    let total = format_cost(totals.cost_usd);
    if done_steps.len() == steps.len() {
        return format!("The run is done. Total cost {total}");
    }
    format!("{} is done. Total cost so far {total}", last.title)
}

pub struct Run12 {
    key: Key,
}

component!(Run12);
ndekoui_gpui::default_new!(Run12);

#[allow(dead_code)]
impl Run12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_over = state.steps.iter().all(is_done);
        let is_script_over = session.is_finished();
        let is_person_left = !is_autoplaying;
        let is_settled = is_script_over && is_person_left;
        let can_replay = is_over && is_settled;
        let announcement = announcement_of(&state.steps);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let pressed = session.pressed();
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(34.0))
                    .w_full()
                    .max_w(rems(40.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    CostTracker::new(state.steps)
                        .is_open(state.is_open)
                        .on_open_change({
                            let session = session.clone();
                            move |is_open: bool| session.act(TrackerAction::Open(is_open))
                        })
                        .is_toggle_pressed(pressed == Some("rows")),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |()| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
