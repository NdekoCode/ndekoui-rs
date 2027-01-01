use gpui::ClickEvent;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::calendar_time::Moment;
use super::navigation::{period_caption_of, period_key_of, period_title_of, period_unit_of};
use super::types::CalendarView;

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const TITLE_SHIFT_PX: f64 = 6.0;

const TITLE_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT);

const TITLE_EXIT: Transition = Transition::tween(0.1, EASE_OUT);

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: TITLE_TRANSITION,
    delay: 0.0,
    exit_transition: TITLE_EXIT,
    exit_delay: 0.0,
};

fn title_variants_of(direction: i64, should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    let offset = direction as f64 * TITLE_SHIFT_PX;
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            x: Some(offset),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            x: Some(0.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            x: Some(-offset),
            ..Target::NONE
        },
        ..FADE_VARIANTS
    }
}

#[derive(Clone, PartialEq)]
struct PeriodTitle {
    key: String,
    full: String,
    short: String,
}

fn period_title_for(date: Moment, view: CalendarView) -> PeriodTitle {
    let (full, short) = period_title_of(date, view);
    let period_key = period_key_of(date, view);
    let key = format!("{}-{period_key}", view.name());
    PeriodTitle { key, full, short }
}

struct TitleRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    title: PeriodTitle,
}

component!(TitleRow);

impl TitleRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, title: PeriodTitle) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            title,
        }
    }
}

impl RenderOnce for TitleRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            title,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().min_w_0().truncate(), presence.look()]))
            .data("aria-hidden", true)
            .child(
                div()
                    .look(Look::new().at_container(px(576.0), |look| look.hidden()))
                    .child(title.short.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(576.0), |look| look.block()),
                    )
                    .child(title.full.clone()),
            )
            .carried(presence)
    }
}

struct PeriodHeading {
    key: Key,
    view: CalendarView,
    date: Moment,
    direction: i64,
}

component!(PeriodHeading);

impl PeriodHeading {
    #[track_caller]
    pub fn new(view: CalendarView) -> Self {
        Self {
            key: Key::here(),
            view,
            date: 0,
            direction: 0,
        }
    }

    pub fn date(mut self, date: Moment) -> Self {
        self.date = date;
        self
    }

    pub fn direction(mut self, direction: i64) -> Self {
        self.direction = direction;
        self
    }
}

impl RenderOnce for PeriodHeading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            view,
            date,
            direction,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let title = period_title_for(date, view);
        let caption = period_caption_of(date, view);
        let motion = title_variants_of(direction, should_reduce_motion());
        let swap = use_swap(window, cx, &title, |title: &PeriodTitle| title.key.clone());
        let rows = swap.rows();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .items_baseline()
                    .gap_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .min_w_0()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD)
                            .at_container(px(672.0), |look| {
                                look.text_base().line_height(rems(1.5))
                            }),
                    )
                    .child(div().look(Look::new().sr_only()).child(title.full.clone()))
                    .children(rows.into_iter().map(|row| {
                        TitleRow::new(row.presence, motion, row.item.clone()).key(row.key.clone())
                    })),
            )
            .when_some(caption, |parent, caption| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .hidden()
                                .flex_shrink_0()
                                .text_xs()
                                .line_height(rems(1.0))
                                .at_container(px(768.0), |look| look.block()),
                        )
                        .child(caption),
                )
            })
    }
}

pub struct CalendarHeader {
    key: Key,
    view: CalendarView,
    date: Moment,
    direction: i64,
    on_previous: EventHandler<ClickEvent>,
    on_next: EventHandler<ClickEvent>,
    on_today: EventHandler<ClickEvent>,
    start: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(CalendarHeader);

#[allow(dead_code)]
impl CalendarHeader {
    #[track_caller]
    pub fn new(view: CalendarView) -> Self {
        Self {
            key: Key::here(),
            view,
            date: 0,
            direction: 0,
            on_previous: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
            on_today: Callback::new(|_| {}),
            start: None,
            children: Vec::new(),
        }
    }

    pub fn date(mut self, date: Moment) -> Self {
        self.date = date;
        self
    }

    pub fn direction(mut self, direction: i64) -> Self {
        self.direction = direction;
        self
    }

    pub fn on_previous(mut self, on_previous: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_previous = Callback::new(on_previous);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }

    pub fn on_today(mut self, on_today: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_today = Callback::new(on_today);
        self
    }

    pub fn start(mut self, start: impl IntoElement) -> Self {
        self.start = Some(start.into_any_element());
        self
    }
}

impl ParentElement for CalendarHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CalendarHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            view,
            date,
            direction,
            on_previous,
            on_next,
            on_today,
            start,
            children,
            ..
        } = self;

        let unit = period_unit_of(view);
        let previous_label = format!("Previous {unit}");
        let next_label = format!("Next {unit}");
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .p_3()
                    .at_container(px(672.0), |look| look.flex_nowrap().gap_3().px_4()),
            )
            .children(start)
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |event| on_today.call(event))
                    .child("Today"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label(previous_label)
                            .on_click(move |event| on_previous.call(event))
                            .child(ChevronLeftIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label(next_label)
                            .on_click(move |event| on_next.call(event))
                            .child(ChevronRightIcon::new()),
                    ),
            )
            .child(PeriodHeading::new(view).date(date).direction(direction))
            .children(children)
    }
}
