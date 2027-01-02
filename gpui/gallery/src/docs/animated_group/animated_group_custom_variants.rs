use ndekoui_gpui::icons::{CompassIcon, FeatherIcon, Icon, MoonIcon, SunIcon};
use ndekoui_gpui::motion::Transition;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_group::{
    AnimatedGroup, AnimatedGroupLook, AnimatedGroupVariant, AnimatedGroupVariants,
};

const RISE: AnimatedGroupVariants = AnimatedGroupVariants {
    container: None,
    item: Some(AnimatedGroupVariant {
        hidden: AnimatedGroupLook {
            opacity: Some(0.0),
            y: Some(40.0),
            blur: Some(4.0),
            ..AnimatedGroupLook::NONE
        },
        visible: AnimatedGroupLook {
            opacity: Some(1.0),
            y: Some(0.0),
            blur: Some(0.0),
            ..AnimatedGroupLook::NONE
        },
        transition: Some(Transition::spring(1.2, 0.3)),
    }),
    stagger_children: Some(0.05),
};

struct Artwork {
    title: &'static str,
    meta: &'static str,
    icon: Icon,
    tile: fn() -> Look,
    gem: fn() -> Look,
}

const ARTWORKS: [Artwork; 4] = [
    Artwork {
        title: "Morning tide",
        meta: "Oil on linen",
        icon: SunIcon,
        tile: || Look::new().bg(theme().warning.opacity(0.1)),
        gem: || Look::new().var("gem", theme().warning),
    },
    Artwork {
        title: "Orchard in May",
        meta: "Gouache",
        icon: FeatherIcon,
        tile: || Look::new().bg(theme().success.opacity(0.1)),
        gem: || Look::new().var("gem", theme().success),
    },
    Artwork {
        title: "Harbour lights",
        meta: "Ink on paper",
        icon: MoonIcon,
        tile: || Look::new().bg(theme().info.opacity(0.1)),
        gem: || Look::new().var("gem", theme().info),
    },
    Artwork {
        title: "Quiet street",
        meta: "Charcoal",
        icon: CompassIcon,
        tile: || Look::new().bg(theme().foreground.opacity(0.04)),
        gem: || Look::new().var("gem", theme().muted_foreground),
    },
];

fn tile_look() -> Look {
    Look::new()
        .flex()
        .aspect_ratio(4.0 / 5.0)
        .w_full()
        .flex_col()
        .justify_between()
        .rounded(theme().radius_lg)
        .p_3()
}

fn plate_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .size_8()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn artwork_tile(artwork: &Artwork) -> AnyElement {
    let glyph = (artwork.icon)
        .draw()
        .look(Look::new().size_4())
        .into_any_element();
    div()
        .look(cn([tile_look(), (artwork.tile)()]))
        .child(div().look(cn([plate_look(), (artwork.gem)()])).child(glyph))
        .child(
            div()
                .look(Look::new().flex().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(artwork.title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(artwork.meta),
                ),
        )
        .into_any_element()
}

pub struct AnimatedGroupCustomVariants {
    key: Key,
}

component!(AnimatedGroupCustomVariants);
ndekoui_gpui::default_new!(AnimatedGroupCustomVariants);

#[allow(dead_code)]
impl AnimatedGroupCustomVariants {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedGroupCustomVariants {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let artworks: Vec<AnyElement> = ARTWORKS.iter().map(artwork_tile).collect();
        AnimatedGroup::new()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(2)
                    .gap_4()
                    .p_8()
                    .md(|look| look.grid_cols(3))
                    .lg(|look| look.grid_cols(4)),
            )
            .variants(RISE)
            .items(artworks)
    }
}
