pub mod data;
pub mod panel;
pub mod trend;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, ChevronDownIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use self::data::{
    CASES, CHANGES, DATES, RUNS, TOPICS, broken_in, cases_in, failing_in, fixed_in, passed_in,
    rate_of,
};
use self::panel::{Meter, PanelCard, enter_look, hint_look, pick_look, well_look};
use self::trend::{Trend, percent};

const LAST_RUN: usize = RUNS - 1;

fn topic_segments() -> Vec<Segment> {
    let mut segments = vec![Segment::new("all", "All")];
    for topic in TOPICS {
        segments.push(Segment::new(topic, topic));
    }
    segments
}

fn change_line_of(run: usize, topic: &str) -> String {
    if run == 0 {
        return "Nothing to compare yet".to_string();
    }
    let difference = rate_of(run, topic) - rate_of(run - 1, topic);
    let points = difference.abs();
    if points < 0.5 {
        return "Same as the run before".to_string();
    }
    if difference > 0.0 {
        return format!("{points:.0} points above the run before");
    }
    format!("{points:.0} points below the run before")
}

fn passed_line_of(run: usize, topic: &str) -> String {
    let passed = passed_in(run, topic);
    let total = cases_in(topic);
    format!("{passed} of {total} cases passed")
}

fn run_title_of(run: usize) -> String {
    let number = run + 1;
    format!("Run {number}, {}", DATES[run])
}

fn case_names_of(cases: &[usize]) -> String {
    if cases.is_empty() {
        return "None".to_string();
    }
    let names = cases.iter().map(|index| CASES[*index].ask);
    names.collect::<Vec<&str>>().join(", ")
}

fn failing_line_of(count: usize) -> String {
    if count == 0 {
        return "Every case passes in this run.".to_string();
    }
    let cases = count_of(count, "case", None);
    format!("{cases} to look at")
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new()
            .text_color(theme().muted_foreground)
            .size_4()
            .rotate(180.0)
            .transition(Moves::MOVE, 150, Curve::Default);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .transition(Moves::MOVE, 150, Curve::Default)
}

fn failing_since(case: usize, run: usize) -> usize {
    let mut since = run;
    while since > 0 && !data::has_passed(&CASES[case], since - 1) {
        since -= 1;
    }
    since
}

fn since_line_of(case: usize, run: usize) -> String {
    let since = failing_since(case, run);
    if since == run {
        return "New in this run".to_string();
    }
    let number = since + 1;
    format!("Fails since run {number}")
}

struct FailingCase {
    key: Key,
    case: usize,
    run: usize,
    is_open: bool,
    on_toggle: EventHandler<usize>,
}

component!(FailingCase);

impl FailingCase {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            case: 0,
            run: 0,
            is_open: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn case(mut self, case: usize) -> Self {
        self.case = case;
        self
    }

    pub fn run(mut self, run: usize) -> Self {
        self.run = run;
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(usize) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FailingCase {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            case,
            run,
            is_open,
            on_toggle,
            ..
        } = self;

        let entry = &CASES[case];
        div()
            .look(cn([well_look(), enter_look()]))
            .child(
                html::button()
                    .look(cn([
                        pick_look(),
                        Look::new()
                            .flex()
                            .w_full()
                            .cursor_pointer()
                            .items_center()
                            .gap_3()
                            .px_3()
                            .py_2p5(),
                    ]))
                    .aria_expanded(is_open)
                    .on_click({
                        let case = case.clone();
                        move |_| on_toggle.call(case)
                    })
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(entry.ask),
                            )
                            .child(
                                div()
                                    .look(cn([hint_look(), Look::new().block()]))
                                    .child(format!(
                                        "{}. {}",
                                        entry.topic,
                                        since_line_of(case, run)
                                    )),
                            ),
                    )
                    .child(ChevronDownIcon::new().look(chevron_look_of(is_open))),
            )
            .when(is_open, |parent| {
                parent.child(
                    div()
                        .look(cn([
                            enter_look(),
                            Look::new()
                                .grid()
                                .gap_3()
                                .px_3()
                                .pb_3()
                                .text_size(px(13.0))
                                .at_container(px(672.0), |look| look.grid_cols(2)),
                        ]))
                        .child(
                            div()
                                .child(div().look(hint_look()).child("Expected"))
                                .child(div().child(entry.expected)),
                        )
                        .child(
                            div()
                                .child(div().look(hint_look()).child("Got"))
                                .child(div().child(entry.got)),
                        ),
                )
            })
    }
}

