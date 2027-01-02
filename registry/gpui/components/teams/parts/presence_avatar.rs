use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::people::{Member, presence_meta_of};

const GLYPH_STROKE: f64 = 2.75;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PresenceSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone)]
struct Sizes {
    avatar: fn() -> Look,
    badge: fn() -> Look,
    glyph: fn() -> Look,
}

fn sizes_of(size: PresenceSize) -> Sizes {
    match size {
        PresenceSize::Sm => Sizes {
            avatar: || Look::new().size_7(),
            badge: || Look::new().size_3p5(),
            glyph: || Look::new().size_2(),
        },
        PresenceSize::Md => Sizes {
            avatar: || Look::new().size_9(),
            badge: || Look::new().size_4(),
            glyph: || Look::new().size_2p5(),
        },
        PresenceSize::Lg => Sizes {
            avatar: || Look::new().size_12(),
            badge: || Look::new().size_5(),
            glyph: || Look::new().size_3(),
        },
    }
}

pub struct PresenceAvatar {
    key: Key,
    member: Member,
    size: PresenceSize,
    look: Option<Look>,
}

component!(PresenceAvatar);

#[allow(dead_code)]
impl PresenceAvatar {
    #[track_caller]
    pub fn new(member: Member) -> Self {
        Self {
            key: Key::here(),
            member,
            size: Default::default(),
            look: None,
        }
    }

    pub fn size(mut self, size: PresenceSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PresenceAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            member, size, look, ..
        } = self;

        let presence = presence_meta_of(member.presence);
        let badge_style = Look::new().var("chip", css_color(presence.color));
        let sizes = sizes_of(size);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative().flex().flex_shrink_0(), caller_looks]);
        let badge_look = cn([
            Look::new()
                .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full(),
            (sizes.badge)(),
        ]);
        div()
            .look(looks)
            .child(Avatar::new().look((sizes.avatar)()).seed(member.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .right_neg_0p5()
                            .bottom_neg_0p5()
                            .flex()
                            .rounded_full()
                            .p_px()
                            .bg(theme().card),
                    )
                    .data("aria-hidden", true)
                    .child(
                        div().look(cn([badge_style, badge_look])).child(
                            (presence.glyph)
                                .draw()
                                .look((sizes.glyph)())
                                .stroke_width(GLYPH_STROKE as f32)
                                .into_any_element(),
                        ),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(presence.label))
    }
}
