use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ChevronDownIcon, PencilIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::page_moves::focus_on;

use super::parts::panel::{PanelCard, focus_on_mount, hint_look};

fn trigger_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .py_0p5()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
        .svg_look(|look| look.size_3().text_color(theme().muted_foreground))
}

fn line_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(2.0), Track::Fr(1.0)])
        .gap_x_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2p5()
}

#[derive(Clone)]
struct Line {
    speaker: usize,
    at: &'static str,
    confidence: u32,
    text: &'static str,
}

static LINES: [Line; 6] = [
    Line {
        speaker: 0,
        at: "0:04",
        confidence: 97,
        text: "Thanks for coming. I want to leave with one date for the spring opening.",
    },
    Line {
        speaker: 1,
        at: "0:11",
        confidence: 94,
        text: "The floor is ready on the ninth, so any day after that works for me.",
    },
    Line {
        speaker: 0,
        at: "0:19",
        confidence: 58,
        text: "The lights arrive on the eleventh, I would not promise anything before.",
    },
    Line {
        speaker: 2,
        at: "0:27",
        confidence: 91,
        text: "Then I print the invitations for the fourteenth.",
    },
    Line {
        speaker: 1,
        at: "0:33",
        confidence: 61,
        text: "Can we keep one day in hand, in case the lights are late?",
    },
    Line {
        speaker: 0,
        at: "0:40",
        confidence: 96,
        text: "Good. The fifteenth it is, and we confirm on the twelfth.",
    },
];

const SURE_FROM: u32 = 80;

type Speakers = [usize; LINES.len()];

#[derive(Clone, PartialEq)]
struct Snapshot {
    names: Vec<String>,
    speakers: Speakers,
}

fn starting_snapshot() -> Snapshot {
    let mut speakers = [0; LINES.len()];
    for (index, line) in LINES.iter().enumerate() {
        speakers[index] = line.speaker;
    }
    let names = ["Speaker 1", "Speaker 2", "Speaker 3"];
    Snapshot {
        names: names.map(String::from).to_vec(),
        speakers,
    }
}

fn renamed(snapshot: &Snapshot, speaker: usize, name: &str) -> Snapshot {
    let mut next = snapshot.clone();
    next.names[speaker] = name.to_string();
    next
}

fn reassigned(snapshot: &Snapshot, line: usize, speaker: usize) -> Snapshot {
    let mut next = snapshot.clone();
    next.speakers[line] = speaker;
    next
}

fn is_unsure(line: usize, snapshot: &Snapshot, checked: &[usize]) -> bool {
    let is_low = LINES[line].confidence < SURE_FROM;
    let is_moved = snapshot.speakers[line] != LINES[line].speaker;
    let is_checked = checked.contains(&line);
    is_low && !is_moved && !is_checked
}

fn unsure_count(snapshot: &Snapshot, checked: &[usize]) -> usize {
    let lines = 0..LINES.len();
    lines
        .filter(|line| is_unsure(*line, snapshot, checked))
        .count()
}

fn status_of(unsure: usize) -> String {
    if unsure == 0 {
        return "Every line has its speaker.".to_string();
    }
    let lines = count_of(unsure, "line", None);
    format!("{lines} to check: the voices sound alike there.")
}

fn line_count_of(snapshot: &Snapshot, speaker: usize) -> String {
    let spoken = snapshot.speakers.iter();
    let count = spoken.filter(|current| **current == speaker).count();
    count_of(count, "line", None)
}

fn line_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().warning.opacity(0.1)).transition(
            Moves::COLORS,
            200,
            Curve::Default,
        );
    }
    Look::new().transition(Moves::COLORS, 200, Curve::Default)
}

fn is_name_ready(name: &str) -> bool {
    !name.trim().is_empty()
}

fn avatar_seed_of(speaker: usize) -> String {
    format!("voice-{speaker}")
}

fn rename_id_of(base: &str, speaker: usize) -> String {
    format!("{base}-rename-{speaker}")
}

pub struct AiStudio10 {
    key: Key,
}

component!(AiStudio10);
ndekoui_gpui::default_new!(AiStudio10);

