use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::mega_model::{MegaMenuEntry, NavLink, pages_of};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mx_neg_2()
        .flex()
        .min_h_11()
        .items_center()
        .rounded(theme().radius_lg)
        .px_2()
        .text_base()
        .line_height(rems(1.5))
        .transition_duration(150)
        .hover(|look| look.text_color(theme().accent_foreground))
        .focus_visible(|look| look.outline(px(2.0), theme().ring).outline_offset(px(2.0)))
}

struct DrawerLinks {
    key: Key,
    links: Vec<NavLink>,
    on_follow: EventHandler<()>,
}

component!(DrawerLinks);

impl DrawerLinks {
    #[track_caller]
    pub fn new(links: Vec<NavLink>) -> Self {
        Self {
            key: Key::here(),
            links,
            on_follow: Callback::new(|_| {}),
        }
    }

    pub fn on_follow(mut self, on_follow: impl Fn(()) + 'static) -> Self {
        self.on_follow = Callback::new(on_follow);
        self
    }
}

impl RenderOnce for DrawerLinks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            links, on_follow, ..
        } = self;

        div()
            .look(Look::new())
            .role(Role::List)
            .children(links.into_iter().map(|link| {
                div().id(link.label).child(
                    html::anchor()
                        .look(link_look())
                        .href(link.href)
                        .on_click({
                            let on_follow = on_follow.clone();
                            move |_| on_follow.call(())
                        })
                        .child(link.label),
                )
            }))
    }
}

pub struct MegaDrawer {
    key: Key,
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    on_follow: EventHandler<()>,
}

component!(MegaDrawer);

#[allow(dead_code)]
impl MegaDrawer {
    #[track_caller]
    pub fn new(menus: &'static [MegaMenuEntry], links: &'static [NavLink]) -> Self {
        Self {
            key: Key::here(),
            menus,
            links,
            on_follow: Callback::new(|_| {}),
        }
    }

    pub fn on_follow(mut self, on_follow: impl Fn(()) + 'static) -> Self {
        self.on_follow = Callback::new(on_follow);
        self
    }
}

impl RenderOnce for MegaDrawer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            menus,
            links,
            on_follow,
            ..
        } = self;

        div()
            .look(Look::new().w_full().lg(|look| look.hidden()))
            .children(menus.iter().map(|menu| {
                div()
                    .id(menu.label)
                    .look(Look::new().mb_5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(menu.label),
                    )
                    .child(DrawerLinks::new(pages_of(menu)).on_follow({
                        let on_follow = on_follow.clone();
                        move |event| on_follow.call(event)
                    }))
            }))
            .child(DrawerLinks::new(links.to_vec()).on_follow(move |event| on_follow.call(event)))
    }
}
