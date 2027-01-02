use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{REGION_COUNT, REGIONS, Region, RegionId, RegionLoad, index_of, region_press_of};

const ROW_PITCH_PX: usize = 50;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.98))
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .pointer_events_none()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .h_12()
        .rounded(theme().radius_lg)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn figure_look() -> Look {
    Look::new()
        .flex_shrink_0()
        .justify_end()
        .text_size(px(13.0))
}

const SPEND: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const TOKENS_SUFFIX: &str = "k";

fn runs_word_of(count: i32) -> String {
    if count == 1 {
        return "1 run".to_string();
    }
    format!("{count} runs")
}

fn live_word_of(count: i32) -> &'static str {
    if count == 1 {
        return "run live";
    }
    "runs live"
}

fn regions_word_of(count: usize) -> String {
    if count == 1 {
        return "1 region".to_string();
    }
    format!("{count} regions")
}

fn total_line_of(total: i32) -> String {
    let live = live_word_of(total);
    let regions = regions_word_of(REGIONS.len());
    format!("{live} in {regions}")
}

fn dollars_of(cents: i32) -> f64 {
    let cents = f64::from(cents);
    cents / 100.0
}

fn spend_text_of(dollars: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &SPEND);
    let Ok(format) = format else {
        return dollars.to_string();
    };
    format.format(dollars)
}

fn spoken_of(region: &Region, load: RegionLoad) -> String {
    let runs = runs_word_of(load.runs);
    let dollars = dollars_of(load.cents);
    let spend = spend_text_of(dollars);
    let name = region.name;
    let place = region.place;
    let tokens = load.tokens;
    format!("{name}, {place}: {runs}, {tokens}k tokens a minute, {spend} an hour")
}

fn dot_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn highlight_style_of(selected_id: RegionId) -> Look {
    let row = index_of(selected_id);
    let offset = row * ROW_PITCH_PX;
    Look::new().translate_y(px(offset as f32))
}

fn load_in(loads: &[RegionLoad; REGION_COUNT], id: RegionId) -> RegionLoad {
    let index = index_of(id);
    loads[index]
}

fn is_region_pressed(pressed: Option<&'static str>, id: RegionId) -> bool {
    let press = region_press_of(id);
    pressed == Some(press)
}

struct RegionRow {
    key: Key,
    region: Region,
    load: RegionLoad,
    is_picked: bool,
    is_pressed: bool,
    on_select: EventHandler<RegionId>,
}

component!(RegionRow);

impl RegionRow {
    #[track_caller]
    pub fn new(region: Region, load: RegionLoad) -> Self {
        Self {
            key: Key::here(),
            region,
            load,
            is_picked: false,
            is_pressed: false,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(RegionId) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for RegionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            region,
            load,
            is_picked,
            is_pressed,
            on_select,
            ..
        } = self;

        let label = spoken_of(&region, load);
        let own_row_look = cn([row_look(), pressed_quiet_of(is_pressed)]);
        let dot = dot_of(is_picked);
        let dot_look = cn([
            Look::new()
                .size_2()
                .flex_shrink_0()
                .rounded_full()
                .transition(Moves::COLORS, 150, Curve::Default),
            dot,
        ]);
        let runs = f64::from(load.runs);
        let tokens = f64::from(load.tokens);
        let spend = dollars_of(load.cents);
        let runs_look = cn([figure_look(), Look::new().w_9()]);
        let tokens_look = cn([figure_look(), Look::new().w_12()]);
        let own_spend_look = cn([figure_look(), Look::new().w(rems(3.5))]);
        div().child(
            html::button()
                .look(own_row_look)
                .aria_pressed(is_picked)
                .aria_label(label)
                .on_click({
                    let region = region.clone();
                    move |_| on_select.call(region.id)
                })
                .child(div().look(dot_look))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(region.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(region.place),
                        ),
                )
                .child(MotionNumber::new().look(runs_look).value(runs))
                .child(
                    MotionNumber::new()
                        .look(tokens_look)
                        .value(tokens)
                        .suffix(TOKENS_SUFFIX),
                )
                .child(
                    MotionNumber::new()
                        .look(own_spend_look)
                        .value(spend)
                        .format(SPEND),
                ),
        )
    }
}

struct TotalLine {
    key: Key,
    total: i32,
}

component!(TotalLine);

impl TotalLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            total: 0,
        }
    }

    pub fn total(mut self, total: i32) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for TotalLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { total, .. } = self;

        let count = f64::from(total);
        let line = total_line_of(total);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .gap_x_2()
                    .px_2p5()
                    .pt_1p5()
                    .pb_3(),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .value(count),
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
    }
}

pub struct RegionList {
    key: Key,
    loads: [RegionLoad; REGION_COUNT],
    selected_id: RegionId,
    total: i32,
    pressed: Option<&'static str>,
    on_select: EventHandler<RegionId>,
}

component!(RegionList);

#[allow(dead_code)]
impl RegionList {
    #[track_caller]
    pub fn new(loads: [RegionLoad; REGION_COUNT], selected_id: RegionId) -> Self {
        Self {
            key: Key::here(),
            loads,
            selected_id,
            total: 0,
            pressed: None,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn total(mut self, total: i32) -> Self {
        self.total = total;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(RegionId) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for RegionList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            loads,
            selected_id,
            total,
            pressed,
            on_select,
            ..
        } = self;

        let highlight_style = highlight_style_of(selected_id);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .rounded(theme().radius_xl)
                    .p_2()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .role(Role::Region)
            .aria_label("Regions")
            .child(TotalLine::new().total(total))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .px_2p5()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().look(Look::new().size_2().flex_shrink_0()))
                    .child(div().look(Look::new().min_w_0().flex_1()).child("Region"))
                    .child(
                        div()
                            .look(Look::new().w_9().flex_shrink_0().text_right())
                            .child("Runs"),
                    )
                    .child(
                        div()
                            .look(Look::new().w_12().flex_shrink_0().text_right())
                            .child("Tokens"),
                    )
                    .child(
                        div()
                            .look(Look::new().w(rems(3.5)).flex_shrink_0().text_right())
                            .child("Spend"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(div().look(cn([highlight_style, highlight_look()])))
                    .child(
                        div()
                            .look(Look::new().relative().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .children(REGIONS.into_iter().map(|region| {
                                RegionRow::new(region, load_in(&loads, region.id))
                                    .key(region.slug)
                                    .is_picked(region.id == selected_id)
                                    .is_pressed(is_region_pressed(pressed, region.id))
                                    .on_select({
                                        let on_select = on_select.clone();
                                        move |event| on_select.call(event)
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_2p5()
                            .pt_2()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Tokens a minute and spend an hour, as they stand now"),
            )
    }
}
