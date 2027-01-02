use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::words::count_of;

use super::data::{NEW_LEADS, TREND_WEEKS};
use super::roving::roving_target_of;

const VIEW_WIDTH: f64 = 1000.0;

const PLOT_HEIGHT: f64 = 144.0;

const TOP_VALUE: f64 = 80.0;

const TICKS: [u32; 3] = [0, 40, 80];

const LAST_INDEX: usize = NEW_LEADS.len() - 1;

const LABEL_EVERY: usize = 3;

fn plot_style_look() -> Look {
    Look::new().h(px(144.0))
}

fn line_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .fill_none()
        .stroke_width(px(2.0))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring(px(2.0), theme().card)
        .absolute()
        .size_2p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .transition(Moves::SIZE, 150, Curve::OutStrong)
}

fn y_of(value: u32) -> f64 {
    let share = f64::from(value) / TOP_VALUE;
    let height = share * PLOT_HEIGHT;
    PLOT_HEIGHT - height
}

fn x_share_of(index: usize) -> f64 {
    let position = index as f64;
    let last = LAST_INDEX as f64;
    position / last
}

fn top_style_of(value: u32) -> Look {
    Look::new().top(px(y_of(value) as f32))
}

fn command_letter_of(index: usize) -> char {
    if index == 0 {
        return 'M';
    }
    'L'
}

fn command_of(index: usize, value: u32) -> String {
    let x = x_share_of(index) * VIEW_WIDTH;
    let y = y_of(value);
    let letter = command_letter_of(index);
    format!("{letter}{x:.1} {y:.1}")
}

fn line_path_of() -> String {
    let mut commands = Vec::new();
    for (index, value) in NEW_LEADS.iter().enumerate() {
        commands.push(command_of(index, *value));
    }
    commands.join(" ")
}

fn area_path_of(line_path: &str) -> String {
    format!("{line_path} L{VIEW_WIDTH} {PLOT_HEIGHT} L0 {PLOT_HEIGHT} Z")
}

fn is_labeled(index: usize) -> bool {
    let from_last = LAST_INDEX - index;
    from_last.is_multiple_of(LABEL_EVERY)
}

fn labeled_weeks() -> Vec<(usize, &'static str)> {
    let weeks = TREND_WEEKS.iter().copied().enumerate();
    let labeled = weeks.filter(|(index, _)| is_labeled(*index));
    labeled.collect()
}

fn label_style_of(index: usize) -> Look {
    let percent = x_share_of(index) * 100.0;
    Look::new()
        .left(relative(percent as f32 / 100.0))
        .translate_x(relative(-(percent as f32 / 100.0)))
}

fn guide_style_of(index: usize) -> Look {
    let percent = x_share_of(index) * 100.0;
    Look::new().using(move |look, vars| look.translate_x(vars.cqw(percent as f32)))
}

fn clamp_index(index: f64) -> usize {
    let last = LAST_INDEX as f64;
    let bounded = index.clamp(0.0, last);
    bounded as usize
}

fn week_label_of(index: usize) -> String {
    if index == LAST_INDEX {
        return String::from("This week");
    }
    let week = TREND_WEEKS[index];
    format!("Week of {week}")
}

fn change_of(index: usize) -> String {
    let Some(previous) = index.checked_sub(1) else {
        return String::from("the first week shown");
    };
    let before = f64::from(NEW_LEADS[previous]);
    let now = f64::from(NEW_LEADS[index]);
    let difference = now - before;
    let ratio = difference / before;
    let scaled = ratio * 100.0;
    let percent = scaled.round();
    if percent == 0.0 {
        return String::from("level with the week before");
    }
    if percent > 0.0 {
        return format!("up {percent}% on the week before");
    }
    let size = percent.abs();
    format!("down {size}% on the week before")
}

async fn index_from(plot: Option<FocusHandle>, client_x: f64) -> Option<usize> {
    let plot = plot?;
    let rect = page::rect_of(&plot).ok()?;
    let offset = client_x - rect.origin.x;
    let ratio = offset / rect.size.width;
    let last = LAST_INDEX as f64;
    let scaled = ratio * last;
    let index = scaled.round();
    Some(clamp_index(index))
}

pub struct LeadTrend {
    key: Key,
}

component!(LeadTrend);
ndekoui_gpui::default_new!(LeadTrend);

