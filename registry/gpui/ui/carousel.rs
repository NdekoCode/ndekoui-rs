#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::layer::{BareButton, bare_button};
use ndekoui_gpui::prelude::*;

pub use crate::components::core::carousel::{
    Carousel, CarouselAutoplayToggle, CarouselContent, CarouselItem, CarouselProgress,
    CarouselThumbnail, CarouselThumbnails, use_carousel,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

fn positions_of(items_count: usize, last_index: usize) -> usize {
    if items_count == 0 {
        return 0;
    }
    last_index + 1
}

ndekoui_gpui::control! { CarouselArrows as "carousel-arrows" {} }

impl RenderOnce for CarouselArrows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let can_go_previous = carousel.can_go_previous();
        let can_go_next = carousel.can_go_next();
        let previous = Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .aria_label("Previous slide")
            .disabled(!can_go_previous)
            .focusable_when_disabled(true)
            .on_click(move |_| carousel.previous())
            .child(ChevronLeftIcon::new());
        let next = Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .aria_label("Next slide")
            .disabled(!can_go_next)
            .focusable_when_disabled(true)
            .on_click(move |_| carousel.next())
            .child(ChevronRightIcon::new());
        let row = Look::new().flex().items_center().gap_1();
        self.attributes
            .draw(cn([row, self.look]))
            .child(previous)
            .child(next)
    }
}

fn dot() -> Look {
    let theme = theme();
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .group("dot")
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .px_1()
        .focus_visible(move |look| look.rounded(theme.radius_sm).ring(px(3.0), ring))
}

fn dot_mark(is_active: bool) -> Look {
    let foreground = theme().foreground;
    let mark = Look::new().size_1p5().rounded_full().transition(
        Moves::MOVE | Moves::COLORS,
        200,
        Curve::OutStrong,
    );
    if is_active {
        return mark.bg(foreground).scale(1.25);
    }
    let resting = foreground.opacity(0.2);
    let hovered = foreground.opacity(0.4);
    mark.bg(resting)
        .group_hover("dot", move |look| look.bg(hovered))
}

/// One dot, with a focus of its own.
struct CarouselDot {
    key: Key,
    position: usize,
}

component!(CarouselDot);

impl RenderOnce for CarouselDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let position = self.position;
        let is_active = carousel.index() == position;
        let mut attributes = Attributes::new("carousel-dot");
        let label = format!("Go to slide {}", position + 1);
        attributes.set_label(label.into());
        let button = BareButton {
            attributes,
            look: dot(),
            disabled: false,
            focusable_when_disabled: false,
        };
        bare_button(window, cx, button, move |_, _, _| {
            carousel.set_index(position);
        })
        .aria_selected(is_active)
        .child(div().look(dot_mark(is_active)))
    }
}

ndekoui_gpui::control! { CarouselDots as "carousel-dots" {} }

impl RenderOnce for CarouselDots {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let positions = positions_of(carousel.items_count(), carousel.last_index());
        let dots = (0..positions).map(|position| CarouselDot {
            key: Key::here().named(position),
            position,
        });
        let row = Look::new().flex().items_center();
        self.attributes.draw(cn([row, self.look])).children(dots)
    }
}

ndekoui_gpui::control! { CarouselCount as "carousel-count" {} }

impl RenderOnce for CarouselCount {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let positions = positions_of(carousel.items_count(), carousel.last_index());
        let shown = carousel.index() + 1;
        let text = SharedString::from(format!("{shown} of {positions}"));
        let count = Look::new()
            .text_size(rems(0.75))
            .line_height(relative(4.0 / 3.0))
            .tabular()
            .text_color(theme().muted_foreground);
        self.attributes
            .draw(cn([count, self.look]))
            .child(text.clone())
            .child(LiveRegion::new().message(text))
    }
}
