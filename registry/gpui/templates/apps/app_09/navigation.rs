use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ExchangeIcon, HistoryIcon, HomeIcon, Icon, QrCodeIcon, SendIcon, SettingsIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;

use super::data::WALLET_NAME;
use super::model::{PAGES, Page, Wallet};

fn rail_item_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .py_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_5())
}

fn bar_item_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_5())
}

fn icon_of(page: Page) -> Icon {
    match page {
        Page::Home => HomeIcon,
        Page::Send => SendIcon,
        Page::Swap => ExchangeIcon,
        Page::Receive => QrCodeIcon,
        Page::Activity => HistoryIcon,
        Page::Settings => SettingsIcon,
    }
}

fn rail_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().primary.opacity(0.1))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn bar_look_of(is_active: bool) -> Look {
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

pub struct Rail {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(Rail);

#[allow(dead_code)]
impl Rail {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for Rail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let current = wallet.read().page;
        div()
            .look(
                Look::new()
                    .hidden()
                    .w_20()
                    .flex_shrink_0()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .p_2()
                    .at_container(px(768.0), |look| look.flex()),
            )
            .role(Role::Navigation)
            .aria_label("Pages")
            .child(
                CompanyMark::new()
                    .look(
                        Look::new()
                            .mt_1()
                            .mb_4()
                            .size_8()
                            .rounded(theme().radius_lg),
                    )
                    .seed(WALLET_NAME),
            )
            .children(PAGES.into_iter().map(|page| {
                html::button()
                    .key(page.label())
                    .look(cn([rail_item_look(), rail_look_of(page == current)]))
                    .when_some(current_of(page == current), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let page = page.clone();
                        let wallet = wallet.clone();
                        move |_| wallet.write().go_to(page)
                    })
                    .child(icon_of(page).draw().into_any_element())
                    .child(page.label())
            }))
    }
}

pub struct BottomBar {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(BottomBar);

#[allow(dead_code)]
impl BottomBar {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for BottomBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let current = wallet.read().page;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .hairline_t()
                    .border_color(theme().border)
                    .flex()
                    .flex_shrink_0()
                    .px_1()
                    .pt_1()
                    .pb_2()
                    .at_container(px(768.0), |look| look.hidden()),
            )
            .role(Role::Navigation)
            .aria_label("Pages")
            .children(PAGES.into_iter().map(|page| {
                html::button()
                    .key(page.label())
                    .look(cn([bar_item_look(), bar_look_of(page == current)]))
                    .when_some(current_of(page == current), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let page = page.clone();
                        let wallet = wallet.clone();
                        move |_| wallet.write().go_to(page)
                    })
                    .child(icon_of(page).draw().into_any_element())
                    .child(page.label())
            }))
    }
}
