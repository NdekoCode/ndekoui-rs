use gpui::{Empty, FocusHandle, Subscription};
use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{MenuIcon, XIcon};
use ndekoui_gpui::motion::ScrollContainer;
use ndekoui_gpui::position::use_anchor;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::button::{Button, ButtonVariant};

use super::mega_drawer::MegaDrawer;
use super::mega_menu::MegaMenu;
use super::mega_model::{HeaderActions, MegaMenuEntry, NavLink};

const SCROLLED_AFTER_PX: f64 = 50.0;

fn bar_look() -> Look {
    Look::new()
        .mx_auto()
        .mt_2()
        .max_w(rems(80.0))
        .px_6()
        .transition(
            Moves::SIZE | Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            300,
            Curve::Default,
        )
        .lg(|look| look.px_12())
}

fn scrolled_bar_look() -> Look {
    Look::new()
        .bg(theme().background.opacity(0.5))
        .ring(theme().hairline, theme().border)
        .max_w(rems(64.0))
        .rounded(theme().radius_2xl)
        .border_1()
        .border_color(transparent_black())
        .backdrop_blur(px(16.0))
        .lg(|look| look.px_5())
}

fn glass_bar_look() -> Look {
    Look::new()
        .bg(theme().background.opacity(0.85))
        .ring(theme().hairline, white().opacity(0.5))
        .mt_4()
        .max_w(rems(72.0))
        .rounded(theme().radius_2xl)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(16.0), black().opacity(0.16))
                .blur_radius(px(40.0))
                .spread_radius(px(-20.0)),
        ])
        .backdrop_blur(px(16.0))
        .lg(|look| look.px_5())
        .dark(|look| look.ring_color(white().opacity(0.1)))
}

fn drawer_look() -> Look {
    Look::new()
        .mb_6()
        .hidden()
        .w_full()
        .items_center()
        .justify_end()
        .gap_y_8()
        .border_1()
        .border_color(transparent_black())
        .lg(|look| look.mb_0().flex().w_fit().gap_6().gap_y_0())
}

fn drawer_sheet_look() -> Look {
    Look::new()
        .max_lg(|look| {
            look.bg(theme().background)
                .ring(theme().hairline, theme().border)
                .using(|look, vars| look.max_h(vars.px_or("navbar-window", vh(100.0)) + px(-112.0)))
                .overflow_y_scroll()
                .rounded(px(22.0))
                .p_6()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                    BoxShadow::new(px(0.0), px(16.0), black().opacity(0.16))
                        .blur_radius(px(40.0))
                        .spread_radius(px(-20.0)),
                ])
        })
        .dark(|look| look.max_lg(|look| look.shadow_none()))
}

fn action_look() -> Look {
    Look::new()
        .border_1()
        .border_color(transparent_black())
        .px_2p5()
        .text_sm()
        .line_height(rems(1.25))
        .max_lg(|look| look.h_11())
}

fn menu_button_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

fn look_when(is_on: bool, look: Look) -> Look {
    if is_on {
        return look;
    }
    Look::new()
}

#[track_caller]
fn use_is_scrolled(window: &mut Window, cx: &mut App, scroller: Option<ScrollContainer>) -> bool {
    let container = use_page_scroll(window, cx, scroller);
    container.scroll_top() > SCROLLED_AFTER_PX
}

/// Hears Escape while the drawer is open.
#[track_caller]
fn use_escape(window: &mut Window, cx: &mut App, is_open: bool, on_escape: Callback<()>) {
    let kept = use_hook(window, cx, || CopyValue::new(None::<Subscription>));
    use_reactive_effect(window, cx, is_open, move |is_open| {
        if !is_open {
            kept.set(None);
            return;
        }
        let on_escape = on_escape.clone();
        let hearing = page::page_keys(move |pressed| {
            let is_escape = pressed.key == WebKey::Escape;
            if is_escape {
                on_escape.call(());
            }
            false
        });
        kept.set(Some(hearing));
    });
}

pub struct MegaHeader {
    key: Key,
    logo: AnyElement,
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    actions: HeaderActions,
    glass: bool,
    scroller_ref: Option<ScrollContainer>,
}

component!(MegaHeader);

#[allow(dead_code)]
impl MegaHeader {
    #[track_caller]
    pub fn new(
        menus: &'static [MegaMenuEntry],
        links: &'static [NavLink],
        actions: HeaderActions,
    ) -> Self {
        Self {
            key: Key::here(),
            logo: Empty.into_any_element(),
            menus,
            links,
            actions,
            glass: false,
            scroller_ref: None,
        }
    }

