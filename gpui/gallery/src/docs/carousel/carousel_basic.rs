use ndekoui_gpui::icons::{CalendarIcon, ChartLineIcon, Icon, LayersIcon, MessageCircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselIndicator, CarouselItem, CarouselNavigation,
};

struct Slide {
    title: &'static str,
    meta: &'static str,
    icon: Icon,
    tile: fn() -> Look,
    gem: fn() -> Look,
}

const SLIDES: [Slide; 4] = [
    Slide {
        title: "Weekly planning",
        meta: "12 tasks",
        icon: CalendarIcon,
        tile: || Look::new().bg(theme().primary.opacity(0.1)),
        gem: || Look::new().var("gem", theme().primary),
    },
    Slide {
        title: "Launch checklist",
        meta: "8 tasks",
        icon: LayersIcon,
        tile: || Look::new().bg(theme().success.opacity(0.1)),
        gem: || Look::new().var("gem", theme().success),
    },
    Slide {
        title: "Design review",
        meta: "5 tasks",
        icon: MessageCircleIcon,
        tile: || Look::new().bg(theme().warning.opacity(0.1)),
        gem: || Look::new().var("gem", theme().warning),
    },
    Slide {
        title: "Quarterly report",
        meta: "1 task",
        icon: ChartLineIcon,
        tile: || Look::new().bg(theme().info.opacity(0.1)),
        gem: || Look::new().var("gem", theme().info),
    },
];

fn glyph_of(icon: Icon) -> AnyElement {
    icon.draw().look(Look::new().size_4()).into_any_element()
}

fn item_of(slide: &Slide) -> AnyElement {
    let tile_look = cn([
        Look::new()
            .flex()
            .w_full()
            .aspect_square()
            .flex_col()
            .justify_between()
            .rounded(theme().radius_xl)
            .p_4(),
        (slide.tile)(),
    ]);
    let gem_look = cn([
        Look::new()
            .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
            .size_9()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded(theme().radius_lg),
        (slide.gem)(),
    ]);

    CarouselItem::new()
        .key(slide.title)
        .look(Look::new().p_4())
        .child(
            div()
                .look(tile_look)
                .child(div().look(gem_look).child(glyph_of(slide.icon)))
                .child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(slide.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(slide.meta),
                        ),
                ),
        )
        .into_any_element()
}

pub struct CarouselBasic {
    key: Key,
}

component!(CarouselBasic);
ndekoui_gpui::default_new!(CarouselBasic);

#[allow(dead_code)]
impl CarouselBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().w_full().max_w_80())
            .child(
                Carousel::new()
                    .child(CarouselContent::new().children(SLIDES.iter().map(item_of)))
                    .child(CarouselNavigation::new().always_show(true))
                    .child(CarouselIndicator::new()),
            )
    }
}
