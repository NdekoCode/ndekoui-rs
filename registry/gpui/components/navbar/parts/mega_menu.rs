use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::navigation_menu::{
    NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList,
    NavigationMenuPopup, NavigationMenuPortal, NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuTrigger, NavigationMenuViewport, OpenChangeReason, Side, ValueCheck,
};
use ndekoui_gpui::position::Anchor;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::mega_model::{MegaMenuEntry, NavLink};
use super::mega_panel::MegaPanel;

const PATIENT_CLICK_MS: f64 = 500.0;

const MORPH_MS: u64 = 250;

fn bar_item_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_fit()
        .items_center()
        .rounded(theme().radius_md)
        .px_4()
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
}

fn trigger_look() -> Look {
    Look::new()
        .group("trigger")
        .cursor_pointer()
        .justify_center()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .focus(|look| look.text_color(theme().foreground))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn flat_link_look() -> Look {
    Look::new()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .dark(|look| look.focus(|look| look.bg(theme().foreground.opacity(0.12))))
}

fn content_look() -> Look {
    Look::new()
        .h_full()
        .w(px(1024.0).min(vw(100.0) + px(-32.0)))
        .p_2()
        .transition(Moves::OPACITY | Moves::MOVE, MORPH_MS, Curve::OutStrong)
        .starting(|look| {
            look.opacity(0.0)
                .when_data("activation-direction=left", |look| {
                    look.translate_x(rems(-2.5))
                })
                .when_data("activation-direction=right", |look| {
                    look.translate_x(rems(2.5))
                })
        })
        .ending(|look| {
            look.opacity(0.0)
                .when_data("activation-direction=left", |look| {
                    look.translate_x(rems(2.5))
                })
                .when_data("activation-direction=right", |look| {
                    look.translate_x(rems(-2.5))
                })
        })
}

fn positioner_look() -> Look {
    Look::new()
        .z(50)
        .using(|look, vars| {
            look.h(vars.px("positioner-height"))
                .w(vars.px("positioner-width"))
                .max_w(vars.px("available-width"))
        })
        .transition(Moves::SIZE, MORPH_MS, Curve::OutStrong)
        .before(|look| look.absolute())
        .when_data("instant", |look| look.no_transition())
        .when_data("side=bottom", |look| {
            look.before(|look| look.left_0().right_0().top_neg_2p5().h_2p5())
        })
}

fn popup_look() -> Look {
    Look::new()
        .surface_raised()
        .relative()
        .using(|look, vars| look.h(vars.px("popup-height")).w(vars.px("popup-width")))
        .rounded(theme().radius_2xl)
        .transition(
            Moves::OPACITY | Moves::MOVE | Moves::SIZE,
            MORPH_MS,
            Curve::OutStrong,
        )
        .ending(|look| look.scale(0.95).opacity(0.0).transition_duration(100))
        .starting(|look| look.scale(0.95).opacity(0.0))
}

#[track_caller]
fn use_click_after_switch(window: &mut Window, cx: &mut App) -> ValueCheck {
    let is_open = use_hook(window, cx, || CopyValue::new(false));
    let switched_at = use_hook(window, cx, || CopyValue::new(0.0));
    use_callback(
        window,
        cx,
        move |(value, reason): (Option<String>, OpenChangeReason)| {
            let now = now_ms();
            let since_switch = now - switched_at.cloned();
            let is_closing = value.is_none();
            let is_press = reason == OpenChangeReason::TriggerPress;
            let just_switched = since_switch < PATIENT_CLICK_MS;
            let closes_too_soon = is_closing && is_press && just_switched;
            if closes_too_soon {
                return false;
            }
            let was_open = is_open.cloned();
            let is_hover = reason == OpenChangeReason::TriggerHover;
            if was_open && is_hover {
                switched_at.set(now);
            }
            is_open.set(!is_closing);
            true
        },
    )
}

pub struct MegaMenu {
    key: Key,
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    anchor: Anchor,
}

component!(MegaMenu);

#[allow(dead_code)]
impl MegaMenu {
    #[track_caller]
    pub fn new(menus: &'static [MegaMenuEntry], links: &'static [NavLink], anchor: Anchor) -> Self {
        Self {
            key: Key::here(),
            menus,
            links,
            anchor,
        }
    }
}

impl RenderOnce for MegaMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            menus,
            links,
            anchor,
            ..
        } = self;

        let accepts_change = use_click_after_switch(window, cx);
        let own_trigger_look = cn([bar_item_look(), trigger_look()]);
        let link_look = cn([bar_item_look(), flat_link_look()]);
        NavigationMenuRoot::new()
            .accepts_change(accepts_change)
            .aria_label("Main")
            .child(
                NavigationMenuList::new()
                    .look(Look::new().flex().items_center().gap_1())
                    .children(menus.iter().map(|menu| {
                        NavigationMenuItem::new()
                            .key(menu.label)
                            .value(menu.label)
                            .child(
                                NavigationMenuTrigger::new()
                                    .look(own_trigger_look.clone())
                                    .child(menu.label)
                                    .child(
                                        ChevronDownIcon::new()
                                            .look(
                                                Look::new()
                                                    .relative()
                                                    .top_px()
                                                    .ml_1p5()
                                                    .size_3()
                                                    .opacity(0.75)
                                                    .transition(Moves::MOVE, 200, Curve::OutStrong)
                                                    .group_data("trigger", "popup-open", |look| {
                                                        look.rotate(180.0)
                                                    }),
                                            )
                                            .stroke_width(1.5),
                                    ),
                            )
                            .child(
                                NavigationMenuContent::new()
                                    .look(content_look())
                                    .child(MegaPanel::new(menu.columns)),
                            )
                    }))
                    .children(links.iter().map(|link| {
                        NavigationMenuItem::new().key(link.label).child(
                            NavigationMenuLink::new()
                                .look(link_look.clone())
                                .close_on_click(true)
                                .href(link.href)
                                .child(link.label),
                        )
                    })),
            )
            .child(
                NavigationMenuPortal::new().child(
                    NavigationMenuPositioner::new()
                        .look(positioner_look())
                        .side(Side::Bottom)
                        .side_offset(8.0)
                        .anchor(anchor)
                        .child(
                            NavigationMenuPopup::new().look(popup_look()).child(
                                NavigationMenuViewport::new()
                                    .look(Look::new().relative().size_full().overflow_hidden()),
                            ),
                        ),
                ),
            )
    }
}
