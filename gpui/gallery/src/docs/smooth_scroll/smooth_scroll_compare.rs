use ndekoui_gpui::prelude::*;

use crate::components::core::smooth_scroll::SmoothScroll;
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const PARAGRAPHS: [&str; 10] = [
    "Harbor Lane started as a spreadsheet. Three volunteers kept the stall bookings for the Saturday market in one shared file, and every Friday night someone overwrote someone else.",
    "When the market grew to sixty stalls, the file stopped working. Traders called to ask whether their pitch was confirmed, and the answer was often a guess.",
    "We spent the first week watching. Léa sat at the welcome desk with a notebook and wrote down every question a trader asked before nine in the morning.",
    "Most questions were the same four: where is my pitch, can I swap with a neighbour, when do I pay, and who do I call if it rains.",
    "The new booking page answers those four questions on one screen. A trader sees the map of the street, their pitch in the brand colour and the neighbours on either side.",
    "Swapping became a request instead of a phone call. The other trader gets a message, accepts or declines, and the map updates for both of them.",
    "Payment moved to the end of the week. Kofi argued for it after noticing that most traders waited for the weather forecast before committing.",
    "The rain plan is a single switch for the organisers. When it is on, every trader gets the covered pitch assigned to them and a short note with the new time.",
    "We kept the spreadsheet as an export. The volunteers still like to print it on Saturday morning, and nothing about the new tool should take that away from them.",
    "Six weeks in, the Friday night calls have stopped. The welcome desk now hands out coffee instead of answers.",
];

pub struct SmoothScrollCompare {
    key: Key,
}

component!(SmoothScrollCompare);
ndekoui_gpui::default_new!(SmoothScrollCompare);

#[allow(dead_code)]
impl SmoothScrollCompare {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SmoothScrollCompare {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let switch_id = use_id(window, cx);
        let label_for = switch_id.clone();
        let is_smooth = use_signal(window, cx, || true);
        let paragraphs = PARAGRAPHS.into_iter().map(|paragraph| {
            div()
                .id(paragraph)
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_sm()
                        .line_height(rems(1.25)),
                )
                .child(paragraph)
                .into_any_element()
        });

        div()
            .look(Look::new().flex().w_full().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .px_6()
                            .pt_5()
                            .pb_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Use a mouse wheel over the text"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Switch::new()
                                    .id(switch_id)
                                    .checked(is_smooth())
                                    .on_checked_change(move |checked: bool| is_smooth.set(checked)),
                            )
                            .child(Label::new().r#for(label_for).child("Smooth wheel")),
                    ),
            )
            .child(
                SmoothScroll::new()
                    .look(Look::new().h(px(360.0)).px_6().pb_8())
                    .enabled(is_smooth())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(28.0))
                                    .flex_col()
                                    .gap_4()
                                    .pt_4(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child("Six weeks at Harbor Lane"),
                            )
                            .children(paragraphs),
                    ),
            )
    }
}
