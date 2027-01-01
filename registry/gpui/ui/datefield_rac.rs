use ndekoui_gpui::aria_date_field::{
    CalendarDate, DateField as DateFieldRac, DateInput as DateInputRac, Granularity, HourCycle,
    TimeField as TimeFieldRac, TimeValue,
};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::prelude::*;

const TEXT: f32 = 13.0;

pub struct DateField {
    key: Key,
    granularity: Granularity,
    hour_cycle: HourCycle,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<Option<CalendarDate>>>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DateField);
ndekoui_gpui::default_new!(DateField);

impl DateField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            granularity: Granularity::default(),
            hour_cycle: HourCycle::default(),
            value: None,
            default_value: None,
            on_change: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn granularity(mut self, granularity: Granularity) -> Self {
        self.granularity = granularity;
        self
    }

    pub fn hour_cycle(mut self, hour_cycle: HourCycle) -> Self {
        self.hour_cycle = hour_cycle;
        self
    }

    pub fn value(mut self, value: ReadSignal<Option<CalendarDate>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: CalendarDate) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Option<CalendarDate>) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DateField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DateField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DateFieldRac::new()
            .granularity(self.granularity)
            .hour_cycle(self.hour_cycle)
            .look(self.look)
            .when_some(self.value, DateFieldRac::value)
            .when_some(self.default_value, DateFieldRac::default_value)
            .when_some(self.on_change, |field, on_change| {
                field.on_change(move |day| on_change.call(day))
            })
            .children(self.children)
    }
}

pub struct TimeField {
    key: Key,
    value: Option<ReadSignal<Option<TimeValue>>>,
    default_value: Option<TimeValue>,
    on_change: Option<EventHandler<Option<TimeValue>>>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(TimeField);
ndekoui_gpui::default_new!(TimeField);

impl TimeField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: None,
            default_value: None,
            on_change: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn value(mut self, value: ReadSignal<Option<TimeValue>>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, default_value: TimeValue) -> Self {
        self.default_value = Some(default_value);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Option<TimeValue>) + 'static) -> Self {
        self.on_change = Some(EventHandler::new(on_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TimeField {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TimeField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TimeFieldRac::new()
            .look(self.look)
            .when_some(self.value, TimeFieldRac::value)
            .when_some(self.default_value, TimeFieldRac::default_value)
            .when_some(self.on_change, |field, on_change| {
                field.on_change(move |time| on_change.call(time))
            })
            .children(self.children)
    }
}

#[allow(non_snake_case)]
pub fn SEGMENT() -> Look {
    let theme = theme();
    let muted = theme.muted_foreground.opacity(0.75);
    Look::new()
        .rounded(px(4.0))
        .p(px(2.0))
        .tabular()
        .text_color(theme.foreground)
        .when_data("placeholder", |look| look.text_color(muted))
        .when_data("type=literal", |look| look.px_0().text_color(muted))
        .when_data("focused", |look| {
            look.bg(theme.primary.opacity(0.1))
                .text_color(theme.foreground)
        })
        .when_data("invalid", |look| {
            look.text_color(theme.destructive_ink)
                .when_data("focused", |look| {
                    look.bg(theme.destructive).text_color(white())
                })
        })
        .when_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
}

fn focus_line(look: Look) -> Look {
    let theme = theme();
    look.border_color(theme.foreground.opacity(0.3))
        .ring(px(3.0), theme.ring.opacity(0.25))
}

fn invalid_line(look: Look) -> Look {
    let destructive = theme().destructive;
    look.border_color(destructive.opacity(0.6))
        .ring_color(destructive.opacity(0.2))
        .dark(|look| look.ring_color(destructive.opacity(0.4)))
}

#[allow(non_snake_case)]
pub fn DATE_INPUT_STYLE() -> Look {
    let theme = theme();
    let foreground = theme.foreground;
    let shadow = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05));
    Look::new()
        .relative()
        .flex()
        .h(px(32.0))
        .w_full()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .rounded(theme.radius_md)
        .border_1()
        .border_color(transparent_black())
        .bg(theme.card)
        .px(px(10.0))
        .text_size(px(TEXT))
        .shadow_css(&[shadow.blur_radius(px(2.0))])
        .ring(theme.hairline, foreground.opacity(0.12))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .dark(|look| {
            look.bg(foreground.opacity(0.04))
                .ring_color(foreground.opacity(0.15))
        })
        .when_data("focus-within", |look| {
            focus_line(look).has_data("aria-invalid", invalid_line)
        })
}

pub struct DateInput {
    key: Key,
    unstyled: bool,
    field_slot: Option<&'static str>,
    look: Look,
}

component!(DateInput);
ndekoui_gpui::default_new!(DateInput);

impl DateInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            unstyled: false,
            field_slot: None,
            look: Look::new(),
        }
    }

    pub fn unstyled(mut self, unstyled: bool) -> Self {
        self.unstyled = unstyled;
        self
    }

    pub fn field_slot(mut self, field_slot: &'static str) -> Self {
        self.field_slot = Some(field_slot);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for DateInput {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut style = Look::new();
        if !self.unstyled {
            style = DATE_INPUT_STYLE();
        }
        DateInputRac::new()
            .segment_look(SEGMENT())
            .look(cn([style, self.look]))
            .when_some(self.field_slot, DateInputRac::field_slot)
    }
}
