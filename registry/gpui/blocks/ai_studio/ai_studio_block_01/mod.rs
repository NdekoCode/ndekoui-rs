pub mod controls;
pub mod data;
pub mod panel;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PlayIcon, SquareIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::textarea::Textarea;

use self::controls::{Controls, History};
use self::data::{Run, Settings, is_cut, reply_of, starting_prompts, starting_settings};
use self::panel::{hint_look, pick_look, use_steps, well_look};

const WORD_MS: u64 = 55;

fn column_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
}

fn prompt_look_of(is_open: bool) -> Look {
    let base = Look::new()
        .cursor_pointer()
        .px_2p5()
        .py_2()
        .text_size(px(13.0))
        .whitespace_nowrap()
        .disabled(|look| look.cursor_not_allowed().opacity(0.6));
    if is_open {
        return cn([
            pick_look(),
            base,
            Look::new()
                .bg(theme().primary.opacity(0.1))
                .font_weight(FontWeight::MEDIUM),
        ]);
    }
    cn([
        pick_look(),
        base,
        Look::new().hover(|look| look.bg(theme().foreground.opacity(0.05))),
    ])
}

fn output_title_of(run: Option<&Run>, is_running: bool) -> String {
    if is_running {
        return "Writing".to_string();
    }
    match run {
        Some(run) => format!("Output of run {}", run.number),
        None => "Output".to_string(),
    }
}

fn ending_of(run: &Run) -> &'static str {
    let words = run.text.split_whitespace().count();
    if run.is_stopped {
        return "You stopped this run.";
    }
    if is_cut(run.prompt, &run.settings, words) {
        return "Cut at the longest reply. Raise it to read the end.";
    }
    "The reply is complete."
}

fn run_numbered(runs: &[Run], number: Option<usize>) -> Option<Run> {
    let number = number?;
    let found = runs.iter().find(|run| run.number == number);
    found.cloned()
}

pub struct AiStudioBlock01 {
    key: Key,
}

component!(AiStudioBlock01);
ndekoui_gpui::default_new!(AiStudioBlock01);

