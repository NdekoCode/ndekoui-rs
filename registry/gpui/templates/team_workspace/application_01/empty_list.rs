use gpui::Empty;
use ndekoui_gpui::icons::{CircleCheckIcon, PlusIcon, SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::task_model::{Filters, Scope, active_filter_count_of, count_label, scope_of};

struct EmptyFrame {
    key: Key,
    icon: AnyElement,
    title: &'static str,
    line: String,
    children: Vec<AnyElement>,
}

component!(EmptyFrame);

impl EmptyFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            icon: Empty.into_any_element(),
            title: "",
            line: String::new(),
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }
}

impl ParentElement for EmptyFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for EmptyFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .py_16()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(icon),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_4()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .max_w_96()
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(line),
            )
            .child(div().look(Look::new().mt_4()).children(children))
    }
}

fn criteria_of(query: &str, filters: &Filters) -> String {
    let trimmed = query.trim();
    let filter_count = active_filter_count_of(filters);
    let filter_phrase = count_label(filter_count, "filter", "filters");
    let has_filters = filter_count > 0;
    if trimmed.is_empty() {
        return filter_phrase;
    }
    if !has_filters {
        return format!("“{trimmed}”");
    }
    format!("“{trimmed}” with {filter_phrase}")
}

fn reach_of(scope: Scope, scope_total: usize) -> String {
    let option = scope_of(scope);
    if scope_total == 0 {
        return format!("and there are no {} yet", option.plural);
    }
    if scope_total == 1 {
        return format!("clear them to see the one {}", option.singular);
    }
    format!("clear them to see all {scope_total} {}", option.plural)
}

fn filtered_line_of(scope: Scope, query: &str, filters: &Filters, scope_total: usize) -> String {
    let option = scope_of(scope);
    let criteria = criteria_of(query, filters);
    let reach = reach_of(scope, scope_total);
    format!("No {} matches {criteria}, {reach}", option.singular)
}

pub struct FilteredEmpty {
    key: Key,
    scope: Scope,
    query: String,
    filters: Filters,
    scope_total: usize,
    on_clear: EventHandler<()>,
}

component!(FilteredEmpty);

#[allow(dead_code)]
impl FilteredEmpty {
    #[track_caller]
    pub fn new(scope: Scope, filters: Filters) -> Self {
        Self {
            key: Key::here(),
            scope,
            query: String::new(),
            filters,
            scope_total: 0,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn scope_total(mut self, scope_total: usize) -> Self {
        self.scope_total = scope_total;
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for FilteredEmpty {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            scope,
            query,
            filters,
            scope_total,
            on_clear,
            ..
        } = self;

        let line = filtered_line_of(scope, &query, &filters, scope_total);
        EmptyFrame::new()
            .icon(SearchIcon::new().into_any_element())
            .title("No tasks match")
            .line(line)
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_clear.call(()))
                    .child(XIcon::new())
                    .child("Clear filters"),
            )
    }
}

pub struct ScopeEmpty {
    key: Key,
    scope: Scope,
    on_new_task: EventHandler<()>,
    on_show_active: EventHandler<()>,
}

component!(ScopeEmpty);

#[allow(dead_code)]
impl ScopeEmpty {
    #[track_caller]
    pub fn new(scope: Scope) -> Self {
        Self {
            key: Key::here(),
            scope,
            on_new_task: Callback::new(|_| {}),
            on_show_active: Callback::new(|_| {}),
        }
    }

    pub fn on_new_task(mut self, on_new_task: impl Fn(()) + 'static) -> Self {
        self.on_new_task = Callback::new(on_new_task);
        self
    }

    pub fn on_show_active(mut self, on_show_active: impl Fn(()) + 'static) -> Self {
        self.on_show_active = Callback::new(on_show_active);
        self
    }
}

impl RenderOnce for ScopeEmpty {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            scope,
            on_new_task,
            on_show_active,
            ..
        } = self;

        if scope == Scope::Done {
            return EmptyFrame::new()
                .icon(CircleCheckIcon::new().into_any_element())
                .title("No finished tasks")
                .line("Tasks moved to Done appear here")
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| on_show_active.call(()))
                        .child("Show active tasks"),
                )
                .into_any_element();
        }
        EmptyFrame::new()
            .icon(CircleCheckIcon::new().into_any_element())
            .title("No active tasks")
            .line("All tasks are done, add one to plan what comes next")
            .child(
                Button::new()
                    .on_click(move |_| on_new_task.call(()))
                    .child(PlusIcon::new())
                    .child("New task"),
            )
            .into_any_element()
    }
}
