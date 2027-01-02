use gpui::Role;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

#[derive(Clone)]
struct Slot {
    left: &'static str,
    top: &'static str,
}

const SLOTS: &[Slot] = &[
    Slot {
        left: "50%",
        top: "50%",
    },
    Slot {
        left: "34%",
        top: "15%",
    },
    Slot {
        left: "66%",
        top: "15%",
    },
    Slot {
        left: "20%",
        top: "50%",
    },
    Slot {
        left: "80%",
        top: "50%",
    },
    Slot {
        left: "34%",
        top: "85%",
    },
    Slot {
        left: "66%",
        top: "85%",
    },
];

const FLOAT_STEP_MS: u64 = 850;

fn float_style_of(index: i32) -> Look {
    let step = u64::from(index.unsigned_abs());
    Look::new().animation_delay(step * FLOAT_STEP_MS)
}

pub struct Constellation {
    key: Key,
    label: String,
    brands: &'static [BrandSlug],
}

component!(Constellation);

#[allow(dead_code)]
impl Constellation {
    #[track_caller]
    pub fn new(brands: &'static [BrandSlug]) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            brands,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for Constellation {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, brands, .. } = self;

        let shown = &brands[..SLOTS.len().min(brands.len())];
        div()
            .look(Look::new().relative().h_40().w(rems(13.0)))
            .role(Role::List)
            .aria_label(label)
            .children((0..).zip(shown.iter().copied()).map(|(index, brand)| {
                let slot = &SLOTS[usize::try_from(index).unwrap_or_default()];
                let title = brand.brand().title;
                div()
                    .id(index)
                    .look(cn([
                        Look::new()
                            .left(css_length(slot.left))
                            .top(css_length(slot.top)),
                        Look::new()
                            .absolute()
                            .translate(relative(-0.5), relative(-0.5)),
                    ]))
                    .child(
                        div()
                            .look(cn([
                                float_style_of(index),
                                Look::new()
                                    .keycap_3d()
                                    .animate(Animation::Float)
                                    .flex()
                                    .size_9()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .motion_reduce(|look| look.animate(Animation::None)),
                            ]))
                            .child(BrandLogo::new().brand(brand).title(title)),
                    )
                    .into_any_element()
            }))
    }
}