    pub fn logo(mut self, logo: impl IntoElement) -> Self {
        self.logo = logo.into_any_element();
        self
    }

    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    pub fn scroller_ref(mut self, scroller_ref: ScrollContainer) -> Self {
        self.scroller_ref = Some(scroller_ref);
        self
    }
}

impl RenderOnce for MegaHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            logo,
            menus,
            links,
            actions,
            glass,
            scroller_ref,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let is_scrolled = use_is_scrolled(window, cx, scroller_ref);
        let menu_button = use_signal(window, cx, || None::<FocusHandle>);
        let bar = use_anchor(window, cx);
        let is_shown = is_open();

        // The focused link goes away with the drawer: the keyboard goes back to the button.
        let close_on_escape = use_callback(window, cx, move |()| {
            is_open.set(false);
            if let Some(button) = menu_button() {
                control::focus(&button);
            }
        });
        use_escape(window, cx, is_shown, close_on_escape);

        let is_glass = glass && !is_scrolled;
        let mut place = Look::new().fixed();
        if scroller_ref.is_some() {
            place = Look::new().absolute();
        }
        let frame_look = cn([
            place.top_0().left_0().z(20).w_full().px_2(),
            look_when(glass, Look::new().px_4()),
        ]);
        let own_bar_look = cn([
            bar_look(),
            look_when(is_scrolled, scrolled_bar_look()),
            look_when(is_glass, glass_bar_look()),
        ]);
        let menu_icon_look = cn([
            Look::new().size_6().transition_duration(200),
            look_when(is_shown, Look::new().scale(0.0).rotate(180.0).opacity(0.0)),
        ]);
        let close_icon_look = cn([
            Look::new()
                .absolute()
                .inset_0()
                .m_auto()
                .size_6()
                .transition_duration(200),
            look_when(
                !is_shown,
                Look::new().scale(0.0).rotate(-180.0).opacity(0.0),
            ),
        ]);
        let own_drawer_look = cn([
            drawer_look(),
            drawer_sheet_look(),
            look_when(is_shown, Look::new().block()),
        ]);
        let first_action_look = cn([
            action_look(),
            look_when(is_scrolled, Look::new().lg(|look| look.hidden())),
        ]);
        let scrolled_action_look = cn([
            action_look(),
            Look::new().hidden(),
            look_when(is_scrolled, Look::new().lg(|look| look.flex())),
        ]);

        div().look(frame_look).child(
            div()
                .look(own_bar_look)
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_6()
                                .py_3()
                                .lg(|look| look.gap_0().py_4()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .lg(|look| look.w_auto()),
                                )
                                .child(logo)
                                .child(
                                    html::button()
                                        .look(
                                            Look::new()
                                                .relative()
                                                .z(20)
                                                .m_neg_2p5()
                                                .mr_neg_4()
                                                .flex()
                                                .size_11()
                                                .cursor_pointer()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_lg)
                                                .lg(|look| look.hidden()),
                                        )
                                        .on_mounted(move |event| menu_button.set(Some(event)))
                                        .on_click({
                                            let is_open = is_open.clone();
                                            let is_shown = is_shown.clone();
                                            move |_| is_open.set(!is_shown)
                                        })
                                        .aria_label(menu_button_label_of(is_shown))
                                        .aria_expanded(is_shown)
                                        .child(
                                            MenuIcon::new().look(menu_icon_look).stroke_width(1.5),
                                        )
                                        .child(
                                            XIcon::new().look(close_icon_look).stroke_width(1.5),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().hidden().lg(|look| look.block()))
                                .child(MegaMenu::new(menus, links, bar)),
                        )
                        .child(
                            div()
                                .look(own_drawer_look)
                                .child(MegaDrawer::new(menus, links).on_follow({
                                    let is_open = is_open.clone();
                                    move |()| is_open.set(false)
                                }))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .w_full()
                                                .flex_col()
                                                .gap_y_3()
                                                .sm(|look| look.flex_row().gap_3().gap_y_0())
                                                .md(|look| look.w_fit()),
                                        )
                                        .child(
                                            Button::new()
                                                .look(first_action_look.clone())
                                                .variant(ButtonVariant::Outline)
                                                .href(actions.secondary.href)
                                                .on_click({
                                                    let is_open = is_open.clone();
                                                    move |_| is_open.set(false)
                                                })
                                                .child(actions.secondary.label),
                                        )
                                        .child(
                                            Button::new()
                                                .look(first_action_look)
                                                .href(actions.primary.href)
                                                .on_click(move |_| is_open.set(false))
                                                .child(actions.primary.label),
                                        )
                                        .child(
                                            Button::new()
                                                .look(scrolled_action_look)
                                                .href(actions.scrolled.href)
                                                .child(actions.scrolled.label),
                                        ),
                                ),
                        ),
                )
                .child(bar.probe()),
        )
    }
}
