use ndekoui_gpui::html;
use ndekoui_gpui::icons::StarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const STARS: [usize; 5] = [1, 2, 3, 4, 5];

fn star_look() -> Look {
    Look::new()
        .size_6()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .group_hover("group", |look| look.scale(1.1))
}

fn star_option_look() -> Look {
    Look::new()
        .group("group")
        .relative()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .p_0p5()
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn stars_label_of(stars: i32) -> String {
    if stars == 1 {
        return "1 star".to_string();
    }
    format!("{stars} stars")
}

fn shown_rating_of(hover_rating: i32, rating: i32) -> i32 {
    if hover_rating > 0 {
        return hover_rating;
    }
    rating
}

fn star_tone_of(star: i32, shown_rating: i32) -> Look {
    if star <= shown_rating {
        return Look::new().text_color(theme().warning);
    }
    Look::new().text_color(theme().foreground.opacity(0.15))
}

pub struct Radio16 {
    key: Key,
}

component!(Radio16);
ndekoui_gpui::default_new!(Radio16);

#[allow(dead_code)]
impl Radio16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rating = use_signal(window, cx, || 0);
        let hover_rating = use_signal(window, cx, || 0);
        let shown_rating = shown_rating_of(hover_rating(), rating());
        let clear_hover_rating = {
            let hover_rating = hover_rating.clone();
            move |_| hover_rating.set(0)
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Rate your experience"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().gap_0())
                    .on_value_change(move |value: String| {
                        if let Ok(number) = value.parse::<i32>() {
                            rating.set(number)
                        }
                    })
                    .on_mouse_leave(clear_hover_rating)
                    .children(STARS.into_iter().map(|star| {
                        let tone = star_tone_of(star as i32, shown_rating);
                        html::label()
                            .key(star)
                            .look(star_option_look())
                            .on_mouse_enter({
                                let hover_rating = hover_rating.clone();
                                let star = star.clone();
                                move |_| hover_rating.set(star as i32)
                            })
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().sr_only())
                                    .value(star.to_string()),
                            )
                            .child(StarIcon::new().look(cn([star_look(), tone])).filled())
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(stars_label_of(star as i32)),
                            )
                            .into_any_element()
                    })),
            )
    }
}