#[allow(dead_code)]
impl AiStudioBlock01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudioBlock01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prompts = use_signal(window, cx, starting_prompts);
        let open_prompt = use_signal(window, cx, || 0_usize);
        let settings = use_signal(window, cx, starting_settings);
        let runs = use_signal(window, cx, Vec::<Run>::new);
        let open_run = use_signal(window, cx, || None::<usize>);
        let written = use_signal(window, cx, || 0_usize);
        let is_running = use_signal(window, cx, || false);
        let index = open_prompt();
        let running = is_running();
        let prompt = prompts.read()[index].clone();
        let shown_run = run_numbered(&runs.read(), open_run());
        let live_words = reply_of(index, &settings.read());
        let live_text = live_words[..written().min(live_words.len())].join(" ");
        let is_blank = prompt.input.trim().is_empty();

        let finish = {
            let is_running = is_running.clone();
            let open_prompt = open_prompt.clone();
            let open_run = open_run.clone();
            let runs = runs.clone();
            let settings = settings.clone();
            let written = written.clone();
            move |is_stopped: bool| {
                let words = reply_of(*open_prompt.peek(), &settings.peek());
                let count = (*written.peek()).min(words.len());
                let number = runs.peek().len() + 1;
                let run = Run {
                    number,
                    prompt: *open_prompt.peek(),
                    settings: settings.peek().clone(),
                    text: words[..count].join(" "),
                    is_stopped,
                };
                is_running.set(false);
                runs.write().push(run);
                open_run.set(Some(number));
            }
        };
        use_steps(window, cx, is_running, WORD_MS, {
            let finish = finish.clone();
            let open_prompt = open_prompt.clone();
            let settings = settings.clone();
            let written = written.clone();
            move || {
                let total = reply_of(*open_prompt.peek(), &settings.peek()).len();
                let next = *written.peek() + 1;
                written.set(next);
                if next >= total {
                    finish(false);
                }
            }
        });
        let start = {
            let is_running = is_running.clone();
            let open_run = open_run.clone();
            move |_| {
                written.set(0);
                open_run.set(None);
                is_running.set(true);
            }
        };
        let show_run = {
            let open_prompt = open_prompt.clone();
            let open_run = open_run.clone();
            let runs = runs.clone();
            let settings = settings.clone();
            move |number: usize| {
                let found = run_numbered(&runs.peek(), Some(number));
                let is_busy = *is_running.peek();
                let Some(run) = found.filter(|_| !is_busy) else {
                    return;
                };
                open_prompt.set(run.prompt);
                settings.set(run.settings);
                open_run.set(Some(number));
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(80.0))
                            .flex_col()
                            .gap_5()
                            .p_4()
                            .at_container(px(768.0), |look| look.p_6()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Playground"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "Write a prompt, run it, and go back to any earlier run.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(hint_look())
                                    .child("Fictional models, simulated replies."),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_4()
                                    .at_container(
                                        px(896.0),
                                        |look| {
                                            look
                                                .grid_columns(
                                                    &[Track::Rem(11.0), Track::Fr(1.0), Track::Rem(16.0)],
                                                )
                                                .items_start()
                                        },
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_neg_4()
                                            .flex()
                                            .gap_1()
                                            .overflow_x_scroll()
                                            .px_4()
                                            .at_container(
                                                px(896.0),
                                                |look| look.mx_0().flex_col().px_0(),
                                            ),
                                    )
                                    .role(Role::Navigation)
                                    .aria_label("Prompts")
                                    .children(
                                        prompts
                                            .read()
                                            .iter()
                                            .enumerate()
                                            .map(|(place, entry)| {
                                                html::button()
                                                    .key(entry.name)
                                                    .look(prompt_look_of(place == index))
                                                    .when(
                                                        place == index,
                                                        |parent| parent.aria_current("true"),
                                                    )
                                                    .disabled(running)
                                                    .on_click({
                                                        let open_prompt = open_prompt.clone();
                                                        let open_run = open_run.clone();
                                                        move |_| {
                                                            open_prompt.set(place);
                                                            open_run.set(None);
                                                        }
                                                    })
                                                    .child(entry.name)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(column_look())
                                    .role(Role::Main)
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Instructions"),
                                            )
                                            .child(
                                                Textarea::new()
                                                    .value(prompt.system.clone())
                                                    .aria_label("Instructions")
                                                    .disabled(running)
                                                    .on_value_change({
                                                        let index = index.clone();
                                                        let prompts = prompts.clone();
                                                        move |next: String| prompts.write()[index].system = next
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Message"),
                                            )
                                            .child(
                                                Textarea::new()
                                                    .look(Look::new().min_h_24())
                                                    .value(prompt.input.clone())
                                                    .aria_label("Message")
                                                    .disabled(running)
                                                    .on_value_change(move |next: String| {
                                                        prompts.write()[index].input = next;
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().justify_end())
                                            .map(|parent| {
                                                if running {
                                                    return parent
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .on_click(move |_| finish(true))
                                                                .child(SquareIcon::new())
                                                                .child("Stop"),
                                                        );
                                                }
                                                parent
                                                    .child(
                                                        Button::new()
                                                            .disabled(is_blank)
                                                            .on_click(start)
                                                            .child(PlayIcon::new())
                                                            .child("Run prompt"),
                                                    )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                cn([
                                                    well_look(),
                                                    Look::new()
                                                        .flex()
                                                        .min_h(rems(11.0))
                                                        .flex_col()
                                                        .gap_2()
                                                        .p_4(),
                                                ]),
                                            )
                                            .role(Role::Region)
                                            .aria_label("Output")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_h_7()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap_2(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .role(Role::Status)
                                                            .child(output_title_of(shown_run.as_ref(), running)),
                                                    )
                                                    .when_some(
                                                        shown_run.clone(),
                                                        |parent, run| {
                                                            parent
                                                                .child(
                                                                    CopyButton::new()
                                                                        .text(run.text.clone())
                                                                        .label("Copy the output"),
                                                                )
                                                        },
                                                    ),
                                            )
                                            .map(|parent| {
                                                if running {
                                                    return parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new().text_size(px(13.0)).line_height(relative(1.625)),
                                                                )
                                                                .child(live_text),
                                                        );
                                                }
                                                if let Some(run) = shown_run {
                                                    return parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new().text_size(px(13.0)).line_height(relative(1.625)),
                                                                )
                                                                .child(run.text.clone()),
                                                        )
                                                        .child(div().look(hint_look()).child(ending_of(&run)));
                                                }
                                                parent
                                                    .child(
                                                        div()
                                                            .look(hint_look())
                                                            .child("Run the prompt to read the reply here."),
                                                    )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                                    .role(Role::Complementary)
                                    .child(
                                        div()
                                            .look(column_look())
                                            .child(
                                                Controls::new(settings())
                                                    .is_locked(running)
                                                    .on_change(move |next: Settings| settings.set(next)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(column_look())
                                            .child(
                                                History::new(runs())
                                                    .when_some(open_run(), |parent, open| parent.open(open))
                                                    .on_open(show_run),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