pub struct AiStudioBlock02 {
    key: Key,
}

component!(AiStudioBlock02);
ndekoui_gpui::default_new!(AiStudioBlock02);

#[allow(dead_code)]
impl AiStudioBlock02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudioBlock02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let topic = use_signal(window, cx, || "all".to_string());
        let run = use_signal(window, cx, || LAST_RUN);
        let open_case = use_signal(window, cx, || None::<usize>);
        let current = run();
        let name = topic();
        let failing = failing_in(current, &name);
        let fixed = fixed_in(current, &name);
        let broken = broken_in(current, &name);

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
                            .max_w(rems(72.0))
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
                                            .child("Shop assistant, evaluation"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "Twelve questions, asked again after each change.",
                                            ),
                                    ),
                            )
                            .child(
                                Segments::new()
                                    .value(name.clone())
                                    .segments(topic_segments())
                                    .label("Topic")
                                    .on_value_change(move |next: String| topic.set(next)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_4().at_container(px(896.0), |look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
                                    .items_start()
                            }))
                            .child(
                                PanelCard::new()
                                    .title("Cases passed, run after run")
                                    .hint("Choose a run to read it.")
                                    .child(Trend::new().topic(name.clone()).open(current).on_open(
                                        {
                                            let run = run.clone();
                                            move |next: usize| run.set(next)
                                        },
                                    )),
                            )
                            .child(
                                PanelCard::new()
                                    .title(run_title_of(current))
                                    .hint(CHANGES[current])
                                    .child(
                                        div()
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_3xl()
                                                            .line_height(rems(2.25))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .tabular(),
                                                    )
                                                    .child(percent(rate_of(current, &name))),
                                            )
                                            .child(
                                                div()
                                                    .look(hint_look())
                                                    .child(change_line_of(current, &name)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .child(
                                                Meter::new()
                                                    .value(rate_of(current, &name))
                                                    .label("Cases passed"),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([hint_look(), Look::new().tabular()]))
                                                    .child(passed_line_of(current, &name)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_3()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                div()
                                                    .child(
                                                        div().look(Look::new().mb_1()).child(
                                                            Badge::new()
                                                                .variant(BadgeVariant::Success)
                                                                .child("Fixed"),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new())
                                                            .child(case_names_of(&fixed)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .child(
                                                        div().look(Look::new().mb_1()).child(
                                                            Badge::new()
                                                                .variant(BadgeVariant::Destructive)
                                                                .child("Broken"),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new())
                                                            .child(case_names_of(&broken)),
                                                    ),
                                            ),
                                    )
                                    .when(current != LAST_RUN, |parent| {
                                        parent.child(
                                            Button::new()
                                                .look(Look::new().self_start())
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| run.set(LAST_RUN))
                                                .child("Go to the latest run")
                                                .child(ArrowRightIcon::new()),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        PanelCard::new()
                            .title("Failing cases")
                            .hint(failing_line_of(failing.len()))
                            .note("Illustrative results for a fictional shop.")
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .role(Role::List)
                                    .children(failing.iter().copied().map(|case| {
                                        FailingCase::new()
                                            .key(case)
                                            .case(case)
                                            .run(current)
                                            .is_open(open_case() == Some(case))
                                            .on_toggle({
                                                let open_case = open_case.clone();
                                                move |picked: usize| {
                                                    let is_same = open_case() == Some(picked);
                                                    let next = (!is_same).then_some(picked);
                                                    open_case.set(next);
                                                }
                                            })
                                    })),
                            ),
                    ),
            )
    }
}
