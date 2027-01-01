use ndekoui_gpui::icons::CreditCardIcon;
use ndekoui_gpui::paint;
use ndekoui_gpui::payment_card::{CARD_IMAGE_HEIGHT, CARD_IMAGE_VIEW_BOX, CardType};
use ndekoui_gpui::prelude::*;

fn card_mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground.opacity(0.8))
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .items_center()
        .pr_2p5()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

pub struct CardMark {
    key: Key,
    card_type: Option<CardType>,
}

component!(CardMark);
ndekoui_gpui::default_new!(CardMark);

#[allow(dead_code)]
impl CardMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            card_type: None,
        }
    }

    pub fn card_type(mut self, card_type: CardType) -> Self {
        self.card_type = Some(card_type);
        self
    }
}

impl RenderOnce for CardMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card_type, .. } = self;

        div()
            .look(card_mark_look())
            .when_some(card_type, |parent, card| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .h(px(paint::number(CARD_IMAGE_HEIGHT)))
                                .w(px(20.0)),
                            Look::new().overflow_hidden().rounded(theme().radius_sm),
                        ]))
                        .aria_label(card.display_name())
                        .child(paint::markup(CARD_IMAGE_VIEW_BOX, card.image())),
                )
            })
            .when(card_type.is_none(), |parent| {
                parent.child(CreditCardIcon::new().look(Look::new().size_4()))
            })
    }
}
