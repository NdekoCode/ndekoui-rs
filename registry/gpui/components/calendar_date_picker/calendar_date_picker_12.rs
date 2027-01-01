use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{
    CaptionDropdowns, DayPickerMode, DaySelection, Dropdown, DropdownNav, DropdownNavProps,
    DropdownOption, DropdownProps,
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

fn select_content_look() -> Look {
    Look::new().using(|look, vars| look.max_h(px(416.0).min(vars.px("available-height"))))
}

fn year_nav_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .justify_center()
        .gap_3()
        .descendants("span", |look| {
            look.text_size(px(13.0)).font_weight(FontWeight::MEDIUM)
        })
}

fn first_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(FIRST_MONTH_DAYS)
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

fn year_select(props: DropdownProps) -> AnyElement {
    let DropdownProps {
        value,
        options,
        aria_label,
        on_change,
    } = props;
    let items = item_labels_of(&options);
    let year_text = value.to_string();
    let selected_year = Some(year_text);

    Select::new()
        .items(items)
        .value(selected_year)
        .on_value_change(move |next: Option<String>| emit_change(on_change.clone(), next))
        .child(
            SelectTrigger::new()
                .look(trigger_look())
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

fn year_nav(props: DropdownNavProps) -> AnyElement {
    div()
        .look(year_nav_look())
        .children(props.children)
        .into_any_element()
}

fn year_select_caption() -> CaptionDropdowns {
    CaptionDropdowns {
        nav: DropdownNav(year_nav),
        months: None,
        years: Some(Dropdown(year_select)),
    }
}

pub struct CalendarDatePicker12 {
    key: Key,
}

component!(CalendarDatePicker12);
ndekoui_gpui::default_new!(CalendarDatePicker12);

#[allow(dead_code)]
impl CalendarDatePicker12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));

        AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Single)
            .selected(date())
            .on_select(move |next| date.set(next))
            .default_month(today)
            .start_month(first_month())
            .caption_dropdowns(year_select_caption())
    }
}
