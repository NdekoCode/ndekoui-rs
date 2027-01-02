use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::expandable_search::ExpandableSearch;
use super::parts::logo::LogoLink;
use super::parts::mobile_nav::{MobileNav, MobileNavLink, MobileNavLinks, MobileNavSeparator};
use super::parts::nav_links::{NavLinkItem, NavLinks};
use super::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Products",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Categories",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Deals",
        icon: None,
    },
];

const CART_COUNT: usize = 2;

fn cart_label_of(count: usize) -> String {
    if count == 1 {
        return "Cart, 1 item".to_string();
    }
    format!("Cart, {count} items")
}

struct CartCount {
    key: Key,
    count: usize,
}

component!(CartCount);

impl CartCount {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for CartCount {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { count, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().primary_foreground.opacity(0.6))
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(count.to_string())
    }
}

pub struct Navbar04 {
    key: Key,
}

component!(Navbar04);
ndekoui_gpui::default_new!(Navbar04);

#[allow(dead_code)]
impl Navbar04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (active_label, navigate) = use_active_link(window, cx, "");
        let cart_label = cart_label_of(CART_COUNT);
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .px_4()
                    .md(|look| look.px_6()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_16()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().items_center().gap_2())
                            .child(
                                MobileNav::new()
                                    .look(Look::new().w_40())
                                    .child(
                                        MobileNavLinks::new(&LINKS)
                                            .active_label(active_label())
                                            .on_navigate(navigate),
                                    )
                                    .child(MobileNavSeparator::new())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col())
                                            .role(Role::List)
                                            .child(div().child(
                                                MobileNavLink::new().href("#").child("Sign in"),
                                            )),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().mt_1().w_full())
                                            .aria_label(cart_label.clone())
                                            .href("#")
                                            .child("Cart")
                                            .child(CartCount::new().count(CART_COUNT)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_1()
                                            .items_center()
                                            .gap_6()
                                            .max_md(|look| look.justify_between()),
                                    )
                                    .child(LogoLink::new())
                                    .child(
                                        NavLinks::new(&LINKS)
                                            .look(Look::new().max_md(|look| look.hidden()))
                                            .active_label(active_label())
                                            .on_navigate(navigate),
                                    )
                                    .child(ExpandableSearch::new()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .max_md(|look| look.hidden()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .href("#")
                                    .child("Sign in"),
                            )
                            .child(
                                Button::new()
                                    .aria_label(cart_label)
                                    .href("#")
                                    .child("Cart")
                                    .child(CartCount::new().count(CART_COUNT)),
                            ),
                    ),
            )
    }
}
