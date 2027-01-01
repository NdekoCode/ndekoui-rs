use std::collections::HashMap;
use std::rc::Rc;

use gpui::{ClickEvent, FocusHandle, FontWeight, KeyDownEvent, Role};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::date::{CalendarDate, use_today};
use ndekoui_gpui::day_picker::{
    CalendarDay, CalendarMonth, CalendarWeek, CaptionDropdowns, CaptionLabel, CaptionLabelProps,
    Chevron, ChevronOrientation, ChevronProps, CustomModifier, DayButtonContent, DayPickerMode,
    DayPickerOptions, DayPickerPart, DaySelection, DayState, DayStyle, Dropdown, DropdownNav,
    DropdownNavProps, DropdownProps, LABEL_MONTH_DROPDOWN, LABEL_NAV, LABEL_NEXT, LABEL_PREVIOUS,
    LABEL_WEEK_NUMBER_HEADER, LABEL_YEAR_DROPDOWN, Matcher, MonthFrame, MonthFrameProps, MonthGrid,
    MonthGridProps, SUNDAY, WeekNumberContent, calendar_months, day_state, focus_move_of,
    focus_target, format_caption, format_day, format_month_dropdown, format_week_number,
    format_weekday_name, format_year_dropdown, initial_month, label_grid, label_gridcell,
    label_week_number, label_weekday, month_options, month_to_show, next_month, previous_month,
    step_focus, weekdays, with_month_index, with_year, year_options,
};
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::live_announcer::{DEFAULT_TIMEOUT_MS, Politeness, announce};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const CELL: f32 = 36.0;

const TEXT: f32 = 13.0;

const RTL: &str = "rtl";

const RANGE_START: &str = "range-start";

const RANGE_END: &str = "range-end";

const RANGE_START_ONLY: &str = "range-start-only";

const RANGE_END_ONLY: &str = "range-end-only";

const RANGE_MIDDLE: &str = "range-middle";

fn nav_button() -> Look {
    let variant = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let tone = Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground));
    cn([variant, tone])
}

fn day_button() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .size(px(CELL))
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .rounded(theme.radius_md)
        .p_0()
        .text_size(px(TEXT))
        .tabular()
        .text_color(theme.foreground)
        .cursor_pointer()
        .transition(Moves::ALL, 150, Curve::OutStrong)
        .unless_in_data("selected", |look| {
            look.hover(|look| look.bg(theme.foreground.opacity(0.05)))
        })
        .active(|look| look.scale(0.9))
        .focus_visible(|look| look.z(10).ring(px(3.0), theme.ring.opacity(0.25)))
        .group_data("group", "selected", |look| {
            look.bg(theme.primary).text_color(theme.primary_foreground)
        })
        .group_data("group", "disabled", |look| {
            look.cursor_default()
                .text_color(theme.foreground.opacity(0.3))
                .line_through()
        })
        .group_data("group", "outside", |look| {
            look.text_color(theme.foreground.opacity(0.3))
                .group_data("group", "selected", |look| {
                    look.text_color(theme.primary_foreground)
                })
        })
        .group_data("group", RANGE_START_ONLY, |look| look.rounded_r(px(0.0)))
        .group_data("group", RANGE_END_ONLY, |look| look.rounded_l(px(0.0)))
        .group_data("group", RANGE_MIDDLE, |look| {
            look.rounded(px(0.0))
                .group_data("group", "selected", |look| {
                    look.bg(theme.primary.opacity(0.08))
                        .text_color(theme.foreground)
                })
        })
}

fn today_dot(look: Look) -> Look {
    look.absolute()
        .bottom(px(4.0))
        .left(relative(0.5))
        .z(10)
        .size(px(3.0))
        .translate_x(relative(-0.5))
        .rounded_full()
        .bg(theme().primary)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn today() -> Look {
    let theme = theme();
    Look::new()
        .children_look(|look| look.after(today_dot))
        .when_data("selected", |look| {
            look.unless_data(RANGE_MIDDLE, |look| {
                look.children_look(|look| look.after(|look| look.bg(theme.primary_foreground)))
            })
        })
        .when_data("disabled", |look| {
            look.children_look(|look| look.after(|look| look.bg(theme.foreground.opacity(0.3))))
        })
}

fn months() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .sm(|look| look.flex_row())
}

fn month_caption() -> Look {
    Look::new()
        .relative()
        .z(20)
        .mx(px(40.0))
        .mb(px(4.0))
        .flex()
        .h(px(CELL))
        .items_center()
        .justify_center()
}

