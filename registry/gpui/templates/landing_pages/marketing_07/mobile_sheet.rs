use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle,
    SheetTrigger,
};

use super::brand_mark::TallypotMark;
use super::data::{BRAND, HEADER, NavLink};
use super::section_link::{scroll_to_section, section_hash_of};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .flex()
        .h_11()
        .items_center()
        .rounded(theme().radius_md)
        .px_3()
        .text_base()
        .line_height(rems(1.5))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const SHEET_EXIT_MS: u64 = 200;

pub struct MobileSheet {
    key: Key,
    links: &'static [NavLink],
}

component!(MobileSheet);

#[allow(dead_code)]
impl MobileSheet {
    #[track_caller]
    pub fn new(links: &'static [NavLink]) -> Self {
        Self {
            key: Key::here(),
            links,
        }
    }
}

impl RenderOnce for MobileSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { links, .. } = self;

        let is_open = use_signal(window, cx, || false);
        let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        let trigger_look = cn([
            trigger_variant,
            Look::new().at_container(px(768.0), |look| look.hidden()),
        ]);
        let follow_link = move |href: &'static str, _: ClickEvent| {
            is_open.set(false);
            let Some(hash) = section_hash_of(href) else {
                return;
            };
            prevent_default();
            start_timeout(move || scroll_to_section(hash), SHEET_EXIT_MS);
        };
        Sheet::new()
            .open(is_open())
            .on_open_change(move |value: bool| is_open.set(value))
            .child(
                SheetTrigger::new()
                    .look(trigger_look)
                    .aria_label("Open menu")
                    .child(MenuIcon::new()),
            )
            .child(
                SheetContent::new()
                    .side(SheetSide::Right)
                    .child(
                        SheetHeader::new()
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(TallypotMark::new())
                                    .child(BRAND.name),
                            )
                            .child(SheetDescription::new().child(BRAND.tagline)),
                    )
                    .child(
                        html::tag().role(Role::Navigation).aria_label("Main").child(
                            div()
                                .look(Look::new().flex().flex_col().gap_0p5())
                                .role(Role::List)
                                .children(links.iter().map(|link| {
                                    div().id(link.id).child(
                                        html::anchor()
                                            .look(link_look())
                                            .href(link.href)
                                            .on_click({
                                                let follow_link = follow_link.clone();
                                                move |event| follow_link(link.href, event)
                                            })
                                            .child(link.label),
                                    )
                                })),
                        ),
                    )
                    .child(
                        SheetFooter::new().child(
                            Button::new()
                                .size(ButtonSize::Lg)
                                .href(HEADER.action_href)
                                .on_click(move |event| follow_link(HEADER.action_href, event))
                                .child(HEADER.action),
                        ),
                    ),
            )
    }
}
