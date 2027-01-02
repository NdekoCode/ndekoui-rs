use std::ops::Range;

use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{Quote, QuotePart, ThemeChoice};

const NO_BREAK_SPACE: &str = "\u{a0}";

const PHRASE_SWEEP: Transition = Transition::tween(0.5, EASE_OUT_STRONG);

const TEXT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.4, 0.0, 0.2, 1.0));

#[derive(Clone, Copy, PartialEq, Eq)]
enum Emphasis {
    Even,
    Marked,
    Quiet,
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn emphasis_of(quote: &Quote, theme: ThemeChoice) -> Emphasis {
    let ThemeChoice::Theme(theme_id) = theme else {
        return Emphasis::Even;
    };
    if quote.theme == theme_id {
        return Emphasis::Marked;
    }
    Emphasis::Quiet
}

/// A piece of a word, which knows where it stands in its phrase.
struct Fragment {
    text: String,
    brand: Option<BrandSlug>,
    phrase: Option<Range<f32>>,
}

/// The words of a quote. A word is what no line may break: it can start in one part and end in
/// the next one.
fn words_of(quote: &Quote) -> Vec<Vec<Fragment>> {
    let mut words = vec![Vec::new()];
    for part in quote.parts {
        let text = part.text();
        let length = text.len() as f32;
        let mut start = 0;
        for piece in text.split_inclusive(' ') {
            let end = start + piece.len();
            let place = start as f32 / length..end as f32 / length;
            let brand = match part {
                QuotePart::Brand { brand, .. } if start == 0 => Some(*brand),
                _ => None,
            };
            let phrase = matches!(part, QuotePart::Phrase(_)).then_some(place);
            let fragment = Fragment {
                text: piece.replace(' ', NO_BREAK_SPACE),
                brand,
                phrase,
            };
            if let Some(word) = words.last_mut() {
                word.push(fragment);
            }
            if piece.ends_with(' ') {
                words.push(Vec::new());
            }
            start = end;
        }
    }
    words
}

/// How a quote is told apart from the others, on its way from one theme to the next.
#[derive(Clone, Copy)]
struct Tone {
    /// The part of the phrases that is highlighted, from their start.
    marked: f32,
    text: Hsla,
    phrase: Hsla,
}

#[track_caller]
fn use_tone(window: &mut Window, cx: &mut App, emphasis: Emphasis) -> Tone {
    let marked = f64::from(u8::from(emphasis == Emphasis::Marked));
    let quiet = f64::from(u8::from(emphasis == Emphasis::Quiet));
    let sweep = match prefers_reduced_motion(cx) {
        true => Transition::Instant,
        false => PHRASE_SWEEP,
    };
    let marked = use_moving_value(window, cx, marked, &sweep, 0.0);
    let quiet_text = use_moving_value(window, cx, quiet, &TEXT_FADE, 0.0);
    let quiet_phrase = use_moving_value(window, cx, quiet, &PHRASE_SWEEP, 0.0);
    let theme = theme();
    Tone {
        marked: marked as f32,
        text: mix(theme.muted_foreground, theme.foreground, quiet_text as f32),
        phrase: mix(
            theme.muted_foreground,
            theme.primary_ink,
            quiet_phrase as f32,
        ),
    }
}

/// The highlight runs through the phrase: each word shows its own part of it.
fn highlight_of(place: &Range<f32>, marked: f32) -> impl IntoElement {
    let length = place.end - place.start;
    let share = (marked - place.start) / length;
    let is_first = place.start == 0.0;
    let is_last = place.end >= 1.0;
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(relative(share.clamp(0.0, 1.0)))
        .when(is_first, |mark| mark.rounded_l(px(3.0)))
        .when(is_last, |mark| mark.rounded_r(px(3.0)))
        .bg(theme().primary.opacity(0.15))
}

fn fragment_view_of(fragment: Fragment, tone: Tone) -> AnyElement {
    if let Some(place) = &fragment.phrase {
        return div()
            .relative()
            .flex_none()
            .font_weight(FontWeight::MEDIUM)
            .text_color(tone.phrase)
            .child(highlight_of(place, tone.marked))
            .child(fragment.text)
            .into_any_element();
    }
    let tile = fragment.brand.map(|brand| {
        BrandTile::new()
            .look(Look::new().mr_1())
            .brand(brand)
            .size(BrandTileSize::Sm)
    });
    div()
        .flex()
        .flex_none()
        .items_center()
        .children(tile)
        .child(fragment.text)
        .into_any_element()
}

fn word_view_of(word: Vec<Fragment>, tone: Tone) -> impl IntoElement {
    let fragments = word.into_iter();
    div()
        .flex()
        .flex_none()
        .children(fragments.map(|fragment| fragment_view_of(fragment, tone)))
}

pub struct QuoteCard {
    key: Key,
    quote: &'static Quote,
    theme: ThemeChoice,
}

component!(QuoteCard);

#[allow(dead_code)]
impl QuoteCard {
    #[track_caller]
    pub fn new(quote: &'static Quote, theme: ThemeChoice) -> Self {
        Self {
            key: Key::here(),
            quote,
            theme,
        }
    }
}

impl RenderOnce for QuoteCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            quote,
            theme: choice,
            ..
        } = self;

        let emphasis = emphasis_of(quote, choice);
        let person = &quote.person;
        let tone = use_tone(window, cx, emphasis);
        let words = words_of(quote).into_iter();
        let text = Look::new()
            .flex()
            .flex_wrap()
            .text_sm()
            .line_height(rems(1.5))
            .text_color(tone.text);
        div()
            .look(card_look())
            .child(
                div()
                    .look(text)
                    .children(words.map(|word| word_view_of(word, tone))),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(Avatar::new().seed(person.name))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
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
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("{}, {}", person.role, person.company)),
                            ),
                    )
                    .child(CompanyMark::new().seed(person.company)),
            )
    }
}