fn caption_label() -> Look {
    Look::new()
        .text_size(px(TEXT))
        .font_weight(FontWeight::MEDIUM)
}

fn nav() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .z(10)
        .flex()
        .w_full()
        .justify_between()
}

fn head_cell() -> Look {
    Look::new()
        .size(px(CELL))
        .p_0()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
}

fn day() -> Look {
    Look::new()
        .group("group")
        .size(px(CELL))
        .px_0()
        .py(px(1.0))
        .text_size(px(TEXT))
}

fn outside() -> Look {
    let theme = theme();
    Look::new()
        .text_color(theme.muted_foreground)
        .when_data("selected", |look| {
            look.bg(theme.primary.opacity(0.08))
                .text_color(theme.muted_foreground)
        })
}

fn default_look_of(part: DayPickerPart) -> Look {
    match part {
        DayPickerPart::Months => months(),
        DayPickerPart::Month => Look::new().w_full(),
        DayPickerPart::MonthCaption => month_caption(),
        DayPickerPart::CaptionLabel => caption_label(),
        DayPickerPart::Nav => nav(),
        DayPickerPart::ButtonPrevious | DayPickerPart::ButtonNext => nav_button(),
        DayPickerPart::Weekday | DayPickerPart::WeekNumber => head_cell(),
        DayPickerPart::DayButton => day_button(),
        DayPickerPart::Day => day(),
        DayPickerPart::Today => today(),
        DayPickerPart::Outside => outside(),
        DayPickerPart::Hidden => Look::new().invisible(),
        _ => Look::new(),
    }
}

type PartLooks = HashMap<DayPickerPart, Look>;

fn merged_looks(overrides: &[(DayPickerPart, Look)]) -> PartLooks {
    let mut looks = PartLooks::new();
    for part in DayPickerPart::ALL {
        looks.insert(part, default_look_of(part));
    }
    for (part, look) in overrides {
        let own = default_look_of(*part);
        let merged = cn([own, look.clone()]);
        looks.insert(*part, merged);
    }
    looks
}

/// The cells of a web table grow with what they hold: their size is a least size.
fn as_table_cell(mut look: Look) -> Look {
    let style = look.style();
    let width = style.size.width.take();
    let height = style.size.height.take();
    style.min_size.width = width;
    style.min_size.height = height;
    look.flex().flex_none()
}

fn calendar_chevron(props: ChevronProps) -> AnyElement {
    let size = Look::new().size(px(16.0));
    let look = cn([size, props.look]);
    match props.orientation {
        ChevronOrientation::Left => ChevronLeftIcon::new().look(look).into_any_element(),
        ChevronOrientation::Right => ChevronRightIcon::new().look(look).into_any_element(),
    }
}

fn default_month_frame(props: MonthFrameProps) -> AnyElement {
    div()
        .look(props.look)
        .child(props.children)
        .into_any_element()
}

fn default_caption_label(props: CaptionLabelProps) -> AnyElement {
    div()
        .id("caption")
        .role(Role::Status)
        .look(props.look)
        .child(props.text)
        .into_any_element()
}

fn default_month_grid(props: MonthGridProps) -> AnyElement {
    props.children
}

fn default_day_button_content(date: CalendarDate) -> AnyElement {
    let text = format_day(date);
    text.into_any_element()
}

fn default_week_number_content(number: u32) -> AnyElement {
    let text = format_week_number(number);
    text.into_any_element()
}

pub struct Calendar {
    key: Key,
    mode: Option<DayPickerMode>,
    required: Option<bool>,
    selected: Option<DaySelection>,
    on_select: Option<EventHandler<DaySelection>>,
    today: Option<CalendarDate>,
    month: Option<CalendarDate>,
    default_month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    number_of_months: u32,
    week_starts_on: u32,
    show_outside_days: bool,
    fixed_weeks: bool,
    show_week_number: bool,
    hide_navigation: bool,
    hide_weekdays: bool,
    disable_navigation: bool,
    paged_navigation: bool,
    start_month: Option<CalendarDate>,
    end_month: Option<CalendarDate>,
    disabled: Vec<Matcher>,
    hidden: Vec<Matcher>,
    modifiers: Vec<CustomModifier>,
    modifiers_class_names: Vec<(String, Look)>,
    min: u32,
    max: u32,
    dir: Option<SharedString>,
    look: Look,
    class_names: Vec<(DayPickerPart, Look)>,
    chevron: Chevron,
    month_frame: MonthFrame,
    day_style: Option<DayStyle>,
    exclude_disabled: bool,
    caption_label: CaptionLabel,
    month_grid: MonthGrid,
    day_button_content: DayButtonContent,
    week_number_content: WeekNumberContent,
    caption_dropdowns: Option<CaptionDropdowns>,
}

