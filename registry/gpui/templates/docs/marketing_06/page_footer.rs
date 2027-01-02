use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::focus_ring;

use super::pages::{PAGES, PageId, page_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn previous_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
}

fn next_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .at_container(px(512.0), |look| look.col_start(2).items_end().text_right())
}

fn neighbour_of(page_id: PageId, offset: isize) -> Option<PageId> {
    let index = PAGES.iter().position(|page| page.id == page_id)?;
    let neighbour = index.checked_add_signed(offset)?;
    let page = PAGES.get(neighbour)?;
    Some(page.id)
}

fn look_of(pressed: Option<&'static str>, control: &'static str, look: Look) -> Look {
    let is_pressed = pressed == Some(control);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([card_look(), look, focus_ring(), pressed_look])
}

fn previous_of(
    page_id: PageId,
    pressed: Option<&'static str>,
    on_open: EventHandler<PageId>,
) -> AnyElement {
    let href = format!("#{}", page_id.id());
    let look = look_of(pressed, "previous-page", previous_look());
    let title = page_of(page_id).title;
    let open = move |_: ClickEvent| {
        prevent_default();
        on_open.call(page_id);
    };
    html::anchor()
        .look(look)
        .href(href)
        .on_click(open)
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(
                    ArrowLeftIcon::new().look(
                        Look::new()
                            .size_3p5()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(-0.125))),
                    ),
                )
                .child("Previous"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(title),
        )
        .into_any_element()
}

fn next_of(
    page_id: PageId,
    pressed: Option<&'static str>,
    on_open: EventHandler<PageId>,
) -> AnyElement {
    let href = format!("#{}", page_id.id());
    let look = look_of(pressed, "next-page", next_look());
    let title = page_of(page_id).title;
    let open = move |_: ClickEvent| {
        prevent_default();
        on_open.call(page_id);
    };
    html::anchor()
        .look(look)
        .href(href)
        .on_click(open)
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("Next")
                .child(
                    ArrowRightIcon::new().look(
                        Look::new()
                            .size_3p5()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                    ),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(title),
        )
        .into_any_element()
}

pub struct PageFooter {
    key: Key,
    page_id: PageId,
    pressed: Option<&'static str>,
    on_open: EventHandler<PageId>,
}

component!(PageFooter);

#[allow(dead_code)]
impl PageFooter {
    #[track_caller]
    pub fn new(page_id: PageId) -> Self {
        Self {
            key: Key::here(),
            page_id,
            pressed: None,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(PageId) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for PageFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page_id,
            pressed,
            on_open,
            ..
        } = self;

        let previous_id = neighbour_of(page_id, -1);
        let next_id = neighbour_of(page_id, 1);
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_3()
                    .at_container(px(512.0), |look| look.grid_cols(2)),
            )
            .role(Role::Navigation)
            .aria_label("Previous and next pages")
            .when_some(previous_id, |parent, id| {
                parent.child(previous_of(id, pressed, on_open.clone()))
            })
            .when_some(next_id, |parent, id| {
                parent.child(next_of(id, pressed, on_open))
            })
    }
}
