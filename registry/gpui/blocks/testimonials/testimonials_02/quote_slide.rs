use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{QuotePart, Slide};

const NO_BREAK_SPACE: &str = "\u{a0}";

/// A part of a word, with the mark of the brand it names.
struct Fragment {
    text: String,
    brand: Option<BrandSlug>,
}

fn pieces_of(part: &QuotePart) -> Vec<Fragment> {
    match part {
        QuotePart::Brand { brand, text } => vec![Fragment {
            text: text.replace(' ', NO_BREAK_SPACE),
            brand: Some(*brand),
        }],
        QuotePart::Text(text) => {
            let pieces = text.split_inclusive(' ');
            let pieces = pieces.map(|piece| Fragment {
                text: piece.replace(' ', NO_BREAK_SPACE),
                brand: None,
            });
            pieces.collect()
        }
    }
}

/// The words of a quote. A word is what no line may break: the name of a brand is one, with the
/// comma after it.
fn words_of(slide: &Slide) -> Vec<Vec<Fragment>> {
    let mut words = vec![Vec::new()];
    for piece in slide.parts.iter().flat_map(pieces_of) {
        let is_text = piece.brand.is_none();
        let ends_word = is_text && piece.text.ends_with(NO_BREAK_SPACE);
        if let Some(word) = words.last_mut() {
            word.push(piece);
        }
        if ends_word {
            words.push(Vec::new());
        }
    }
    words
}

fn fragment_view_of(fragment: Fragment) -> impl IntoElement {
    let tile = fragment.brand.map(|brand| {
        BrandTile::new()
            .look(Look::new().mr_1p5())
            .brand(brand)
            .size(BrandTileSize::Md)
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .children(tile)
        .child(fragment.text)
}

fn word_view_of(word: Vec<Fragment>) -> impl IntoElement {
    let fragments = word.into_iter();
    div()
        .flex()
        .flex_none()
        .children(fragments.map(fragment_view_of))
}

pub struct QuoteSlide {
    key: Key,
    slide: &'static Slide,
}

component!(QuoteSlide);

#[allow(dead_code)]
impl QuoteSlide {
    #[track_caller]
    pub fn new(slide: &'static Slide) -> Self {
        Self {
            key: Key::here(),
            slide,
        }
    }
}

impl RenderOnce for QuoteSlide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { slide, .. } = self;

        let person = &slide.person;
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .flex_col()
                    .justify_between()
                    .gap_8(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::MEDIUM)
                            .at_container(px(672.0), |look| {
                                look.text_2xl().line_height(rems(2.25))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .children(words_of(slide).into_iter().map(word_view_of)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(Avatar::new().look(Look::new().size_10()).seed(person.name))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(person.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_size(px(13.0)),
                                    )
                                    .child(format!("{}, {}", person.role, person.company)),
                            ),
                    )
                    .child(
                        CompanyMark::new()
                            .seed(person.company)
                            .size(CompanyMarkSize::Lg),
                    ),
            )
    }
}
