use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BellIcon, BellOffIcon, CalendarIcon, ChevronDownIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{ILLUSTRATIVE, Panel};

fn row_button_look() -> Look {
    Look::new()
        .flex()
        .min_h_12()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn figures_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(3)
        .gap_2()
        .px_2()
        .pt_1()
        .pb_3()
        .sm(|look| look.pl_16())
}

const NOT_OUT: &str = "Not out yet";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Impact {
    Low,
    Medium,
    High,
}

impl Impact {
    fn level(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Low => "Low impact",
            Self::Medium => "Medium impact",
            Self::High => "High impact",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Release {
    id: u32,
    day: &'static str,
    time: &'static str,
    title: &'static str,
    region: &'static str,
    impact: Impact,
    previous: &'static str,
    expected: &'static str,
    actual: Option<&'static str>,
}

const DAYS: [&str; 3] = ["Today", "Tomorrow", "Friday"];

const RELEASES: [Release; 7] = [
    Release {
        id: 1,
        day: "Today",
        time: "08:30",
        title: "Consumer prices",
        region: "Northern Union",
        impact: Impact::High,
        previous: "2.6%",
        expected: "2.5%",
        actual: Some("2.4%"),
    },
    Release {
        id: 2,
        day: "Today",
        time: "10:00",
        title: "Factory orders",
        region: "Westmark",
        impact: Impact::Medium,
        previous: "0.3%",
        expected: "0.5%",
        actual: None,
    },
    Release {
        id: 3,
        day: "Today",
        time: "14:00",
        title: "Crude stockpiles",
        region: "Westmark",
        impact: Impact::Low,
        previous: "1.9M",
        expected: "1.2M",
        actual: None,
    },
    Release {
        id: 4,
        day: "Tomorrow",
        time: "09:00",
        title: "Central bank rate decision",
        region: "Northern Union",
        impact: Impact::High,
        previous: "3.25%",
        expected: "3.00%",
        actual: None,
    },
    Release {
        id: 5,
        day: "Tomorrow",
        time: "11:30",
        title: "Retail sales",
        region: "Southport",
        impact: Impact::Medium,
        previous: "0.8%",
        expected: "0.4%",
        actual: None,
    },
    Release {
        id: 6,
        day: "Friday",
        time: "08:30",
        title: "New jobs",
        region: "Westmark",
        impact: Impact::High,
        previous: "142K",
        expected: "155K",
        actual: None,
    },
    Release {
        id: 7,
        day: "Friday",
        time: "10:00",
        title: "Consumer mood survey",
        region: "Southport",
        impact: Impact::Low,
        previous: "71.8",
        expected: "72.5",
        actual: None,
    },
];

fn impact_segments() -> Vec<Segment> {
    vec![
        Segment::new("1", "All"),
        Segment::new("2", "Medium up"),
        Segment::new("3", "High only"),
    ]
}

fn releases_on(day: &str, least: &str) -> Vec<Release> {
    let least = least.parse::<usize>().unwrap_or(1);
    RELEASES
        .into_iter()
        .filter(|release| {
            let is_same_day = release.day == day;
            let is_heavy_enough = release.impact.level() >= least;
            is_same_day && is_heavy_enough
        })
        .collect()
}

fn toggled(known: &[u32], id: u32) -> Vec<u32> {
    let mut next = known.to_vec();
    if next.contains(&id) {
        next.retain(|other| *other != id);
    } else {
        next.push(id);
    }
    next
}

fn bar_look_of(place: usize, level: usize) -> Look {
    if place > level {
        return Look::new()
            .bg(theme().foreground.opacity(0.15))
            .w_1()
            .rounded_full();
    }
    if level == 3 {
        return Look::new().bg(theme().destructive).w_1().rounded_full();
    }
    if level == 2 {
        return Look::new().bg(theme().warning).w_1().rounded_full();
    }
    Look::new()
        .bg(theme().foreground.opacity(0.5))
        .w_1()
        .rounded_full()
}

fn bar_style_of(place: usize) -> Look {
    let height = 4 + place * 3;
    Look::new().h(px(height as f32))
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([chevron_look(), Look::new().rotate(180.0)]);
    }
    chevron_look()
}

fn reminder_label_of(is_on: bool, release: &Release) -> String {
    let title = release.title;
    if is_on {
        return format!("Stop the reminder for {title}");
    }
    format!("Remind me before {title}")
}

fn reminder_spoken_of(is_on: bool, release: &Release) -> String {
    let title = release.title;
    if is_on {
        return format!("Reminder set 10 minutes before {title}");
    }
    format!("Reminder removed for {title}")
}

fn count_words_of(count: usize) -> String {
    if count == 0 {
        return "No reminders set".to_string();
    }
    if count == 1 {
        return "1 reminder, 10 minutes before".to_string();
    }
    format!("{count} reminders, 10 minutes before each")
}

struct ImpactMark {
    key: Key,
    impact: Impact,
}

component!(ImpactMark);

impl ImpactMark {
    #[track_caller]
    pub fn new(impact: Impact) -> Self {
        Self {
            key: Key::here(),
            impact,
        }
    }
}

impl RenderOnce for ImpactMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { impact, .. } = self;

