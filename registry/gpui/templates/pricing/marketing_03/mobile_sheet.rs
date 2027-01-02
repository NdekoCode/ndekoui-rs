use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle,
    SheetTrigger,
};

use super::brand_mark::TallyfoldMark;
use super::data::{HEADER, NavLink};
use super::section_link::{scroll_to_section, section_hash_of};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .flex()
        .h_11()
        .items_center()
        .justify_between()
        .rounded(theme().radius_md)
        .px_3()
        .text_base()
        .line_height(rems(1.5))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-current=page", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

const CLOSE_MS: u64 = 200;

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

pub struct MobileSheet {
    key: Key,
    links: &'static [NavLink],
    current_id: Option<&'static str>,
}

component!(MobileSheet);

#[allow(dead_code)]
impl MobileSheet {
    #[track_caller]
    pub fn new(links: &'static [NavLink]) -> Self {
        Self {
            key: Key::here(),
            links,
            current_id: None,
        }
    }

    pub fn current_id(mut self, current_id: Option<&'static str>) -> Self {
        self.current_id = current_id;
        self
    }
}

impl RenderOnce for MobileSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            links, current_id, ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        let trigger_look = cn([trigger_variant, Look::new().md(|look| look.hidden())]);
        let follow_link = {
            let is_open = is_open.clone();
            move |href: &'static str, _: ClickEvent| {
                let section_hash = section_hash_of(href);
                is_open.set(false);
                let Some(hash) = section_hash else {
                    return;
                };
                prevent_default();
                start_timeout(move || scroll_to_section(hash), CLOSE_MS);
            }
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
                                    .child(TallyfoldMark::new())
                                    .child("Tallyfold"),
                            )
                            .child(SheetDescription::new().child(HEADER.tagline)),
                    )
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::Navigation)
                            .aria_label("Main")
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .role(Role::List)
                                    .children(links.iter().map(|link| {
                                        div().id(link.id).child(
                                            html::anchor()
                                                .look(link_look())
                                                .href(link.href)
                                                .when_some(
                                                    current_attribute_of(
                                                        current_id == Some(link.id),
                                                    ),
                                                    |parent, text| parent.aria_current(text),
                                                )
                                                .on_click({
                                                    let follow_link = follow_link.clone();
                                                    let link = link.clone();
                                                    move |event| follow_link(link.href, event)
                                                })
                                                .child(link.label)
                                                .when(current_id == Some(link.id), |parent| {
                                                    parent.child(SelectedMark::new())
                                                }),
                                        )
                                    })),
                            ),
                    )
                    .child(
                        SheetFooter::new()
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .href("#")
                                    .child("Sign in"),
                            )
                            .child(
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
