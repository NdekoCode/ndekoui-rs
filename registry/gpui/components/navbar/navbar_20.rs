use ndekoui_gpui::icons::{ClockIcon, PowerIcon, PowerOffIcon, ZapIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

use crate::components::ui::badge::{Badge, BadgeVariant};

use super::parts::mobile_nav::{MobileNav, MobileNavLinks};
use super::parts::nav_links::{NavIndicator, NavLinkItem, NavLinks};
use super::parts::use_active_link::use_active_link;

const LINKS: [NavLinkItem; 3] = [
    NavLinkItem {
        href: "#",
        label: "Overview",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Graphs",
        icon: None,
    },
    NavLinkItem {
        href: "#",
        label: "Backups",
        icon: None,
    },
];

fn power_track_look() -> Look {
    Look::new()
        .group("power")
        .flex()
        .h_7()
        .w_12()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .bg(theme().foreground.opacity(0.15))
        .p_0p5()
        .transition(Moves::COLORS, 200, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("checked", |look| look.bg(theme().primary))
        .dark(|look| look.bg(theme().foreground.opacity(0.2)))
}

fn power_thumb_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(white())
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(0.0), black().opacity(0.04)).spread_radius(theme().hairline),
        ])
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .when_data("checked", |look| look.translate_x(rems(1.25)))
}

fn power_glyph_look() -> Look {
    Look::new().absolute().size_3p5().transition(
        Moves::OPACITY | Moves::MOVE,
        150,
        Curve::OutStrong,
    )
}

pub struct Navbar20 {
    key: Key,
}

component!(Navbar20);
ndekoui_gpui::default_new!(Navbar20);

#[allow(dead_code)]
impl Navbar20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (active_label, navigate) = use_active_link(window, cx, "Overview");
        let off_look = cn([
            power_glyph_look(),
            Look::new().text_color(theme().muted_foreground).group_data(
                "power",
                "checked",
                |look| look.scale(0.75).opacity(0.0),
            ),
        ]);
        let on_look = cn([
            power_glyph_look(),
            Look::new()
                .text_color(theme().primary_ink)
                .scale(0.75)
                .opacity(0.0)
                .group_data("power", "checked", |look| look.scale(1.0).opacity(1.0)),
        ]);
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
                    .look(Look::new().flex().h_16().justify_between().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().md(|look| look.hidden()),
                                    )
                                    .child(
                                        MobileNav::new().look(Look::new().w(rems(9.0))).child(
                                            MobileNavLinks::new(&LINKS)
                                                .active_label(active_label())
                                                .on_navigate(navigate),
                                        ),
                                    ),
                            )
                            .child(
                                NavLinks::new(&LINKS)
                                    .look(Look::new().max_md(|look| look.hidden()))
                                    .active_label(active_label())
                                    .on_navigate(navigate)
                                    .indicator(NavIndicator::Underline),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_4())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        Badge::new()
                                            .look(Look::new().gap_1p5())
                                            .variant(BadgeVariant::Success)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().success)
                                                            .size_1p5()
                                                            .rounded_full(),
                                                    )
                                                    .data("aria-hidden", true),
                                            )
                                            .child("Online"),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(
                                                Look::new()
                                                    .gap_1p5()
                                                    .tabular()
                                                    .max_sm(|look| look.hidden()),
                                            )
                                            .variant(BadgeVariant::Outline)
                                            .child(ZapIcon::new().look(Look::new().opacity(0.6)))
                                            .child(
                                                div().look(Look::new().sr_only()).child("Uptime"),
                                            )
                                            .child("99.9%"),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(
                                                Look::new()
                                                    .gap_1p5()
                                                    .tabular()
                                                    .max_sm(|look| look.hidden()),
                                            )
                                            .variant(BadgeVariant::Outline)
                                            .child(ClockIcon::new().look(Look::new().opacity(0.6)))
                                            .child(
                                                div()
                                                    .look(Look::new().sr_only())
                                                    .child("Response time"),
                                            )
                                            .child("45ms"),
                                    ),
                            )
                            .child(
                                SwitchRootPrimitive::new()
                                    .look(power_track_look())
                                    .default_checked(true)
                                    .aria_label("Server power")
                                    .child(
                                        SwitchThumbPrimitive::new()
                                            .look(power_thumb_look())
                                            .child(PowerOffIcon::new().look(off_look))
                                            .child(PowerIcon::new().look(on_look)),
                                    ),
                            ),
                    ),
            )
    }
}
