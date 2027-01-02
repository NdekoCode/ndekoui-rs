use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FilesIcon, ListChecksIcon, WorkflowIcon};
use ndekoui_gpui::prelude::*;

use super::model::{Desk, PANES, Pane};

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

struct PaneTab {
    key: Key,
    pane: Pane,
    desk: Signal<Desk>,
}

component!(PaneTab);

impl PaneTab {
    #[track_caller]
    pub fn new(pane: Pane, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            pane,
            desk,
        }
    }
}

impl RenderOnce for PaneTab {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { pane, desk, .. } = self;

        let desk = desk;
        let is_active = desk.read().pane == pane;
        html::button()
            .look(cn([tab_look(), tab_look_of(is_active)]))
            .when_some(current_of(is_active), |parent, text| {
                parent.aria_current(text)
            })
            .on_click({
                let pane = pane.clone();
                move |_| desk.write().pane = pane
            })
            .child(match pane {
                Pane::Tasks => ListChecksIcon::new().into_any_element(),
                Pane::Run => WorkflowIcon::new().into_any_element(),
                Pane::Files => FilesIcon::new().into_any_element(),
            })
            .child(pane.label())
    }
}

pub struct PaneBar {
    key: Key,
    desk: Signal<Desk>,
}

component!(PaneBar);

#[allow(dead_code)]
impl PaneBar {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for PaneBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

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
                PANES
                    .into_iter()
                    .map(|pane| PaneTab::new(pane, desk).key(pane.label())),
            )
    }
}
