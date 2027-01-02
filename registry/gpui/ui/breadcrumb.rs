#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Pressable, use_focus_handle};
use ndekoui_gpui::icons::{ChevronRightIcon, EllipsisIcon};
use ndekoui_gpui::prelude::*;

const DEFAULT_LABEL: &str = "Breadcrumb";

const CURRENT: &str = "aria-current";

fn list() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1p5()
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .text_color(theme().muted_foreground)
}

fn item() -> Look {
    Look::new().flex().items_center().gap_1p5()
}

fn link() -> Look {
    let theme = theme();
    Look::new()
        .cursor_pointer()
        .rounded(theme.radius_sm)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.text_color(theme.foreground))
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.5)))
}

fn page() -> Look {
    Look::new()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
}

fn separator() -> Look {
    Look::new()
        .text_color(theme().muted_foreground.opacity(0.7))
        .svg_look(|look| look.size_3p5())
}

fn ellipsis() -> Look {
    Look::new().flex().size_5().items_center().justify_center()
}

macro_rules! breadcrumb_parts {
    ($($name:ident as $slot:literal from $own:ident with $role:expr;)*) => {
        $(
            control! {
                $name as $slot {}
            }

            impl RenderOnce for $name {
                fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
                    let mut attributes = self.attributes;
                    attributes.set_default_role($role);
                    attributes
                        .draw(cn([$own(), self.look]))
                        .children(self.children)
                }
            }
        )*
    };
}

breadcrumb_parts! {
    BreadcrumbList as "breadcrumb-list" from list with Role::List;
    BreadcrumbItem as "breadcrumb-item" from item with Role::ListItem;
}

control! {
    Breadcrumb as "breadcrumb" {}
}

impl RenderOnce for Breadcrumb {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Navigation);
        attributes.set_default_label(Some(DEFAULT_LABEL.into()));
        attributes.draw(self.look).children(self.children)
    }
}

control! {
    BreadcrumbLink as "breadcrumb-link" {
        texts { href }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for BreadcrumbLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_link = self.href.is_some();
        let held_focus = use_focus_handle(window, cx);
        let pressable = Pressable {
            focus: self.attributes.focus_of(window, cx, &held_focus, is_link),
            is_disabled: false,
            is_focusable_when_disabled: false,
        };
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Link);
        let element = attributes.draw(cn([link(), self.look]));
        pressable
            .press(element, window, move |event, window, cx| {
                let asked = control::handle(window, cx, || {
                    if let Some(on_click) = &self.on_click {
                        on_click.call(event.clone());
                    }
                });
                if !asked.prevents_default {
                    control::follow(self.href.as_deref(), cx);
                }
            })
            .children(self.children)
    }
}

control! {
    BreadcrumbPage as "breadcrumb-page" {}
}

impl RenderOnce for BreadcrumbPage {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes
            .draw(cn([page(), self.look]))
            .data(CURRENT, true)
            .children(self.children)
    }
}

control! {
    BreadcrumbSeparator as "breadcrumb-separator" {}
}

impl RenderOnce for BreadcrumbSeparator {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut mark = self.children;
        if mark.is_empty() {
            mark.push(ChevronRightIcon::new().into_any_element());
        }
        self.attributes
            .draw(cn([separator(), self.look]))
            .children(mark)
    }
}

control! {
    BreadcrumbEllipsis as "breadcrumb-ellipsis" {}
}

impl RenderOnce for BreadcrumbEllipsis {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let dots = EllipsisIcon::new().look(Look::new().size_4());
        self.attributes
            .draw(cn([ellipsis(), self.look]))
            .child(dots)
    }
}
