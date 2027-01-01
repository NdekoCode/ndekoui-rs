use ndekoui_gpui::icons::{PlayIcon, StopIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::Slider;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{PanelCard, hint_look, use_steps, well_look};

const WORD_MS: u64 = 55;

const WARM_FROM: f64 = 0.7;

const START_PROMPT: &str = "Write a delivery notice for a parcel that is two days late.";

fn output_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_col()
        .gap_3()
        .p_3()
        .transition(Moves::COLORS, 200, Curve::Default)
}

#[derive(Clone)]
struct Model {
    name: &'static str,
    word_factor: usize,
    calm: &'static str,
    warm: &'static str,
}

static MODELS: [Model; 3] = [
    Model {
        name: "Alder Small",
        word_factor: 1,
        calm: "Your parcel is two days late. It now arrives on Thursday before 6 pm. You do not need to do anything.",
        warm: "Small detour, sorry. Your parcel took the scenic road and lands on Thursday before 6 pm. Put the kettle on, we have the rest.",
    },
    Model {
        name: "Alder Large",
        word_factor: 2,
        calm: "We are sorry: your parcel left our depot late and is running two days behind. The new date is Thursday, before 6 pm. If nobody is home, the driver leaves it with a neighbour and sends you a note.",
        warm: "Somewhere between our depot and your door, a parcel lost track of time. We found it. It is two days behind, a little embarrassed, and due on Thursday before 6 pm. A neighbour can sign if you are out.",
    },
    Model {
        name: "Birch Mini",
        word_factor: 1,
        calm: "Delay notice. Expected on Thursday before 6 pm. Reply MOVE to choose another day.",
        warm: "Running late, not lost. See you on Thursday before 6 pm, or reply MOVE and pick a day that suits you better.",
    },
];

fn reply_of(model: usize, temperature: f64) -> &'static str {
    let chosen = &MODELS[model];
    if temperature >= WARM_FROM {
        return chosen.warm;
    }
    chosen.calm
}

fn model_index_of(name: &str) -> usize {
    let found = MODELS.iter().position(|model| model.name == name);
    found.unwrap_or_default()
}

fn shown_words_of(model: usize, temperature: f64, limit: usize, step: usize) -> Vec<String> {
    let words = words_of(reply_of(model, temperature));
    let factor = MODELS[model].word_factor;
    let arrived = step * factor;
    let shown = arrived.min(limit);
    words.into_iter().take(shown).collect()
}

fn length_of(model: usize, temperature: f64, limit: usize) -> usize {
    let words = words_of(reply_of(model, temperature));
    words.len().min(limit)
}

fn is_cut_of(model: usize, temperature: f64, limit: usize) -> bool {
    let words = words_of(reply_of(model, temperature));
    words.len() > limit
}

fn steps_needed(models: [usize; 2], temperature: f64, limit: usize) -> usize {
    let mut most = 0;
    for model in models {
        let length = length_of(model, temperature, limit);
        let factor = MODELS[model].word_factor;
        most = most.max(length.div_ceil(factor));
    }
    most
}

fn output_look_of(is_kept: bool) -> Look {
    if is_kept {
        return cn([
            well_look(),
            output_look(),
            Look::new().bg(theme().primary.opacity(0.07)),
        ]);
    }
    cn([well_look(), output_look()])
}

fn keep_label_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "Kept";
    }
    "Keep this reply"
}

fn side_label_of(side: usize) -> &'static str {
    if side == 0 {
        return "First model";
    }
    "Second model"
}

fn status_of(is_running: bool, has_output: bool, is_cut: bool, count: usize) -> String {
    let words = count_of(count, "word", None);
    if is_running {
        return format!("Writing, {words}");
    }
    if !has_output {
        return "Not run yet".to_string();
    }
    if is_cut {
        return format!("Cut at the limit, {words}");
    }
    format!("Done, {words}")
}

struct Output {
    key: Key,
    side: usize,
    model: usize,
    text: String,
    status: String,
    can_keep: bool,
    is_kept: bool,
    on_model: EventHandler<usize>,
    on_keep: EventHandler<()>,
}

component!(Output);

impl Output {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            side: 0,
            model: 0,
            text: String::new(),
            status: String::new(),
            can_keep: false,
            is_kept: false,
            on_model: Callback::new(|_| {}),
            on_keep: Callback::new(|_| {}),
        }
    }

    pub fn side(mut self, side: usize) -> Self {
        self.side = side;
        self
    }

    pub fn model(mut self, model: usize) -> Self {
        self.model = model;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = status.into();
        self
    }

    pub fn can_keep(mut self, can_keep: bool) -> Self {
        self.can_keep = can_keep;
        self
    }

    pub fn is_kept(mut self, is_kept: bool) -> Self {
        self.is_kept = is_kept;
        self
    }

    pub fn on_model(mut self, on_model: impl Fn(usize) + 'static) -> Self {
        self.on_model = Callback::new(on_model);
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }
}

impl RenderOnce for Output {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            side,
            model,
            text,
            status,
            can_keep,
            is_kept,
            on_model,
            on_keep,
            ..
        } = self;

        let is_empty = text.is_empty();
        div()
            .look(output_look_of(is_kept))
            .child(
                Select::new()
                    .value(Some(MODELS[model].name.to_string()))
                    .on_value_change(move |next: Option<String>| {
                        let name = next.unwrap_or_default();
                        on_model.call(model_index_of(&name));
                    })
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w_full())
                            .aria_label(side_label_of(side))
                            .child(SelectValue::new()),
                    )
                    .child(SelectContent::new().children(MODELS.iter().map(|option| {
                        SelectItem::new()
                            .key(option.name)
                            .value(option.name)
                            .child(option.name)
                    }))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_h_32()
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .map(|parent| {
                        if is_empty {
                            return parent.child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("The reply appears here once you run the prompt."),
                            );
                        }
                        parent.child(text)
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_auto()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(status),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .disabled(!can_keep)
                            .aria_pressed(is_kept)
                            .on_click(move |_| on_keep.call(()))
                            .child(keep_label_of(is_kept)),
                    ),
            )
    }
}

