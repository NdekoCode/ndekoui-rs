pub mod data;
pub mod glyphs;
pub mod model;
pub mod navigation;
pub mod search;
pub mod shortcut;
pub mod top_bar;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider};

use self::data::{Line, Page};
use self::glyphs::icon_of;
use self::model::{Shell, children_of};
use self::navigation::Navigation;
use self::search::Search;
use self::shortcut::use_search_shortcut;
use self::top_bar::TopBar;

fn tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.99))
        .motion_reduce(|look| look.no_transition())
}

fn icon_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .svg_look(|look| look.size_4())
}

struct PageTile {
    key: Key,
    page: &'static Page,
    shell: Signal<Shell>,
}

component!(PageTile);

impl PageTile {
    #[track_caller]
    pub fn new(page: &'static Page, shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            page,
            shell,
        }
    }
}

impl RenderOnce for PageTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { page, shell, .. } = self;

        let shell = shell;
        html::button()
            .look(tile_look())
            .on_click({
                let page = page;
                move |_| shell.write().open(page.id)
            })
            .child(
                div()
                    .look(icon_look())
                    .data("aria-hidden", true)
                    .child(icon_of(page.id).draw().into_any_element()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(page.label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(page.summary),
                    ),
            )
            .child(
                ChevronRightIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
    }
}

struct LineRow {
    key: Key,
    line: &'static Line,
}

component!(LineRow);

impl LineRow {
    #[track_caller]
    pub fn new(line: &'static Line) -> Self {
        Self {
            key: Key::here(),
            line,
        }
    }
}

impl RenderOnce for LineRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .px_3()
                    .py_2p5()
                    .odd(|look| look.bg(theme().foreground.opacity(0.025))),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(line.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line.hint),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(line.meta),
            )
    }
}

struct PageBody {
    key: Key,
    page: &'static Page,
    shell: Signal<Shell>,
}

component!(PageBody);

impl PageBody {
    #[track_caller]
    pub fn new(page: &'static Page, shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            page,
            shell,
        }
    }
}

impl RenderOnce for PageBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { page, shell, .. } = self;

        div()
            .look(
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_5()
                    .px_5()
                    .pt_6()
                    .pb_10()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(page.label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(page.summary),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2().sm(|look| look.grid_cols(2)))
                    .children(
                        children_of(page.id)
                            .into_iter()
                            .map(|child| PageTile::new(child, shell).key(child.id)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        page.lines
                            .iter()
                            .map(|line| LineRow::new(line).key(line.title)),
                    ),
            )
    }
}

pub struct AppShells05 {
    key: Key,
}

component!(AppShells05);
ndekoui_gpui::default_new!(AppShells05);

#[allow(dead_code)]
impl AppShells05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shell = use_signal(window, cx, Shell::new);
        let page = shell.read().page();
        let message = shell.read().spoken.clone();
        let toggle_search = use_callback(window, cx, {
            let shell = shell.clone();
            move |()| shell.write().toggle_search()
        });
        use_search_shortcut(window, cx, toggle_search);
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .h(vh(100.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .child(Navigation::new(shell))
                    .child(
                        SidebarInset::new().child(TopBar::new(shell)).child(
                            div()
                                .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                                .role(Role::Main)
                                .children(
                                    std::iter::once(page)
                                        .map(|shown| PageBody::new(shown, shell).key(shown.id)),
                                ),
                        ),
                    ),
            )
            .child(Search::new(shell))
            .child(LiveRegion::new().message(message))
    }
}
