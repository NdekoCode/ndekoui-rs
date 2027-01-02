use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{OWNER_NAME, SHOP_NAME};
use super::glyphs::icon_of_page;
use super::model::{PAGES, Page, Shop, Stage};

fn side_row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn bottom_row_look() -> Look {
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

fn side_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn bottom_look_of(is_active: bool) -> Look {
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

fn count_of(shop: &Shop, page: Page) -> Option<String> {
    let count = match page {
        Page::Orders => shop.count_in(Stage::New),
        Page::Products => shop.low_count(),
        Page::Customers => 0,
    };
    if count == 0 {
        return None;
    }
    Some(count.to_string())
}

pub struct SideNavigation {
    key: Key,
    shop: Signal<Shop>,
}

component!(SideNavigation);

#[allow(dead_code)]
impl SideNavigation {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for SideNavigation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let current = shop.read().page;
        div()
            .look(
                Look::new()
                    .hidden()
                    .w(rems(13.0))
                    .flex_shrink_0()
                    .flex_col()
                    .gap_4()
                    .p_3()
                    .at_container(px(768.0), |look| look.flex()),
            )
            .role(Role::Complementary)
            .aria_label("Shop")
            .child(
                div()
                    .look(Look::new().flex().h_8().items_center().gap_2().px_1p5())
                    .child(
                        CompanyMark::new()
                            .look(Look::new().size_6().rounded(theme().radius_md))
                            .seed(SHOP_NAME),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(SHOP_NAME),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .role(Role::Navigation)
                    .aria_label("Pages")
                    .children(PAGES.into_iter().map(|page| {
                        html::button()
                            .key(page.label())
                            .look(cn([side_row_look(), side_look_of(page == current)]))
                            .when_some(current_of(page == current), |parent, text| {
                                parent.aria_current(text)
                            })
                            .on_click({
                                let page = page.clone();
                                let shop = shop.clone();
                                move |_| shop.write().go_to(page)
                            })
                            .child(icon_of_page(page).draw().into_any_element())
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(page.label()),
                            )
                            .when_some(count_of(&shop.read(), page), |parent, count| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(count),
                                )
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().mt_auto().flex().items_center().gap_2().px_1p5())
                    .child(Avatar::new().look(Look::new().size_7()).seed(OWNER_NAME))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(OWNER_NAME),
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
                                    .child("Shop owner"),
                            ),
                    ),
            )
    }
}

pub struct BottomNavigation {
    key: Key,
    shop: Signal<Shop>,
}

component!(BottomNavigation);

#[allow(dead_code)]
impl BottomNavigation {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for BottomNavigation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let current = shop.read().page;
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
            .aria_label("Pages")
            .children(PAGES.into_iter().map(|page| {
                html::button()
                    .key(page.label())
                    .look(cn([bottom_row_look(), bottom_look_of(page == current)]))
                    .when_some(current_of(page == current), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let page = page.clone();
                        let shop = shop.clone();
                        move |_| shop.write().go_to(page)
                    })
                    .child(icon_of_page(page).draw().into_any_element())
                    .child(page.label())
            }))
    }
}
