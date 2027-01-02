pub mod data;
pub mod panel;
pub mod search_test;

use gpui::{Empty, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{FileTextIcon, GlobeIcon, PlusIcon, RefreshCwIcon, Trash2Icon, UndoIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use self::data::{
    Source, State, clean_address, finished, new_source, next_id_of, problem_with, starting_sources,
    total_of,
};
use self::panel::{PanelCard, enter_look, hint_look, use_delay, well_look};
use self::search_test::SearchTest;

const READ_MS: u64 = 1_800;

fn row_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(1.25), Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .p_3()
}

fn state_label_of(state: State) -> &'static str {
    match state {
        State::Ready => "Ready",
        State::Reading => "Reading",
        State::Failed => "Asks for a password",
    }
}

fn state_variant_of(state: State) -> BadgeVariant {
    match state {
        State::Ready => BadgeVariant::Success,
        State::Reading => BadgeVariant::Info,
        State::Failed => BadgeVariant::Destructive,
    }
}

fn line_of(source: &Source) -> String {
    let passages = count_of(source.passages, "passage", None);
    format!("{}, {passages}. {}", source.kind, source.age)
}

fn summary_of(sources: &[Source]) -> String {
    let used = sources.iter().filter(|source| source.is_used).count();
    let names = count_of(used, "source", None);
    let passages = count_of(total_of(sources), "passage", None);
    format!("{names} in use, {passages}")
}

fn refresh_label_of(state: State) -> &'static str {
    if state == State::Failed {
        return "Try again";
    }
    "Read again"
}

fn spin_look_of(is_reading: bool) -> Look {
    if is_reading {
        return Look::new()
            .animate(Animation::Spin)
            .motion_reduce(|look| look.animate(Animation::None));
    }
    Look::new()
}

fn is_website(source: &Source) -> bool {
    source.kind == "Website"
}

fn with_source(sources: &[Source], id: usize, edit: impl Fn(&mut Source)) -> Vec<Source> {
    let mut next = sources.to_vec();
    for source in next.iter_mut() {
        if source.id == id {
            edit(source);
        }
    }
    next
}

struct SourceRow {
    key: Key,
    source: Source,
    on_use: EventHandler<bool>,
    on_read: EventHandler<()>,
    on_remove: EventHandler<()>,
}

component!(SourceRow);

impl SourceRow {
    #[track_caller]
    pub fn new(source: Source) -> Self {
        Self {
            key: Key::here(),
            source,
            on_use: Callback::new(|_| {}),
            on_read: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_use(mut self, on_use: impl Fn(bool) + 'static) -> Self {
        self.on_use = Callback::new(on_use);
        self
    }

    pub fn on_read(mut self, on_read: impl Fn(()) + 'static) -> Self {
        self.on_read = Callback::new(on_read);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for SourceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            source,
            on_use,
            on_read,
            on_remove,
            ..
        } = self;

        let is_reading = source.state == State::Reading;
        let is_ready = source.state == State::Ready;
        div()
            .look(cn([well_look(), enter_look(), row_look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .svg_look(|look| look.size_4()),
                    )
                    .data("aria-hidden", true)
                    .map(|parent| {
                        if is_website(&source) {
                            return parent.child(GlobeIcon::new());
                        }
                        parent.child(FileTextIcon::new())
                    }),
            )
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(source.name.clone()),
                    )
                    .child(
                        div()
                            .look(cn([hint_look(), Look::new().tabular()]))
                            .child(line_of(&source)),
                    ),
            )
            .child(
                Switch::new()
                    .checked(source.is_used)
                    .disabled(!is_ready)
                    .aria_label(format!("Use {}", source.name))
                    .on_checked_change(move |event| on_use.call(event)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .col_span(2)
                            .col_start(2)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_1(),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().mr_auto())
                            .variant(state_variant_of(source.state))
                            .child(state_label_of(source.state)),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(is_reading)
                                    .on_click(move |_| on_read.call(()))
                                    .child(RefreshCwIcon::new().look(spin_look_of(is_reading)))
                                    .child(refresh_label_of(source.state)),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::IconSm)
                                    .variant(ButtonVariant::Ghost)
                                    .aria_label(format!("Remove {}", source.name))
                                    .on_click(move |_| on_remove.call(()))
                                    .child(Trash2Icon::new()),
                            ),
                    ),
            )
    }
}

pub struct AiStudioBlock04 {
    key: Key,
}

component!(AiStudioBlock04);
ndekoui_gpui::default_new!(AiStudioBlock04);