#[allow(dead_code)]
impl AiStudio10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let snapshot = use_signal(window, cx, starting_snapshot);
        let checked = use_signal(window, cx, Vec::<usize>::new);
        let editing = use_signal(window, cx, || None::<usize>);
        let draft = use_signal(window, cx, String::new);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let current = snapshot();
        let unsure = unsure_count(&current, &checked.read());

        let start_edit = {
            let draft = draft.clone();
            let editing = editing.clone();
            let snapshot = snapshot.clone();
            move |speaker: usize| {
                draft.set(snapshot.peek().names[speaker].clone());
                editing.set(Some(speaker));
            }
        };
        let stop_edit = {
            let base = base.clone();
            let editing = editing.clone();
            move |speaker: usize| {
                editing.set(None);
                focus_on(&rename_id_of(&base.peek(), speaker));
            }
        };
        let save = {
            let draft = draft.clone();
            let editing = editing.clone();
            let snapshot = snapshot.clone();
            let stop_edit = stop_edit.clone();
            move |_: FormEvent| {
                prevent_default();
                let speaker = *editing.peek();
                let Some(speaker) = speaker else {
                    return;
                };
                let name = draft.peek().trim().to_string();
                if !is_name_ready(&name) {
                    return;
                }
                let next = renamed(&snapshot.peek(), speaker, &name);
                snapshot.set(next);
                stop_edit(speaker);
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Opening day, planning call")
            .hint(status_of(unsure))
            .note("Fictional recording. Name a speaker once and every line follows.")
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .children(
                        (0..current.names.len())
                            .map(|speaker| {
                                if editing() == Some(speaker) {
                                    return control::form(
                                            save,
                                            div()
                                                .id(speaker)
                                                .look(Look::new().flex().items_center().gap_1p5())
                                                .child(
                                                    Input::new()
                                                        .look(Look::new().w(rems(9.0)))
                                                        .value(draft())
                                                        .aria_label("Name of the speaker")
                                                        .on_mounted(focus_on_mount)
                                                        .on_value_change({
                                                            let draft = draft.clone();
                                                            move |next: String| draft.set(next)
                                                        })
                                                        .on_key_down({
                                                            let stop_edit = stop_edit.clone();
                                                            move |event: KeyDownEvent| {
                                                                if html::key_of(&event) == WebKey::Escape {
                                                                    stop_edit(speaker);
                                                                }
                                                            }
                                                        }),
                                                )
                                                .child(
                                                    Button::new()
                                                        .r#type("submit")
                                                        .disabled(!is_name_ready(&draft.read()))
                                                        .child("Save name"),
                                                ),
                                        )
                                        .into_any_element();
                                }
                                Button::new()
                                    .key(speaker)
                                    .look(Look::new().max_w_full())
                                    .variant(ButtonVariant::Outline)
                                    .id(rename_id_of(&base.peek(), speaker))
                                    .aria_label(format!("Rename {}", current.names[speaker]))
                                    .on_click({
                                        let speaker = speaker.clone();
                                        let start_edit = start_edit.clone();
                                        move |_| start_edit(speaker)
                                    })
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_4())
                                            .seed(avatar_seed_of(speaker)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().truncate())
                                            .child(current.names[speaker].clone()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(line_count_of(&current, speaker)),
                                    )
                                    .child(
                                        PencilIcon::new()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).size_3(),
                                            ),
                                    )
                                    .into_any_element()
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col().gap_0p5())
                    .role(Role::List)
                    .children(
                        LINES
                            .iter()
                            .enumerate()
                            .map(|(index, line)| {
                                let speaker = current.speakers[index];
                                let is_open = is_unsure(index, &current, &checked.read());
                                div()
                                    .id(index)
                                    .look(cn([line_look(), line_look_of(is_open)]))
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().mt_0p5().size_8())
                                            .seed(avatar_seed_of(speaker)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .gap_x_2()
                                                            .gap_y_1(),
                                                    )
                                                    .child(
                                                        DropdownMenu::new()
                                                            .child(
                                                                DropdownMenuTrigger::new()
                                                                    .look(trigger_look())
                                                                    .child(current.names[speaker].clone())
                                                                    .child(ChevronDownIcon::new()),
                                                            )
                                                            .child(
                                                                DropdownMenuContent::new()
                                                                    .child(
                                                                        DropdownMenuGroup::new()
                                                                            .child(DropdownMenuLabel::new().child("Who says this"))
                                                                            .children(
                                                                                (0..current.names.len())
                                                                                    .map(|option| {
                                                                                        DropdownMenuItem::new()
                                                                                            .key(option)
                                                                                            .on_click({
                                                                                                let checked = checked.clone();
                                                                                                let index = index.clone();
                                                                                                let option = option.clone();
                                                                                                let snapshot = snapshot.clone();
                                                                                                move |_| {
                                                                                                    let next = reassigned(&snapshot.peek(), index, option);
                                                                                                    snapshot.set(next);
                                                                                                    checked.write().push(index);
                                                                                                }
                                                                                            })
                                                                                            .child(
                                                                                                Avatar::new()
                                                                                                    .look(Look::new().size_4())
                                                                                                    .seed(avatar_seed_of(option)),
                                                                                            )
                                                                                            .child(current.names[option].clone())
                                                                                    }),
                                                                            ),
                                                                    )
                                                                    .child(DropdownMenuSeparator::new())
                                                                    .child(
                                                                        DropdownMenuItem::new()
                                                                            .on_click({
                                                                                let speaker = speaker.clone();
                                                                                let start_edit = start_edit.clone();
                                                                                move |_| start_edit(speaker)
                                                                            })
                                                                            .child(PencilIcon::new())
                                                                            .child("Rename this speaker"),
                                                                    ),
                                                            ),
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
                                                            .child(line.at),
                                                    )
                                                    .when(
                                                        is_open,
                                                        |parent| {
                                                            parent
                                                                .child(
                                                                    Badge::new()
                                                                        .variant(BadgeVariant::Warning)
                                                                        .child(format!("{}% sure", line.confidence)),
                                                                )
                                                        },
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().text_size(px(13.0)).line_height(relative(1.625)),
                                                    )
                                                    .child(line.text),
                                            )
                                            .when(
                                                is_open,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            Button::new()
                                                                .look(
                                                                    Look::new()
                                                                        .h_auto()
                                                                        .max_w_full()
                                                                        .px_0()
                                                                        .pt_1()
                                                                        .text_left()
                                                                        .whitespace_normal(),
                                                                )
                                                                .size(ButtonSize::Sm)
                                                                .variant(ButtonVariant::Link)
                                                                .on_click({
                                                                    let checked = checked.clone();
                                                                    move |_| checked.write().push(index)
                                                                })
                                                                .child(format!("Yes, this is {}", current.names[speaker])),
                                                        )
                                                },
                                            ),
                                    )
                                    .into_any_element()
                            }),
                    ),
            )
            .child(
                div()
                    .look(hint_look())
                    .child(
                        "Click a name in the transcript to give the line to someone else.",
                    ),
            )
            .child(LiveRegion::new().message(status_of(unsure)))
    }
}
