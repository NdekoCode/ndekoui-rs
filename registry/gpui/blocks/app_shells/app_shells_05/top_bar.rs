use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, PinIcon, PinOffIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::sidebar::SidebarTrigger;

use super::model::{Shell, pin_label_of, trail_of};

fn crumb_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn search_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded_full()
        .px_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .md(|look| look.w(rems(13.0)))
        .svg_look(|look| look.size_4())
}

struct Trail {
    key: Key,
    shell: Signal<Shell>,
}

component!(Trail);

impl Trail {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for Trail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let page = shell.read().page();
        let mut parents = trail_of(page);
        parents.pop();
        Breadcrumb::new()
            .look(Look::new().min_w_0().flex_1())
            .child(
                BreadcrumbList::new()
                    .look(Look::new().flex_nowrap())
                    .children(parents.into_iter().flat_map(|parent| {
                        Roots::new()
                            .child(
                                BreadcrumbItem::new()
                                    .key(parent.id)
                                    .look(
                                        Look::new().hidden().flex_shrink_0().md(|look| look.flex()),
                                    )
                                    .child(
                                        html::button()
                                            .look(crumb_look())
                                            .on_click({
                                                let parent = parent;
                                                move |_| shell.write().open(parent.id)
                                            })
                                            .child(parent.label),
                                    ),
                            )
                            .child(
                                BreadcrumbSeparator::new()
                                    .look(Look::new().hidden().md(|look| look.block())),
                            )
                    }))
                    .child(
                        BreadcrumbItem::new().look(Look::new().min_w_0()).child(
                            BreadcrumbPage::new()
                                .look(Look::new().truncate())
                                .child(page.label),
                        ),
                    ),
            )
    }
}

pub struct TopBar {
    key: Key,
    shell: Signal<Shell>,
}

component!(TopBar);

#[allow(dead_code)]
impl TopBar {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let page = shell.read().page();
        let is_pinned = shell.read().is_pinned();
        let can_go_back = shell.read().can_go_back();
        let can_go_forward = shell.read().can_go_forward();
        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.25))
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .px_2p5(),
            )
            .child(SidebarTrigger::new().label("Toggle the pages"))
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .disabled(!can_go_back)
                    .aria_label("Go back")
                    .on_click({
                        let shell = shell.clone();
                        move |_| shell.write().go_back()
                    })
                    .child(ChevronLeftIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().mr_1())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .disabled(!can_go_forward)
                    .aria_label("Go forward")
                    .on_click({
                        let shell = shell.clone();
                        move |_| shell.write().go_forward()
                    })
                    .child(ChevronRightIcon::new()),
            )
            .child(Trail::new(shell))
            .child(
                html::button()
                    .look(search_look())
                    .aria_label("Search the kitchen")
                    .aria_keyshortcuts("Meta+K Control+K")
                    .on_click({
                        let shell = shell.clone();
                        move |_| shell.write().toggle_search()
                    })
                    .child(SearchIcon::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .flex_1()
                                    .text_left()
                                    .md(|look| look.block()),
                            )
                            .child("Search"),
                    )
                    .child(
                        Kbd::new()
                            .look(Look::new().hidden().md(|look| look.flex()))
                            .child("K"),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(pin_label_of(is_pinned))
                    .on_click(move |_| shell.write().toggle_pin(page.id))
                    .map(|parent| {
                        if is_pinned {
                            return parent.child(PinOffIcon::new());
                        }
                        parent.child(PinIcon::new())
                    }),
            )
    }
}