#[allow(dead_code)]
impl AiStudioBlock04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudioBlock04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sources = use_signal(window, cx, starting_sources);
        let address = use_signal(window, cx, String::new);
        let problem = use_signal(window, cx, || None::<&'static str>);
        let removed = use_signal(window, cx, || None::<(usize, Source)>);
        let is_reading = use_signal(window, cx, || false);
        let current = sources();
        let has_problem = problem().is_some();

        use_delay(window, cx, is_reading, READ_MS, {
            let is_reading = is_reading.clone();
            let sources = sources.clone();
            move || {
                let next = sources.peek().iter().map(finished).collect::<Vec<Source>>();
                sources.set(next);
                is_reading.set(false);
            }
        });
        let add = {
            let address = address.clone();
            let is_reading = is_reading.clone();
            let problem = problem.clone();
            let removed = removed.clone();
            let sources = sources.clone();
            move |_: FormEvent| {
                prevent_default();
                let name = clean_address(&address.peek());
                let found = problem_with(&name, &sources.peek());
                problem.set(found);
                if found.is_some() {
                    return;
                }
                let after_removed = removed
                    .peek()
                    .as_ref()
                    .map_or(0, |(_, source)| source.id + 1);
                let id = next_id_of(&sources.peek()).max(after_removed);
                sources.write().insert(0, new_source(id, &name));
                address.set(String::new());
                is_reading.set(true);
            }
        };
        let bring_back = {
            let is_reading = is_reading.clone();
            let removed = removed.clone();
            let sources = sources.clone();
            move |_| {
                let last = removed.write().take();
                if let Some((place, source)) = last {
                    let place = place.min(sources.peek().len());
                    let is_unread = source.state == State::Reading;
                    sources.write().insert(place, source);
                    if is_unread {
                        is_reading.set(true);
                    }
                }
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
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_5()
                            .p_4()
                            .at_container(px(768.0), |look| look.p_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("What the assistant knows"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        "Fjord Bikes. Add a source, switch it on, then ask a question to see what it finds.",
                                    ),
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
                                                .grid_columns(&[Track::Fr(1.0), Track::Rem(22.0)])
                                                .items_start()
                                        },
                                    ),
                            )
                            .child(
                                PanelCard::new()
                                    .title("Sources")
                                    .hint(summary_of(&current))
                                    .note("Fictional sources. No address is visited.")
                                    .action(
                                        if removed.read().is_some() {
                                            Button::new()
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(bring_back)
                                                .child(UndoIcon::new())
                                                .child("Bring back the last one")
                                                .into_any_element()
                                        } else {
                                            Empty.into_any_element()
                                        },
                                    )
                                    .child(
                                        control::form(
                                            add,
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1p5())
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().gap_1p5())
                                                        .child(
                                                            Input::new()
                                                                .value(address())
                                                                .aria_label("Address of a website")
                                                                .aria_invalid(has_problem)
                                                                .placeholder("blog.fjordbikes.example")
                                                                .on_value_change({
                                                                    let problem = problem.clone();
                                                                    move |next: String| {
                                                                        address.set(next);
                                                                        problem.set(None);
                                                                    }
                                                                }),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .r#type("submit")
                                                                .variant(ButtonVariant::Outline)
                                                                .child(PlusIcon::new())
                                                                .child("Add website"),
                                                        ),
                                                )
                                                .when_some(
                                                    problem(),
                                                    |parent, problem| {
                                                        parent
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().destructive_ink)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0)),
                                                                    )
                                                                    .role(Role::Alert)
                                                                    .child(problem),
                                                            )
                                                    },
                                                ),
                                        ),
                                    )
                                    .when(
                                        current.is_empty(),
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .py_12()
                                                                .text_center()
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child(
                                                            "No source yet. The assistant only knows what you add here.",
                                                        ),
                                                )
                                        },
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .role(Role::List)
                                            .children(
                                                current
                                                    .iter()
                                                    .cloned()
                                                    .enumerate()
                                                    .map(|(place, source)| {
                                                        SourceRow::new(source.clone())
                                                            .key(source.id)
                                                            .on_use({
                                                                let source = source.clone();
                                                                let sources = sources.clone();
                                                                move |is_used: bool| {
                                                                    let next = with_source(
                                                                        &sources.peek(),
                                                                        source.id,
                                                                        |found| found.is_used = is_used,
                                                                    );
                                                                    sources.set(next);
                                                                }
                                                            })
                                                            .on_read({
                                                                let is_reading = is_reading.clone();
                                                                let sources = sources.clone();
                                                                move |_| {
                                                                    let next = with_source(
                                                                        &sources.peek(),
                                                                        source.id,
                                                                        |found| found.state = State::Reading,
                                                                    );
                                                                    sources.set(next);
                                                                    is_reading.set(true);
                                                                }
                                                            })
                                                            .on_remove({
                                                                let removed = removed.clone();
                                                                let sources = sources.clone();
                                                                move |_| {
                                                                    let gone = sources.write().remove(place);
                                                                    removed.set(Some((place, gone)));
                                                                }
                                                            })
                                                    }),
                                            ),
                                    ),
                            )
                            .child(SearchTest::new(current.clone())),
                    ),
            )
    }
}
