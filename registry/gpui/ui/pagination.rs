#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, EllipsisIcon};
use ndekoui_gpui::prelude::*;

use super::button::{Button, ButtonSize, ButtonVariant};

const DEFAULT_LABEL: &str = "Pagination";

const PREVIOUS_LABEL: &str = "Go to previous page";

const NEXT_LABEL: &str = "Go to next page";

const PREVIOUS_TEXT: &str = "Previous";

const NEXT_TEXT: &str = "Next";

fn pagination() -> Look {
    Look::new().mx_auto().flex().w_full().justify_center()
}

fn content() -> Look {
    Look::new().flex().flex_row().items_center().gap_1()
}

fn previous() -> Look {
    Look::new().gap_1().pl_2p5()
}

fn next() -> Look {
    Look::new().gap_1().pr_2p5()
}

fn ellipsis() -> Look {
    Look::new()
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .text_color(theme().muted_foreground)
}

fn variant_of(is_active: bool) -> ButtonVariant {
    if is_active {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Ghost
}

control! {
    Pagination as "pagination" {}
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Navigation);
        attributes.set_default_label(Some(DEFAULT_LABEL.into()));
        attributes
            .draw(cn([pagination(), self.look]))
            .children(self.children)
    }
}

control! {
    PaginationContent as "pagination-content" {}
}

impl RenderOnce for PaginationContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::List);
        attributes
            .draw(cn([content(), self.look]))
            .children(self.children)
    }
}

control! {
    PaginationItem as "pagination-item" {}
}

impl RenderOnce for PaginationItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::ListItem);
        attributes.draw(self.look).children(self.children)
    }
}

control! {
    PaginationLink as "pagination-link" {
        props { size: ButtonSize = ButtonSize::Icon }
        options { is_active: bool, is_disabled: bool }
        texts { href }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for PaginationLink {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let is_active = self.is_active.unwrap_or(false);
        let is_disabled = self.is_disabled.unwrap_or(false);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Link);
        Button::new()
            .attributes(attributes)
            .variant(variant_of(is_active))
            .size(self.size)
            .disabled(is_disabled)
            .data("aria-current", is_active)
            .data("active=true", is_active)
            .look(cn([Look::new().tabular(), self.look]))
            .when_some(self.href, |button, href| button.href(href))
            .when_some(self.on_click, |button, on_click| {
                button.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
    }
}

macro_rules! pagination_steps {
    ($($name:ident as $slot:literal from $own:ident says $text:ident, $label:ident;)*) => {
        $(
            control! {
                $name as $slot {
                    props { is_disabled: bool = false }
                    texts { href, label }
                    events { on_click(ClickEvent) }
                }
            }

            impl $name {
                fn link(self) -> PaginationLink {
                    let mut attributes = self.attributes;
                    attributes.set_default_label(Some($label.into()));
                    PaginationLink::new()
                        .attributes(attributes)
                        .is_disabled(self.is_disabled)
                        .size(ButtonSize::Default)
                        .look(cn([$own(), self.look]))
                        .when_some(self.href, |link, href| link.href(href))
                        .when_some(self.on_click, |link, on_click| {
                            link.on_click(move |event| on_click.call(event))
                        })
                }

                fn text(&self) -> SharedString {
                    let label = self.label.clone();
                    label.unwrap_or($text.into())
                }
            }
        )*
    };
}

pagination_steps! {
    PaginationPrevious as "pagination-previous" from previous says PREVIOUS_TEXT, PREVIOUS_LABEL;
    PaginationNext as "pagination-next" from next says NEXT_TEXT, NEXT_LABEL;
}

impl RenderOnce for PaginationPrevious {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let text = self.text();
        self.link().child(ChevronLeftIcon::new()).child(text)
    }
}

impl RenderOnce for PaginationNext {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let text = self.text();
        self.link().child(text).child(ChevronRightIcon::new())
    }
}

control! {
    PaginationEllipsis as "pagination-ellipsis" {}
}

impl RenderOnce for PaginationEllipsis {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let dots = EllipsisIcon::new().look(Look::new().size_4());
        self.attributes
            .draw(cn([ellipsis(), self.look]))
            .child(dots)
    }
}