#[allow(dead_code)]
impl LeadTrend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LeadTrend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reading = use_signal(window, cx, || None::<usize>);
        let plot = use_signal(window, cx, || None::<FocusHandle>);
        let shown_index = reading().unwrap_or(LAST_INDEX);
        let value = NEW_LEADS[shown_index];
        let label = week_label_of(shown_index);
        let change = change_of(shown_index);
        let caption = format!("{label}, {change}");
        let new_leads = count_of(value as usize, "new lead", None);
        let week = TREND_WEEKS[shown_index];
        let spoken = format!("{week}, {new_leads}");
        let line_path = line_path_of();
        let area_path = area_path_of(&line_path);
        let view_box = format!("0 0 {VIEW_WIDTH} {PLOT_HEIGHT}");
        let guide_style = guide_style_of(shown_index);
        let dot_style = top_style_of(value);
        let mount = move |event: FocusHandle| {
            let plot = plot;
            plot.set(Some(event));
        };
        let read_from_pointer = move |event: PointerEvent| {
            let client_x = event.client_coordinates().x;
            let mounted = plot.peek().clone();
            let reading = reading;
            spawn(async move {
                let index = index_from(mounted, client_x).await;
                let Some(index) = index else {
                    return;
                };
                reading.set(Some(index));
            });
        };
        let read_from_keys = {
            let shown_index = shown_index.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key == "Escape" {
                    reading.set(None);
                    return;
                }
                let next = roving_target_of(&key, shown_index, NEW_LEADS.len());
                let Some(next) = next else {
                    return;
                };
                prevent_default();
                reading.set(Some(next));
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("New leads"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1p5())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(f64::from(value)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("new leads"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(caption),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                            .gap_x_2(),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().relative().w_6().flex_shrink_0(),
                                plot_style_look(),
                            ]))
                            .data("aria-hidden", true)
                            .children(TICKS.into_iter().map(|tick| {
                                div()
                                    .id(tick.to_string())
                                    .look(cn([
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .absolute()
                                            .right_0()
                                            .translate_y(relative(-0.5))
                                            .text_size(px(11.0))
                                            .tabular(),
                                        top_style_of(tick),
                                    ]))
                                    .child(tick.to_string())
                            })),
                    )
                    .child(
                        html::tag()
                            .look(cn([
                                Look::new()
                                    .container()
                                    .relative()
                                    .rounded(theme().radius_md)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                                plot_style_look(),
                            ]))
                            .role(Role::Slider)
                            .tabindex(0)
                            .aria_label("New leads by week. The arrow keys read each week")
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((LAST_INDEX) as f64)
                            .aria_numeric_value((shown_index) as f64)
                            .aria_value(spoken)
                            .on_mounted(mount)
                            .on_pointer_move(read_from_pointer)
                            .on_pointer_leave(move |_| reading.set(None))
                            .on_key_down(read_from_keys)
                            .on_blur(move |_| reading.set(None))
                            .children(TICKS.into_iter().map(|tick| {
                                div()
                                    .id(tick.to_string())
                                    .look(cn([
                                        Look::new()
                                            .hairline_t()
                                            .border_color(theme().border)
                                            .pointer_events_none()
                                            .absolute()
                                            .left_0()
                                            .right_0(),
                                        top_style_of(tick),
                                    ]))
                                    .data("aria-hidden", true)
                            }))
                            .child(
                                paint::vector_in(&view_box)
                                    .look(
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .inset_0()
                                            .size_full()
                                            .overflow_visible(),
                                    )
                                    .data("aria-hidden", true)
                                    .stretched()
                                    .shape(
                                        paint::path(&area_path)
                                            .look(Look::new().fill(theme().primary.opacity(0.1))),
                                    )
                                    .shape(
                                        paint::path(&line_path)
                                            .look(line_look())
                                            .attribute("vector-effect", "non-scaling-stroke"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .top_0()
                                            .bottom_0()
                                            .left_0()
                                            .w_0()
                                            .transition(Moves::MOVE, 150, Curve::OutStrong),
                                        guide_style,
                                    ]))
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.15))
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .w_px()
                                                .translate_x(relative(-0.5)),
                                        ),
                                    )
                                    .child(div().look(cn([dot_look(), dot_style]))),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().col_start(2).row_start(2).mt_2().h_4())
                            .child(
                                div()
                                    .look(Look::new().relative())
                                    .data("aria-hidden", true)
                                    .children(labeled_weeks().into_iter().map(|(index, week)| {
                                        div()
                                            .id(week)
                                            .look(cn([
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .absolute()
                                                    .top_0()
                                                    .text_size(px(11.0))
                                                    .whitespace_nowrap()
                                                    .tabular(),
                                                label_style_of(index),
                                            ]))
                                            .child(week)
                                    })),
                            ),
                    ),
            )
    }
}