pub struct AiStudio01 {
    key: Key,
}

component!(AiStudio01);
ndekoui_gpui::default_new!(AiStudio01);

#[allow(dead_code)]
impl AiStudio01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prompt = use_signal(window, cx, || START_PROMPT.to_string());
        let temperature = use_signal(window, cx, || 0.3);
        let limit = use_signal(window, cx, || 40_usize);
        let models = use_signal(window, cx, || [0_usize, 1_usize]);
        let step = use_signal(window, cx, || 0_usize);
        let is_running = use_signal(window, cx, || false);
        let kept = use_signal(window, cx, || None::<usize>);

        use_steps(window, cx, is_running, WORD_MS, {
            let is_running = is_running.clone();
            let limit = limit.clone();
            let models = models.clone();
            let step = step.clone();
            let temperature = temperature.clone();
            move || {
                let next = *step.peek() + 1;
                let needed = steps_needed(*models.peek(), *temperature.peek(), *limit.peek());
                step.set(next);
                if next >= needed {
                    is_running.set(false);
                }
            }
        });

        let reset = {
            let is_running = is_running.clone();
            let kept = kept.clone();
            let step = step.clone();
            move || {
                step.set(0);
                is_running.set(false);
                kept.set(None);
            }
        };
        let toggle_run = {
            let is_running = is_running.clone();
            let kept = kept.clone();
            let step = step.clone();
            move |_| {
                if *is_running.peek() {
                    is_running.set(false);
                    return;
                }
                step.set(0);
                kept.set(None);
                is_running.set(true);
            }
        };
        let has_prompt = !prompt.read().trim().is_empty();
        let has_output = step() > 0;
        let running = is_running();
        let can_keep = has_output && !running;
        let heat = temperature();
        let cap = limit();

        PanelCard::new()
            .look(Look::new().max_w(rems(56.0)))
            .title("Playground")
            .hint("One prompt, two models, the same settings.")
            .note("Simulated replies. The models are fictional.")
            .action(
                Button::new()
                    .disabled(!has_prompt)
                    .on_click(toggle_run)
                    .map(|parent| {
                        if running {
                            return parent.child(StopIcon::new()).child("Stop");
                        }
                        parent.child(PlayIcon::new()).child("Run prompt")
                    })
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_4()
                            .md(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)])),
                    )
                    .child(
                        Label::new()
                            .look(Look::new().flex_col().items_stretch().gap_1p5())
                            .child("Prompt")
                            .child(
                                Textarea::new()
                                    .look(
                                        Look::new()
                                            .min_h(rems(7.0))
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .value(prompt())
                                    .placeholder("Ask both models something")
                                    .on_value_change({
                                        let reset = reset.clone();
                                        move |text: String| {
                                            prompt.set(text);
                                            reset();
                                        }
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .justify_between()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(div().child("Temperature"))
                                            .child(
                                                div()
                                                    .look(Look::new().tabular())
                                                    .child(format!("{heat:.1}")),
                                            ),
                                    )
                                    .child(
                                        Slider::new()
                                            .value(vec![heat])
                                            .min(0.0)
                                            .max(1.0)
                                            .step(0.1)
                                            .thumb_labels(vec!["Temperature".to_string()])
                                            .on_value_change({
                                                let reset = reset.clone();
                                                move |next: Vec<f64>| {
                                                    temperature.set(next[0]);
                                                    reset();
                                                }
                                            }),
                                    )
                                    .child(div().look(hint_look()).child(
                                        "Higher values take more freedom with the wording.",
                                    )),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .justify_between()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(div().child("Longest reply"))
                                            .child(
                                                div()
                                                    .look(Look::new().tabular())
                                                    .child(count_of(cap, "word", None)),
                                            ),
                                    )
                                    .child(
                                        Slider::new()
                                            .value(vec![cap as f64])
                                            .min(10.0)
                                            .max(60.0)
                                            .step(5.0)
                                            .thumb_labels(vec![
                                                "Longest reply in words".to_string(),
                                            ])
                                            .on_value_change({
                                                let reset = reset.clone();
                                                move |next: Vec<f64>| {
                                                    limit.set(next[0] as usize);
                                                    reset();
                                                }
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2().sm(|look| look.grid_cols(2)))
                    .children((0..2).map(|side| {
                        let model = models()[side];
                        let words = shown_words_of(model, heat, cap, step());
                        let is_cut = is_cut_of(model, heat, cap);
                        let status = status_of(running, has_output, is_cut, words.len());
                        Output::new()
                            .key(side)
                            .side(side)
                            .model(model)
                            .text(words.join(" "))
                            .status(status)
                            .can_keep(can_keep)
                            .is_kept(kept() == Some(side))
                            .on_model({
                                let models = models.clone();
                                let reset = reset.clone();
                                let side = side.clone();
                                move |next: usize| {
                                    models.write()[side] = next;
                                    reset();
                                }
                            })
                            .on_keep({
                                let kept = kept.clone();
                                move |_| kept.set(Some(side))
                            })
                            .into_any_element()
                    })),
            )
    }
}
