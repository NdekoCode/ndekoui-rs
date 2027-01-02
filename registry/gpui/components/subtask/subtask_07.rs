use gpui::Role;
use ndekoui_gpui::icons::ArrowRightToLineIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, Target, Transition, TravelGroup, use_layout_slide,
    use_position_travel, use_presence, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use super::parts::motion_parts::RollingCount;
use super::parts::subtask_data::key_of;
use super::parts::subtask_parts::{StatusGlyph, StatusId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NoteLine {
    id: &'static str,
    text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ConvertedLine {
    line: NoteLine,
    number: u32,
}

const NOTES: [NoteLine; 4] = [
    NoteLine {
        id: "n1",
        text: "Finance wants the invoice number as the first column",
    },
    NoteLine {
        id: "n2",
        text: "Amounts keep two decimals, with a dot",
    },
    NoteLine {
        id: "n3",
        text: "Empty exports still download a header row",
    },
    NoteLine {
        id: "n4",
        text: "Name the file after the date range",
    },
];

const FIRST_NUMBER: u32 = 231;

const TRAVEL: Transition = Transition::spring(0.35, 0.0);

const INSTANT: Transition = Transition::Instant;

const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const EMPTY_NOTE_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: OPACITY_DEFAULT,
    exit_delay: 0.0,
};

fn note_row_look() -> Look {
    Look::new()
        .group("row")
        .flex()
        .min_h_9()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .pl_2p5()
        .pr_1()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn convert_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
        .group_focus_within("row", |look| look.opacity(1.0))
        .group_hover("row", |look| look.opacity(1.0))
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn empty_hint_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .mt_1p5()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_3()
        .py_2p5()
        .text_size(px(13.0))
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    TRAVEL
}

fn travel_group_of(groups: &[TravelGroup; 4], line: NoteLine) -> TravelGroup {
    let mut lines = NOTES.iter();
    let index = lines.position(|note| note.id == line.id);
    let index = index.unwrap_or_default();
    groups[index]
}

fn without_line(notes: &[NoteLine], line: NoteLine) -> Vec<NoteLine> {
    let kept = notes.iter().filter(|note| note.id != line.id);
    kept.copied().collect()
}

fn index_of_line(notes: &[NoteLine], line: NoteLine) -> Option<usize> {
    let mut lines = notes.iter();
    lines.position(|note| note.id == line.id)
}

fn notes_layout_of(notes: &[NoteLine]) -> String {
    let ids: Vec<&str> = notes.iter().map(|line| line.id).collect();
    ids.join("|")
}

fn converted_layout_of(lines: &[ConvertedLine]) -> String {
    let ids: Vec<&str> = lines
        .iter()
        .map(|converted_line| converted_line.line.id)
        .collect();
    ids.join("|")
}

struct NoteRow {
    key: Key,
    line: NoteLine,
    travel: TravelGroup,
    button_name: String,
    on_convert: EventHandler<(NoteLine, bool)>,
}

component!(NoteRow);

impl NoteRow {
    #[track_caller]
    pub fn new(line: NoteLine, travel: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            line,
            travel,
            button_name: String::new(),
            on_convert: Callback::new(|_| {}),
        }
    }

    pub fn button_name(mut self, button_name: impl Into<String>) -> Self {
        self.button_name = button_name.into();
        self
    }

    pub fn on_convert(mut self, on_convert: impl Fn((NoteLine, bool)) + 'static) -> Self {
        self.on_convert = Callback::new(on_convert);
        self
    }
}

impl RenderOnce for NoteRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            line,
            travel,
            button_name,
            on_convert,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = travel_of(should_reduce_motion());
        let moved = use_position_travel(window, cx, travel, transition);
        let label = format!("Make \"{}\" a sub-task", line.text);
        let is_pointer_press = use_hook(window, cx, || CopyValue::new(false));
        let press = {
            let is_pointer_press = is_pointer_press.clone();
            move |_| is_pointer_press.set(true)
        };
        let convert = {
            let line = line.clone();
            move |_| {
                let was_pointer_press = *is_pointer_press.peek();
                is_pointer_press.set(false);
                let is_from_keyboard = !was_pointer_press;
                on_convert.call((line, is_from_keyboard));
            }
        };
        div()
            .look(note_row_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.3))
                            .size_1()
                            .flex_shrink_0()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(line.text),
            )
            .child(
                html::button()
                    .look(convert_look())
                    .on_pointer_down(press)
                    .on_click(convert)
                    .data(button_name, true)
                    .aria_label(label)
                    .child(ArrowRightToLineIcon::new().look(Look::new().size_3p5().rotate(90.0)))
                    .child("Sub-task"),
            )
            .carried(moved)
    }
}

