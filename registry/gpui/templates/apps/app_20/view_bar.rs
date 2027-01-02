use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChartBarIcon, SunIcon, TargetIcon};
use ndekoui_gpui::prelude::*;

use super::model::{Journal, VIEWS, View};

fn tab_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_5())
}

fn tab_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

struct ViewTab {
    key: Key,
    view: View,
    journal: Signal<Journal>,
}

component!(ViewTab);

impl ViewTab {
    #[track_caller]
    pub fn new(view: View, journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            view,
            journal,
        }
    }
}

impl RenderOnce for ViewTab {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { view, journal, .. } = self;

        let journal = journal;
        let is_active = journal.read().view == view;
        html::button()
            .look(cn([tab_look(), tab_look_of(is_active)]))
            .when_some(current_of(is_active), |parent, text| {
                parent.aria_current(text)
            })
            .on_click({
                let view = view.clone();
                move |_| journal.write().view = view
            })
            .child(match view {
                View::Today => SunIcon::new().into_any_element(),
                View::Trends => ChartBarIcon::new().into_any_element(),
                View::Goals => TargetIcon::new().into_any_element(),
            })
            .child(view.label())
    }
}

pub struct ViewBar {
    key: Key,
    journal: Signal<Journal>,
}

component!(ViewBar);

#[allow(dead_code)]
impl ViewBar {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for ViewBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .hairline_t()
                    .border_color(theme().border)
                    .flex()
                    .flex_shrink_0()
                    .gap_1()
                    .px_2()
                    .pt_1()
                    .pb_2()
                    .at_container(px(768.0), |look| look.hidden()),
            )
            .role(Role::Navigation)
            .aria_label("Views")
            .children(
                VIEWS
                    .into_iter()
                    .map(|view| ViewTab::new(view, journal).key(view.label())),
            )
    }
}
