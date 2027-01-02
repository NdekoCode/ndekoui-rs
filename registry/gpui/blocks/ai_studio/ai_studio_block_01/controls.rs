use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::Slider;

use super::data::{MODELS, Run, Settings, cost_label_of, cost_of, temperature_label_of};
use super::panel::{enter_look, hint_look, pick_look};

fn run_look_of(is_open: bool) -> Look {
    let base = Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_0p5()
        .px_2p5()
        .py_2();
    if is_open {
        return cn([
            pick_look(),
            enter_look(),
            base,
            Look::new().bg(theme().primary.opacity(0.1)),
        ]);
    }
    cn([
        pick_look(),
        enter_look(),
        base,
        Look::new().hover(|look| look.bg(theme().foreground.opacity(0.05))),
    ])
}

fn run_line_of(run: &Run) -> String {
    let words = count_of(words_of(&run.text).len(), "word", None);
    let cost = cost_label_of(cost_of(run));
    if run.is_stopped {
        return format!("{words}, {cost}, stopped");
    }
    format!("{words}, {cost}")
}

fn run_title_of(run: &Run) -> String {
    let temperature = temperature_label_of(run.settings.temperature);
    format!(
        "Run {}, {} at {temperature}",
        run.number, run.settings.model
    )
}

pub struct Controls {
    key: Key,
    settings: Settings,
    is_locked: bool,
    on_change: EventHandler<Settings>,
}

component!(Controls);

#[allow(dead_code)]
impl Controls {
    #[track_caller]
    pub fn new(settings: Settings) -> Self {
        Self {
            key: Key::here(),
            settings,
            is_locked: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Settings) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for Controls {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            settings,
            is_locked,
            on_change,
            ..
        } = self;

        let with_model = settings.clone();
        let with_temperature = settings.clone();
        let with_length = settings.clone();
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .role(Role::Region)
            .aria_label("Settings")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Settings"),
            )
            .child(
                Select::new()
                    .value(Some(settings.model.clone()))
                    .disabled(is_locked)
                    .on_value_change({
                        let on_change = on_change.clone();
                        move |next: Option<String>| {
                            let current = with_model.clone();
                            let model = next.unwrap_or_else(|| current.model.clone());
                            on_change.call(Settings { model, ..current });
                        }
                    })
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w_full())
                            .aria_label("Model")
                            .child(SelectValue::new()),
                    )
                    .child(SelectContent::new().children(MODELS.into_iter().map(
                        |(name, price)| {
                            SelectItem::new()
                                .key(name)
                                .value(name)
                                .child(format!("{name}, ${price} per million"))
                        },
                    ))),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().text_size(px(13.0)))
                            .child(div().child("Temperature"))
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(temperature_label_of(settings.temperature)),
                            ),
                    )
                    .child(
                        Slider::new()
                            .value(vec![settings.temperature])
                            .min(0.0)
                            .max(1.5)
                            .step(0.1)
                            .disabled(is_locked)
                            .thumb_labels(vec!["Temperature".to_string()])
                            .on_value_change({
                                let on_change = on_change.clone();
                                move |next: Vec<f64>| {
                                    let temperature = next[0];
                                    on_change.call(Settings {
                                        temperature,
                                        ..with_temperature.clone()
                                    });
                                }
                            }),
                    )
                    .child(
                        div()
                            .look(hint_look())
                            .child("Above 0.9 the wording gets looser."),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().text_size(px(13.0)))
                            .child(div().child("Longest reply"))
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(format!("{} words", settings.longest)),
                            ),
                    )
                    .child(
                        Slider::new()
                            .value(vec![settings.longest as f64])
                            .min(10.0)
                            .max(60.0)
                            .step(5.0)
                            .disabled(is_locked)
                            .thumb_labels(vec!["Longest reply in words".to_string()])
                            .on_value_change(move |next: Vec<f64>| {
                                let longest = next[0] as usize;
                                on_change.call(Settings {
                                    longest,
                                    ..with_length.clone()
                                });
                            }),
                    ),
            )
    }
}

pub struct History {
    key: Key,
    runs: Vec<Run>,
    open: Option<usize>,
    on_open: EventHandler<usize>,
}

component!(History);

#[allow(dead_code)]
impl History {
    #[track_caller]
    pub fn new(runs: Vec<Run>) -> Self {
        Self {
            key: Key::here(),
            runs,
            open: None,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn open(mut self, open: usize) -> Self {
        self.open = Some(open);
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(usize) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for History {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            runs,
            open,
            on_open,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::Region)
            .aria_label("Runs")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Runs"),
            )
            .when(runs.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(hint_look())
                        .child("Each run is kept here with its settings."),
                )
            })
            .children(runs.iter().rev().cloned().map(|run| {
                html::button()
                    .key(run.number)
                    .look(run_look_of(open == Some(run.number)))
                    .aria_pressed(open == Some(run.number))
                    .on_click({
                        let on_open = on_open.clone();
                        let run = run.clone();
                        move |_| on_open.call(run.number)
                    })
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)))
                            .child(run_title_of(&run)),
                    )
                    .child(
                        div()
                            .look(cn([hint_look(), Look::new().tabular()]))
                            .child(run_line_of(&run)),
                    )
            }))
    }
}