component!(Calendar);
ndekoui_gpui::default_new!(Calendar);

impl Calendar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            mode: None,
            required: None,
            selected: None,
            on_select: None,
            today: None,
            month: None,
            default_month: None,
            on_month_change: None,
            number_of_months: 1,
            week_starts_on: SUNDAY,
            show_outside_days: true,
            fixed_weeks: false,
            show_week_number: false,
            hide_navigation: false,
            hide_weekdays: false,
            disable_navigation: false,
            paged_navigation: false,
            start_month: None,
            end_month: None,
            disabled: Vec::new(),
            hidden: Vec::new(),
            modifiers: Vec::new(),
            modifiers_class_names: Vec::new(),
            min: 0,
            max: 0,
            dir: None,
            look: Look::new(),
            class_names: Vec::new(),
            chevron: Chevron(calendar_chevron),
            month_frame: MonthFrame(default_month_frame),
            day_style: None,
            exclude_disabled: false,
            caption_label: CaptionLabel(default_caption_label),
            month_grid: MonthGrid(default_month_grid),
            day_button_content: DayButtonContent(default_day_button_content),
            week_number_content: WeekNumberContent(default_week_number_content),
            caption_dropdowns: None,
        }
    }

    pub fn mode(mut self, mode: DayPickerMode) -> Self {
        self.mode = Some(mode);
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    pub fn selected(mut self, selected: DaySelection) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(DaySelection) + 'static) -> Self {
        self.on_select = Some(EventHandler::new(on_select));
        self
    }

    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    pub fn month(mut self, month: CalendarDate) -> Self {
        self.month = Some(month);
        self
    }

    pub fn default_month(mut self, default_month: CalendarDate) -> Self {
        self.default_month = Some(default_month);
        self
    }

    pub fn on_month_change(mut self, on_month_change: impl Fn(CalendarDate) + 'static) -> Self {
        self.on_month_change = Some(EventHandler::new(on_month_change));
        self
    }

    pub fn number_of_months(mut self, number_of_months: u32) -> Self {
        self.number_of_months = number_of_months;
        self
    }

    pub fn week_starts_on(mut self, week_starts_on: u32) -> Self {
        self.week_starts_on = week_starts_on;
        self
    }

    pub fn show_outside_days(mut self, show_outside_days: bool) -> Self {
        self.show_outside_days = show_outside_days;
        self
    }

    pub fn fixed_weeks(mut self, fixed_weeks: bool) -> Self {
        self.fixed_weeks = fixed_weeks;
        self
    }

    pub fn show_week_number(mut self, show_week_number: bool) -> Self {
        self.show_week_number = show_week_number;
        self
    }

    pub fn hide_navigation(mut self, hide_navigation: bool) -> Self {
        self.hide_navigation = hide_navigation;
        self
    }

    pub fn hide_weekdays(mut self, hide_weekdays: bool) -> Self {
        self.hide_weekdays = hide_weekdays;
        self
    }

    pub fn disable_navigation(mut self, disable_navigation: bool) -> Self {
        self.disable_navigation = disable_navigation;
        self
    }

    pub fn paged_navigation(mut self, paged_navigation: bool) -> Self {
        self.paged_navigation = paged_navigation;
        self
    }

    pub fn start_month(mut self, start_month: CalendarDate) -> Self {
        self.start_month = Some(start_month);
        self
    }

    pub fn end_month(mut self, end_month: CalendarDate) -> Self {
        self.end_month = Some(end_month);
        self
    }

    pub fn disabled(mut self, disabled: Vec<Matcher>) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hidden(mut self, hidden: Vec<Matcher>) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn modifiers(mut self, modifiers: Vec<CustomModifier>) -> Self {
        self.modifiers = modifiers;
        self
    }

    pub fn modifiers_class_names(mut self, modifiers_class_names: Vec<(String, Look)>) -> Self {
        self.modifiers_class_names = modifiers_class_names;
        self
    }

    pub fn min(mut self, min: u32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    pub fn dir(mut self, dir: impl Into<SharedString>) -> Self {
        self.dir = Some(dir.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn class_names(mut self, class_names: Vec<(DayPickerPart, Look)>) -> Self {
        self.class_names = class_names;
        self
    }

    pub fn chevron(mut self, chevron: Chevron) -> Self {
        self.chevron = chevron;
        self
    }

    pub fn month_frame(mut self, month_frame: MonthFrame) -> Self {
        self.month_frame = month_frame;
        self
    }

    pub fn day_style(mut self, day_style: DayStyle) -> Self {
        self.day_style = Some(day_style);
        self
    }

    pub fn exclude_disabled(mut self, exclude_disabled: bool) -> Self {
        self.exclude_disabled = exclude_disabled;
        self
    }

    pub fn caption_label(mut self, caption_label: CaptionLabel) -> Self {
        self.caption_label = caption_label;
        self
    }

    pub fn month_grid(mut self, month_grid: MonthGrid) -> Self {
        self.month_grid = month_grid;
        self
    }

    pub fn day_button_content(mut self, day_button_content: DayButtonContent) -> Self {
        self.day_button_content = day_button_content;
        self
    }

    pub fn week_number_content(mut self, week_number_content: WeekNumberContent) -> Self {
        self.week_number_content = week_number_content;
        self
    }

    pub fn caption_dropdowns(mut self, caption_dropdowns: CaptionDropdowns) -> Self {
        self.caption_dropdowns = Some(caption_dropdowns);
        self
    }
}

impl Calendar {
    fn has_year_dropdown(&self) -> bool {
        let Some(dropdowns) = self.caption_dropdowns else {
            return false;
        };
        dropdowns.years.is_some()
    }

    fn options(&self, today: CalendarDate) -> DayPickerOptions {
        let is_rtl = self.dir.as_deref() == Some(RTL);
        DayPickerOptions {
            mode: self.mode,
            required: self.required,
            today,
            week_starts_on: self.week_starts_on,
            number_of_months: self.number_of_months,
            show_outside_days: self.show_outside_days,
            fixed_weeks: self.fixed_weeks,
            show_week_number: self.show_week_number,
            disabled: self.disabled.clone(),
            hidden: self.hidden.clone(),
            modifiers: self.modifiers.clone(),
            start_month: self.start_month,
            end_month: self.end_month,
            disable_navigation: self.disable_navigation,
            paged_navigation: self.paged_navigation,
            min: self.min,
            max: self.max,
            is_rtl,
            exclude_disabled: self.exclude_disabled,
            has_year_dropdown: self.has_year_dropdown(),
        }
    }

    fn selection(&self, own_selection: Option<DaySelection>) -> Option<DaySelection> {
        self.mode?;
        let is_held_by_caller = self.on_select.is_some();
        if is_held_by_caller {
            return self.selected.clone();
        }
        own_selection
    }

    fn first_month(&self, options: &DayPickerOptions, own_month: CalendarDate) -> CalendarDate {
        let Some(asked) = self.month else {
            return own_month;
        };
        initial_month(Some(asked), None, options)
    }

    fn modifier_look(&self, name: &str) -> Option<Look> {
        let found = self
            .modifiers_class_names
            .iter()
            .find(|(known, _)| known == name);
        let (_, look) = found?;
        Some(look.clone())
    }
}

#[derive(Clone)]
struct Picker {
    settings: Rc<Calendar>,
    looks: Rc<PartLooks>,
    options: Rc<DayPickerOptions>,
    selection: Rc<Option<DaySelection>>,
    first_month: CalendarDate,
    own_selection: Signal<Option<DaySelection>>,
    own_month: Signal<CalendarDate>,
    focused: Signal<Option<CalendarDay>>,
    last_focused: Signal<Option<CalendarDay>>,
}

impl Picker {
    fn look_of(&self, part: DayPickerPart) -> Look {
        let look = self.looks.get(&part);
        look.cloned().unwrap_or_default()
    }

    fn go_to_month(&self, date: CalendarDate) {
        let month = month_to_show(date, &self.options);
        let Some(month) = month else {
            return;
        };
        self.own_month.set(month);
        if let Some(handler) = &self.settings.on_month_change {
            handler.call(month);
        }
    }

    fn select(&self, date: CalendarDate) {
        let Some(mode) = self.settings.mode else {
            return;
        };
        let current = self.selection.as_ref().clone();
        let current = current.unwrap_or_else(|| DaySelection::empty(mode));
        let next = current.select(date, &self.options);
        let Some(next) = next else {
            return;
        };
        self.own_selection.set(Some(next.clone()));
        if let Some(handler) = &self.settings.on_select {
            handler.call(next);
        }
    }

    fn click(&self, day: CalendarDay) {
        self.focused.set(Some(day));
        self.select(day.date);
    }

    fn receive_focus(&self, day: CalendarDay) {
        self.last_focused.set(Some(day));
        let is_known = *self.focused.peek() == Some(day);
        if is_known {
            return;
        }
        self.focused.set(Some(day));
    }

    /// Another day may already be on its way to the focus: only the day that held it lets go.
    fn lose_focus(&self, day: CalendarDay) {
        let is_held = *self.focused.peek() == Some(day);
        if is_held {
            self.focused.set(None);
        }
    }

    fn press_key(&self, event: &KeyDownEvent, cx: &mut App) {
        let key = web_key(&event.keystroke);
        let has_shift = event.keystroke.modifiers.shift;
        let is_rtl = self.options.is_rtl;
        let focus_move = focus_move_of(&key, has_shift, is_rtl);
        let Some(focus_move) = focus_move else {
            return;
        };
        cx.stop_propagation();
        let current = *self.focused.peek();
        let Some(current) = current else {
            return;
        };
        let step = step_focus(focus_move, current, self.first_month, &self.options);
        let Some(step) = step else {
            return;
        };
        if let Some(month) = step.month {
            self.go_to_month(month);
        }
        self.focused.set(Some(step.day));
    }
}

fn speak_month(spoken: CopyValue<CalendarDate>, month: CalendarDate) {
    let is_same = spoken.get() == month;
    if is_same {
        return;
    }
    spoken.set(month);
    let caption = format_caption(month);
    announce(&caption, Politeness::Polite, DEFAULT_TIMEOUT_MS);
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page_today = use_today(window, cx);
        let known_today = self.today.or(page_today.get());
        let Some(today) = known_today else {
            return div().into_any_element();
        };
        let options = self.options(today);
        let own_selection = use_signal(window, cx, || self.selected.clone());
        let own_month = use_signal(window, cx, || {
            initial_month(self.month, self.default_month, &options)
        });
        let focused = use_signal(window, cx, || None::<CalendarDay>);
        let last_focused = use_signal(window, cx, || None::<CalendarDay>);
        let selection = self.selection(own_selection.get());
        let first_month = self.first_month(&options, own_month.get());
        let spoken_month = use_hook(window, cx, || CopyValue::new(first_month));
        speak_month(spoken_month, first_month);
        let months = calendar_months(first_month, &options);
        let last = last_focused.get();
        let tab_stop = focus_target(&months, &options, selection.as_ref(), last);
        let looks = merged_looks(&self.class_names);
        let shows_navigation = !self.hide_navigation;
        let root = Look::new().w_fit();
        let look = cn([root, self.look.clone()]);
        let picker = Picker {
            settings: Rc::new(self),
            looks: Rc::new(looks),
            options: Rc::new(options),
            selection: Rc::new(selection),
            first_month,
            own_selection,
            own_month,
            focused,
            last_focused,
        };
        let focused_day = focused.get();
        let drawn_months = months
            .iter()
            .enumerate()
            .map(|(index, month)| month_view(&picker, index, month, focused_day, tab_stop));
        let mut body = div().look(picker.look_of(DayPickerPart::Months));
        if shows_navigation {
            body = body.child(navigation(&picker));
        }
        let body = body.children(drawn_months);
        div().look(look).child(body).into_any_element()
    }
}

fn chevron_view(
    picker: &Picker,
    orientation: ChevronOrientation,
    is_unavailable: bool,
) -> AnyElement {
    let props = ChevronProps {
        orientation,
        look: picker.look_of(DayPickerPart::Chevron),
        disabled: is_unavailable,
    };
    let Chevron(draw) = picker.settings.chevron;
    draw(props)
}

fn navigation(picker: &Picker) -> impl IntoElement {
    let previous = previous_month(picker.first_month, &picker.options);
    let next = next_month(picker.first_month, &picker.options);
    let back = NavStep {
        label: LABEL_PREVIOUS,
        part: DayPickerPart::ButtonPrevious,
        orientation: ChevronOrientation::Left,
        month: previous,
    };
    let forward = NavStep {
        label: LABEL_NEXT,
        part: DayPickerPart::ButtonNext,
        orientation: ChevronOrientation::Right,
        month: next,
    };
    div()
        .id("nav")
        .role(Role::Navigation)
        .aria_label(LABEL_NAV)
        .look(picker.look_of(DayPickerPart::Nav))
        .child(nav_button_view(picker, back))
        .child(nav_button_view(picker, forward))
}

struct NavStep {
    label: &'static str,
    part: DayPickerPart,
    orientation: ChevronOrientation,
    month: Option<CalendarDate>,
}

fn nav_button_view(picker: &Picker, step: NavStep) -> impl IntoElement {
    let month = step.month;
    let is_unavailable = month.is_none();
    let chevron = chevron_view(picker, step.orientation, is_unavailable);
    let go_picker = picker.clone();
    let go = move |_: &ClickEvent, _: &mut Window, _: &mut App| {
        let Some(month) = month else {
            return;
        };
        go_picker.go_to_month(month);
    };
    div()
        .id(step.label)
        .role(Role::Button)
        .aria_label(step.label)
        .tab_index(0)
        .tab_stop(!is_unavailable)
        .on_click(go)
        .look(picker.look_of(step.part))
        .data("aria-disabled", is_unavailable)
        .child(chevron)
}

fn month_index_of(date: CalendarDate) -> i32 {
    let month_number = date.month() as i32;
    month_number - 1
}

fn month_control(
    picker: &Picker,
    display_month: CalendarDate,
    dropdown: Option<Dropdown>,
) -> AnyElement {
    let Some(Dropdown(draw)) = dropdown else {
        let name = format_month_dropdown(display_month);
        let month = div().look(Look::new()).tag("span").child(name);
        return month.into_any_element();
    };
    let change_picker = picker.clone();
    let on_change = EventHandler::new(move |index: i32| {
        let target = with_month_index(display_month, index);
        change_picker.go_to_month(target);
    });
    let props = DropdownProps {
        value: month_index_of(display_month),
        options: month_options(display_month, &picker.options),
        aria_label: LABEL_MONTH_DROPDOWN,
        on_change,
    };
    draw(props)
}

fn year_control(
    picker: &Picker,
    display_month: CalendarDate,
    dropdown: Option<Dropdown>,
) -> AnyElement {
    let Some(Dropdown(draw)) = dropdown else {
        let year = format_year_dropdown(display_month);
        return year.into_any_element();
    };
    let change_picker = picker.clone();
    let on_change = EventHandler::new(move |year: i32| {
        let target = with_year(display_month, year);
        change_picker.go_to_month(target);
    });
    let props = DropdownProps {
        value: display_month.year(),
        options: year_options(&picker.options),
        aria_label: LABEL_YEAR_DROPDOWN,
        on_change,
    };
    draw(props)
}

fn caption_view(picker: &Picker, display_month: CalendarDate) -> AnyElement {
    let settings = picker.settings.as_ref();
    let text = format_caption(display_month);
    let Some(dropdowns) = settings.caption_dropdowns else {
        let props = CaptionLabelProps {
            look: picker.look_of(DayPickerPart::CaptionLabel),
            text,
        };
        let CaptionLabel(draw) = settings.caption_label;
        return draw(props);
    };
    let month_part = month_control(picker, display_month, dropdowns.months);
    let year_part = year_control(picker, display_month, dropdowns.years);
    let status = div()
        .id("caption-status")
        .role(Role::Status)
        .look(Look::new().sr_only())
        .child(text)
        .into_any_element();
    let props = DropdownNavProps {
        children: vec![month_part, year_part, status],
    };
    let DropdownNav(draw) = dropdowns.nav;
    draw(props)
}

fn month_view(
    picker: &Picker,
    index: usize,
    month: &CalendarMonth,
    focused_day: Option<CalendarDay>,
    tab_stop: Option<CalendarDay>,
) -> impl IntoElement {
    let settings = picker.settings.as_ref();
    let caption = div()
        .look(picker.look_of(DayPickerPart::MonthCaption))
        .child(caption_view(picker, month.date));
    let weeks = month
        .weeks
        .iter()
        .enumerate()
        .map(|(index, week)| week_view(picker, index, week, focused_day, tab_stop));
    let rows = div()
        .flex()
        .flex_col()
        .look(picker.look_of(DayPickerPart::Weeks))
        .children(weeks);
    let mut table = div()
        .id("grid")
        .role(Role::Grid)
        .aria_label(label_grid(month.date))
        .flex()
        .flex_col()
        .look(picker.look_of(DayPickerPart::MonthGrid));
    if !settings.hide_weekdays {
        table = table.child(weekdays_view(picker));
    }
    let table = table.child(rows).into_any_element();
    let MonthGrid(draw_grid) = settings.month_grid;
    let grid = draw_grid(MonthGridProps { children: table });
    let content = div()
        .flex()
        .flex_col()
        .child(caption)
        .child(grid)
        .into_any_element();
    let props = MonthFrameProps {
        month: month.date,
        display_index: index,
        look: picker.look_of(DayPickerPart::Month),
        children: content,
    };
    let MonthFrame(draw) = settings.month_frame;
    div().id(("month", index)).child(draw(props))
}

fn weekdays_view(picker: &Picker) -> impl IntoElement {
    let days = weekdays(&picker.options);
    let look = as_table_cell(picker.look_of(DayPickerPart::Weekday));
    let heads = days.into_iter().map(|day| weekday_head(day, look.clone()));
    let mut row = div()
        .id("weekdays")
        .role(Role::Row)
        .flex()
        .look(picker.look_of(DayPickerPart::Weekdays));
    if picker.settings.show_week_number {
        row = row.child(week_number_head(picker));
    }
    row.children(heads)
}

/// It holds no text on screen, so it takes the width of the week numbers under it.
fn week_number_head(picker: &Picker) -> impl IntoElement {
    let width = picker.look_of(DayPickerPart::WeekNumber);
    let own = picker.look_of(DayPickerPart::WeekNumberHeader);
    let look = as_table_cell(cn([width, own]));
    div()
        .id("week-number")
        .role(Role::ColumnHeader)
        .aria_label(LABEL_WEEK_NUMBER_HEADER)
        .look(look)
}

fn weekday_head(day: CalendarDate, look: Look) -> impl IntoElement {
    div()
        .id(day.iso_string())
        .role(Role::ColumnHeader)
        .aria_label(label_weekday(day))
        .items_center()
        .justify_center()
        .look(look)
        .child(format_weekday_name(day))
}

fn week_view(
    picker: &Picker,
    index: usize,
    week: &CalendarWeek,
    focused_day: Option<CalendarDay>,
    tab_stop: Option<CalendarDay>,
) -> impl IntoElement {
    let days = week
        .days
        .iter()
        .map(|day| day_view(picker, *day, focused_day, tab_stop));
    let mut row = div()
        .id(("week", index))
        .role(Role::Row)
        .flex()
        .look(picker.look_of(DayPickerPart::Week));
    if picker.settings.show_week_number {
        row = row.child(week_number_view(picker, week.number));
    }
    row.children(days)
}

fn week_number_view(picker: &Picker, number: u32) -> impl IntoElement {
    let WeekNumberContent(draw) = picker.settings.week_number_content;
    let look = as_table_cell(picker.look_of(DayPickerPart::WeekNumber));
    div()
        .id("number")
        .role(Role::RowHeader)
        .aria_label(label_week_number(number))
        .items_center()
        .justify_center()
        .look(look)
        .child(draw(number))
}

/// The looks of a day, in the order of the web edition: a later state wins.
fn day_look(picker: &Picker, day: CalendarDay, state: &DayState) -> Look {
    let flags = state.flags;
    let states = [
        ("focused", state.focused, DayPickerPart::Focused),
        ("disabled", flags.disabled, DayPickerPart::Disabled),
        ("hidden", flags.hidden, DayPickerPart::Hidden),
        ("outside", flags.outside, DayPickerPart::Outside),
        ("today", flags.today, DayPickerPart::Today),
    ];
    let selection_states = [
        ("selected", state.selected, DayPickerPart::Selected),
        ("range_start", state.range_start, DayPickerPart::RangeStart),
        ("range_end", state.range_end, DayPickerPart::RangeEnd),
        (
            "range_middle",
            state.range_middle,
            DayPickerPart::RangeMiddle,
        ),
    ];
    let mut looks = vec![picker.look_of(DayPickerPart::Day)];
    for (name, is_active, part) in states {
        if is_active {
            looks.push(state_look(picker, name, part));
        }
    }
    for name in &state.custom {
        let look = picker.settings.modifier_look(name);
        looks.extend(look);
    }
    for (name, is_active, part) in selection_states {
        if is_active {
            looks.push(state_look(picker, name, part));
        }
    }
    if let Some(DayStyle(draw)) = picker.settings.day_style {
        let selection = picker.selection.as_ref().as_ref();
        looks.extend(draw(day.date, selection));
    }
    as_table_cell(cn(looks))
}

fn state_look(picker: &Picker, name: &str, part: DayPickerPart) -> Look {
    let chosen = picker.settings.modifier_look(name);
    chosen.unwrap_or_else(|| picker.look_of(part))
}

fn day_view(
    picker: &Picker,
    day: CalendarDay,
    focused_day: Option<CalendarDay>,
    tab_stop: Option<CalendarDay>,
) -> impl IntoElement {
    let options = picker.options.as_ref();
    let selection = picker.selection.as_ref().as_ref();
    let state = day_state(day, options, selection, focused_day);
    let look = day_look(picker, day, &state);
    let is_start_only = state.range_start && !state.range_end;
    let is_end_only = state.range_end && !state.range_start;
    let mut cell = div()
        .id(day.key())
        .role(Role::GridCell)
        .aria_selected(state.selected);
    if !options.is_interactive() {
        cell = cell.aria_label(label_gridcell(day.date, state.flags.today));
    }
    let is_tab_stop = tab_stop == Some(day);
    cell.look(look)
        .data("selected", state.selected)
        .data("disabled", state.flags.disabled)
        .data("hidden", state.flags.hidden)
        .data("outside", day.is_outside())
        .data("focused", state.focused)
        .data("today", state.flags.today)
        .data(RANGE_START, state.range_start)
        .data(RANGE_END, state.range_end)
        .data(RANGE_START_ONLY, is_start_only)
        .data(RANGE_END_ONLY, is_end_only)
        .data(RANGE_MIDDLE, state.range_middle)
        .child(day_content(picker, day, &state, is_tab_stop))
}

fn day_content(
    picker: &Picker,
    day: CalendarDay,
    state: &DayState,
    is_tab_stop: bool,
) -> AnyElement {
    let is_interactive = picker.options.is_interactive();
    if !is_interactive {
        return format_day(day.date).into_any_element();
    }
    if state.flags.hidden {
        return hidden_day(picker);
    }
    let button = DayButton {
        key: Key::here(),
        picker: picker.clone(),
        day,
        label: state.button_label(day.date),
        is_disabled: state.flags.disabled,
        is_focused: state.focused,
        is_tab_stop,
    };
    button.into_any_element()
}

/// Keeps the column as wide as the days above and below.
fn hidden_day(picker: &Picker) -> AnyElement {
    div()
        .look(picker.look_of(DayPickerPart::DayButton))
        .into_any_element()
}

struct DayButton {
    key: Key,
    picker: Picker,
    day: CalendarDay,
    label: String,
    is_disabled: bool,
    is_focused: bool,
    is_tab_stop: bool,
}

component!(DayButton);

impl DayButton {
    fn follow_focus(&self, focus: &FocusHandle, window: &mut Window, cx: &mut App) {
        let had_focus = use_hook(window, cx, || CopyValue::new(false));
        let has_focus = focus.is_focused(window);
        let had_it = had_focus.get();
        had_focus.set(has_focus);
        if has_focus && !had_it {
            self.picker.receive_focus(self.day);
            return;
        }
        if had_it && !has_focus {
            self.picker.lose_focus(self.day);
            return;
        }
        let is_asked = self.is_focused && !has_focus;
        if is_asked {
            let focus = focus.clone();
            window.defer(cx, move |window, cx| focus.focus(window, cx));
        }
    }
}

impl RenderOnce for DayButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let new_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || new_focus);
        self.follow_focus(&focus, window, cx);
        let day = self.day;
        let is_disabled = self.is_disabled;
        let can_take_focus = !is_disabled || self.is_focused;
        let DayButtonContent(draw) = self.picker.settings.day_button_content;
        let look = self.picker.look_of(DayPickerPart::DayButton);
        let click_picker = self.picker.clone();
        let key_picker = self.picker;
        let mut button = div().id("day").role(Role::Button).aria_label(self.label);
        if can_take_focus {
            button = button
                .track_focus(&focus.tab_index(0).tab_stop(self.is_tab_stop))
                .on_key_down(move |event, _, cx| key_picker.press_key(event, cx));
        }
        if !is_disabled {
            button = button.on_click(move |_, _, cx| {
                cx.stop_propagation();
                click_picker.click(day);
            });
        }
        button.look(look).child(draw(day.date))
    }
}
