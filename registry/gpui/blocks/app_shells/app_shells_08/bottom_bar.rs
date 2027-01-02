use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::sidebar::use_sidebar;

use super::glyphs::icon_of;
use super::model::{PAGES, Page, Shell};
use super::top_bar::current_of;

fn bar_look() -> Look {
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
        .at_container_named("sidebar", px(768.0), |look| look.hidden())
}

fn item_look() -> Look {
    Look::new()
        .relative()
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

fn count_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .absolute()
        .top_0p5()
        .left_1_2()
        .ml_1p5()
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
}

fn ink_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

pub struct BottomBar {
    key: Key,
    shell: Signal<Shell>,
}

component!(BottomBar);

#[allow(dead_code)]
impl BottomBar {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for BottomBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let sidebar = use_sidebar(window, cx);
        let current = shell.read().page;
        let left = shell.read().left_today();
        div()
            .look(bar_look())
            .role(Role::Navigation)
            .aria_label("Pages")
            .children(PAGES.into_iter().map(|page| {
                html::button()
                    .key(page.label())
                    .look(cn([item_look(), ink_of(page == current)]))
                    .when_some(current_of(page == current), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let page = page.clone();
                        let shell = shell.clone();
                        move |_| shell.write().open(page)
                    })
                    .child(icon_of(page).draw().into_any_element())
                    .child(page.label())
                    .when(page == Page::Today && left > 0, |parent| {
                        parent.child(div().look(count_look()).child(left.to_string()))
                    })
            }))
            .child(
                html::button()
                    .look(cn([item_look(), ink_of(false)]))
                    .aria_label("Open the projects of this workspace")
                    .on_click(move |_| sidebar.open_sheet())
                    .child(MenuIcon::new())
                    .child("More"),
            )
    }
}
