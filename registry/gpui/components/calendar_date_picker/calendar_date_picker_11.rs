use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{
    CaptionDropdowns, DayPickerMode, DayPickerPart, DaySelection, Dropdown, DropdownNav,
    DropdownNavProps, DropdownOption, DropdownProps,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const FIRST_MONTH_DAYS: i64 = 3834;

fn trigger_look() -> Look {
    Look::new().w_fit().font_weight(FontWeight::MEDIUM)
}

fn growing_trigger_look() -> Look {
    Look::new().flex_grow_1()
}

fn select_content_look() -> Look {
    Look::new().using(|look, vars| look.max_h(px(416.0).min(vars.px("available-height"))))
}

fn selects_nav_look() -> Look {
    Look::new().flex().w_full().items_center().gap_2()
}

fn first_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(FIRST_MONTH_DAYS)
}

fn caption_edge_to_edge() -> Vec<(DayPickerPart, Look)> {
    vec![(DayPickerPart::MonthCaption, Look::new().mx_0())]
}

fn emit_change(on_change: EventHandler<i32>, value: Option<String>) {
    let Some(text) = value else {
        return;
    };
    let Ok(number) = text.parse::<i32>() else {
        return;
    };
    on_change.call(number);
}

fn item_label_of(option: &DropdownOption) -> ItemLabel {
    let value = option.value.to_string();
    let label = option.label.clone();
    ItemLabel::new(value, label)
}

fn item_labels_of(options: &[DropdownOption]) -> Vec<ItemLabel> {
    options.iter().map(item_label_of).collect()
}

fn growing_of(grow: bool) -> Look {
    if grow {
        return growing_trigger_look();
    }
    Look::new()
}

fn calendar_select(props: DropdownProps, grow: bool) -> AnyElement {
    let DropdownProps {
        value,
        options,
        aria_label,
        on_change,
    } = props;
    let items = item_labels_of(&options);
    let value_text = value.to_string();
    let selected_value = Some(value_text);
    let growing = growing_of(grow);
    let own_trigger_look = cn([trigger_look(), growing]);

    Select::new()
        .items(items)
        .value(selected_value)
        .on_value_change(move |next: Option<String>| emit_change(on_change.clone(), next))
        .child(
            SelectTrigger::new()
                .look(own_trigger_look)
                .aria_label(aria_label)
                .child(SelectValue::new()),
        )
        .child(
            SelectContent::new()
                .look(select_content_look())
                .children(options.into_iter().map(|option| {
                    SelectItem::new()
                        .key(option.value)
                        .value(option.value.to_string())
                        .disabled(option.disabled)
                        .child(option.label.clone())
                })),
        )
        .into_any_element()
}

fn month_select(props: DropdownProps) -> AnyElement {
    calendar_select(props, true)
}

fn year_select(props: DropdownProps) -> AnyElement {
    calendar_select(props, false)
}

fn selects_nav(props: DropdownNavProps) -> AnyElement {
    div()
        .look(selects_nav_look())
        .children(props.children)
        .into_any_element()
}

fn month_and_year_selects() -> CaptionDropdowns {
    CaptionDropdowns {
        nav: DropdownNav(selects_nav),
        months: Some(Dropdown(month_select)),
        years: Some(Dropdown(year_select)),
    }
}

pub struct CalendarDatePicker11 {
    key: Key,
}

component!(CalendarDatePicker11);
ndekoui_gpui::default_new!(CalendarDatePicker11);

#[allow(dead_code)]
impl CalendarDatePicker11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Single)
            .selected(date())
            .on_select(move |next| date.set(next))
            .class_names(caption_edge_to_edge())
            .default_month(today)
            .start_month(first_month())
            .hide_navigation(true)
            .caption_dropdowns(month_and_year_selects())
    }
}