        html::tag()
            .look(
                Look::new()
                    .flex()
                    .h_3p5()
                    .flex_shrink_0()
                    .items_end()
                    .gap_0p5(),
            )
            .role(Role::Image)
            .aria_label(impact.words())
            .title(impact.words())
            .children((1..=3_usize).map(|place| {
                div().id(place).look(cn([
                    bar_look_of(place, impact.level()),
                    bar_style_of(place),
                ]))
            }))
    }
}

struct ReleaseFigure {
    key: Key,
    label: &'static str,
    value: &'static str,
}

component!(ReleaseFigure);

impl ReleaseFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for ReleaseFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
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
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
    }
}

struct ReleaseRow {
    key: Key,
    release: Release,
    is_open: bool,
    is_reminded: bool,
    on_toggle: EventHandler<u32>,
    on_remind: EventHandler<u32>,
}

component!(ReleaseRow);

impl ReleaseRow {
    #[track_caller]
    pub fn new(release: Release) -> Self {
        Self {
            key: Key::here(),
            release,
            is_open: false,
            is_reminded: false,
            on_toggle: Callback::new(|_| {}),
            on_remind: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_reminded(mut self, is_reminded: bool) -> Self {
        self.is_reminded = is_reminded;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_remind(mut self, on_remind: impl Fn(u32) + 'static) -> Self {
        self.on_remind = Callback::new(on_remind);
        self
    }
}

impl RenderOnce for ReleaseRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            release,
            is_open,
            is_reminded,
            on_toggle,
            on_remind,
            ..
        } = self;

        let is_out = release.actual.is_some();
        div()
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        html::button()
                            .look(row_button_look())
                            .aria_expanded(is_open)
                            .on_click({
                                let release = release.clone();
                                move |_| on_toggle.call(release.id)
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_10()
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(release.time),
                            )
                            .child(ImpactMark::new(release.impact))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(release.title),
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
                                            .child(release.region),
                                    ),
                            )
                            .when_some(release.actual, |parent, actual| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .child(actual),
                                )
                            })
                            .child(ChevronDownIcon::new().look(chevron_look_of(is_open))),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .disabled(is_out)
                            .aria_pressed(is_reminded)
                            .aria_label(reminder_label_of(is_reminded, &release))
                            .on_click({
                                let release = release.clone();
                                move |_| on_remind.call(release.id)
                            })
                            .map(|parent| {
                                if is_reminded {
                                    return parent.child(
                                        BellIcon::new().look(
                                            Look::new().text_color(theme().primary).size_3p5(),
                                        ),
                                    );
                                }
                                parent.child(BellOffIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_3p5(),
                                ))
                            }),
                    ),
            )
            .child(AnimatedSize::new().when(is_open, |parent| {
                parent.child(
                    div()
                        .look(figures_look())
                        .child(
                            ReleaseFigure::new()
                                .label("Previous")
                                .value(release.previous),
                        )
                        .child(
                            ReleaseFigure::new()
                                .label("Expected")
                                .value(release.expected),
                        )
                        .child(
                            ReleaseFigure::new()
                                .label("Actual")
                                .value(release.actual.unwrap_or(NOT_OUT)),
                        ),
                )
            }))
    }
}

pub struct Trading17 {
    key: Key,
}

component!(Trading17);
ndekoui_gpui::default_new!(Trading17);

#[allow(dead_code)]
impl Trading17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let least = use_signal(window, cx, || "1".to_string());
        let open = use_signal(window, cx, || vec![1_u32]);
        let reminders = use_signal(window, cx, || vec![4_u32]);
        let spoken = use_signal(window, cx, String::new);
        let remind = {
            let reminders = reminders.clone();
            let spoken = spoken.clone();
            move |id: u32| {
                let next = toggled(&reminders.peek(), id);
                let is_on = next.contains(&id);
                reminders.set(next);
                let release = RELEASES.into_iter().find(|release| release.id == id);
                if let Some(release) = release {
                    spoken.set(reminder_spoken_of(is_on, &release));
                }
            }
        };
        let toggle = {
            let open = open.clone();
            move |id: u32| {
                let next = toggled(&open.peek(), id);
                open.set(next);
            }
        };
        Panel::new()
            .look(Look::new().max_w(rems(32.0)))
            .title("Economic calendar")
            .note(ILLUSTRATIVE)
            .child(
                div().look(Look::new().px_4().pb_2()).child(
                    Segments::new()
                        .look(Look::new().w_full())
                        .value(least())
                        .segments(impact_segments())
                        .label("Smallest impact shown")
                        .on_value_change({
                            let least = least.clone();
                            move |id: String| least.set(id)
                        }),
                ),
            )
            .children(DAYS.into_iter().map(|day| {
                div()
                    .id(day)
                    .look(Look::new().px_2().pt_2())
                    .role(Role::Region)
                    .aria_label(day)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_2()
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(day),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(releases_on(day, &least.read()).into_iter().map(|release| {
                                ReleaseRow::new(release)
                                    .key(release.id.to_string())
                                    .is_open(open.read().contains(&release.id))
                                    .is_reminded(reminders.read().contains(&release.id))
                                    .on_toggle(toggle)
                                    .on_remind(remind)
                            }))
                            .when(releases_on(day, &least.read()).is_empty(), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_2()
                                                .py_3()
                                                .text_size(px(13.0)),
                                        )
                                        .child("Nothing this heavy planned"),
                                )
                            }),
                    )
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(CalendarIcon::new().look(Look::new().size_3p5()))
                    .child(count_words_of(reminders.read().len())),
            )
            .child(LiveRegion::new().message(spoken()))
    }
}