struct SubtaskRow {
    key: Key,
    line: ConvertedLine,
    travel: TravelGroup,
}

component!(SubtaskRow);

impl SubtaskRow {
    #[track_caller]
    pub fn new(line: ConvertedLine, travel: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            line,
            travel,
        }
    }
}

impl RenderOnce for SubtaskRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { line, travel, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = travel_of(should_reduce_motion());
        let moved = use_position_travel(window, cx, travel, transition);
        let key = key_of(line.number);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_9()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .px_2p5(),
            )
            .child(StatusGlyph::new(StatusId::Todo))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_16()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(key),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(line.line.text),
            )
            .carried(moved)
    }
}

pub struct Subtask07 {
    key: Key,
}

component!(Subtask07);
ndekoui_gpui::default_new!(Subtask07);

#[allow(dead_code)]
impl Subtask07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let notes = use_signal(window, cx, || NOTES.to_vec());
        let converted = use_signal(window, cx, Vec::<ConvertedLine>::new);
        let announcement = use_signal(window, cx, String::new);
        let focus_index = use_signal(window, cx, || None::<usize>);
        let list_id = use_id(window, cx);
        let button_list_id = list_id.clone();
        let groups: [TravelGroup; 4] = std::array::from_fn(|_| use_travel_group(window, cx));
        let notes_slide = use_layout_slide(window, cx);
        let converted_slide = use_layout_slide(window, cx);
        let reduce = should_reduce_motion();
        let transition = travel_of(reduce);
        let notes_layout = notes_layout_of(&notes.read());
        let converted_layout = converted_layout_of(&converted.read());
        notes_slide.follow(&notes_layout, &transition, reduce);
        converted_slide.follow(&converted_layout, &transition, reduce);
        let has_no_notes = notes.read().is_empty();
        let has_converted = !converted.read().is_empty();
        let converted_count = converted.read().len();
        let empty_note = use_presence(window, cx, has_no_notes, EMPTY_NOTE_FADE);
        use_effect(window, cx, {
            let focus_index = focus_index.clone();
            let notes = notes.clone();
            move || {
                let index = focus_index();
                let _ = notes.read();
                let Some(index) = index else {
                    return;
                };
                let last_index = notes.peek().len().saturating_sub(1);
                let target = index.min(last_index);
                page::focus_on(&format!("[data-note-button=\"{list_id}-{target}\"]"));
            }
        });
        let convert = {
            let announcement = announcement.clone();
            let converted = converted.clone();
            let notes = notes.clone();
            move |(line, is_from_keyboard): (NoteLine, bool)| {
                let converted_lines = converted.peek().len();
                let count = u32::try_from(converted_lines).unwrap_or_default();
                let number = FIRST_NUMBER + count;
                if is_from_keyboard {
                    let index = index_of_line(&notes.peek(), line);
                    focus_index.set(index);
                }
                let kept = without_line(&notes.peek(), line);
                notes.set(kept);
                let converted_line = ConvertedLine { line, number };
                converted.write().push(converted_line);
                let key = key_of(number);
                announcement.set(format!("{} is now sub-task {key}", line.text));
            }
        };
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Notes and sub-tasks")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_2p5()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Notes"),
            )
            .child(div().look(Look::new().mt_1p5()).role(Role::List).children(
                notes().into_iter().enumerate().map(|(index, line)| {
                    NoteRow::new(line, travel_group_of(&groups, line))
                        .key(line.id)
                        .button_name(format!("note-button={button_list_id}-{index}"))
                        .on_convert(convert)
                }),
            ))
            .when(empty_note.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2p5()
                                .py_2()
                                .text_size(px(13.0)),
                            empty_note.look(),
                        ]))
                        .child("Every note is a sub-task now")
                        .carried(empty_note),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_5()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_2p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Sub-tasks"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(RollingCount::new().value(converted_count))
                            .child(" created from notes"),
                    ),
            )
            .child(div().look(Look::new().mt_1p5()).role(Role::List).children(
                converted().into_iter().map(|converted_line| {
                    SubtaskRow::new(
                        converted_line,
                        travel_group_of(&groups, converted_line.line),
                    )
                    .key(converted_line.line.id)
                }),
            ))
            .when(!has_converted, |parent| {
                parent.child(
                    div()
                        .look(empty_hint_look())
                        .child("Turn a note into a sub-task with the button on its line"),
                )
            })
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(announcement.to_string()),
            )
    }
}
