use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{PASSAGES, Source, found_for, name_of};
use super::panel::{PanelCard, enter_look, hint_look, well_look};

const TRIES: [&str; 3] = [
    "How long can I keep a bike?",
    "Are you open on Sunday?",
    "What does a day cost?",
];

fn status_of(count: usize) -> String {
    if count == 0 {
        return "Nothing found. The assistant would say that it does not know.".to_string();
    }
    let passages = count_of(count, "passage", None);
    format!("{passages}, closest first")
}

pub struct SearchTest {
    key: Key,
    sources: Vec<Source>,
}

component!(SearchTest);

#[allow(dead_code)]
impl SearchTest {
    #[track_caller]
    pub fn new(sources: Vec<Source>) -> Self {
        Self {
            key: Key::here(),
            sources,
        }
    }
}

impl RenderOnce for SearchTest {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { sources, .. } = self;

        let draft = use_signal(window, cx, || TRIES[0].to_string());
        let question = use_signal(window, cx, || TRIES[0].to_string());
        let found = found_for(&question.read(), &sources);

        PanelCard::new()
            .title("Try a question")
            .hint("Only the sources that are switched on are searched.")
            .note("Simulated search on shared words.")
            .child(control::form(
                {
                    let draft = draft.clone();
                    let question = question.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        question.set(draft());
                    }
                },
                div()
                    .look(Look::new().flex().gap_1p5())
                    .child(
                        Input::new()
                            .value(draft())
                            .aria_label("Question")
                            .placeholder("Ask as a customer would")
                            .on_value_change({
                                let draft = draft.clone();
                                move |next: String| draft.set(next)
                            }),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .size(ButtonSize::Icon)
                            .aria_label("Search the sources")
                            .child(SearchIcon::new()),
                    ),
            ))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .children(TRIES.into_iter().map(|sample| {
                        Button::new()
                            .key(sample)
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let draft = draft.clone();
                                let question = question.clone();
                                let sample = sample;
                                move |_| {
                                    draft.set(sample.to_string());
                                    question.set(sample.to_string());
                                }
                            })
                            .child(sample)
                    })),
            )
            .child(
                div()
                    .look(hint_look())
                    .role(Role::Status)
                    .child(status_of(found.len())),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .children(found.iter().copied().map(|index| {
                        div()
                            .id(index)
                            .look(cn([
                                well_look(),
                                enter_look(),
                                Look::new().flex().flex_col().gap_1().p_3(),
                            ]))
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(PASSAGES[index].text),
                            )
                            .child(div().look(hint_look()).child(format!(
                                "{}, {}",
                                name_of(PASSAGES[index].source, &sources),
                                PASSAGES[index].place
                            )))
                    })),
            )
    }
}
