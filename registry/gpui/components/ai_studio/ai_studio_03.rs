use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{HistoryIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::panel::{PanelCard, enter_look, pick_look, well_look};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_2p5()
        .px_2p5()
        .py_2()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .gap_2()
        .px_3()
        .py_1()
        .font_family(MONO)
        .text_xs()
        .line_height(relative(1.625))
}

#[derive(Clone, PartialEq)]
struct Version {
    number: usize,
    author: &'static str,
    when: &'static str,
    note: String,
    text: String,
}

#[derive(Clone)]
struct Seed {
    author: &'static str,
    when: &'static str,
    note: &'static str,
    text: &'static str,
}

static SEEDS: [Seed; 4] = [
    Seed {
        author: "Ines Okafor",
        when: "3 June",
        note: "First draft",
        text: "You answer questions about our shop.\nBe polite.\nAnswer in one paragraph.",
    },
    Seed {
        author: "Tomas Lind",
        when: "9 June",
        note: "Name the refund rule",
        text: "You answer questions about our shop.\nBe polite.\nRefunds are possible for 30 days.\nAnswer in one paragraph.",
    },
    Seed {
        author: "Ines Okafor",
        when: "14 June",
        note: "Shorter replies, no guessing",
        text: "You answer questions about our shop.\nBe polite and brief.\nRefunds are possible for 30 days.\nIf you do not know, say so.\nAnswer in two sentences.",
    },
    Seed {
        author: "Priya Nair",
        when: "21 June",
        note: "Hand over billing questions",
        text: "You answer questions about our shop.\nBe polite and brief.\nRefunds are possible for 30 days.\nPass billing questions to a person.\nIf you do not know, say so.\nAnswer in two sentences.",
    },
];

fn seeded_versions() -> Vec<Version> {
    let mut versions = Vec::new();
    for (index, seed) in SEEDS.iter().enumerate() {
        versions.push(Version {
            number: index + 1,
            author: seed.author,
            when: seed.when,
            note: seed.note.to_string(),
            text: seed.text.to_string(),
        });
    }
    versions
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    Same,
    Added,
    Removed,
}

#[derive(Clone, PartialEq)]
struct DiffLine {
    change: Change,
    text: String,
}

fn common_lengths(before: &[&str], after: &[&str]) -> Vec<Vec<usize>> {
    let width = after.len() + 1;
    let height = before.len() + 1;
    let mut table = vec![vec![0; width]; height];
    for row in (0..before.len()).rev() {
        for column in (0..after.len()).rev() {
            let is_same = before[row] == after[column];
            let below = table[row + 1][column];
            let beside = table[row][column + 1];
            let mut longest = below.max(beside);
            if is_same {
                longest = table[row + 1][column + 1] + 1;
            }
            table[row][column] = longest;
        }
    }
    table
}

fn line_of(change: Change, text: &str) -> DiffLine {
    DiffLine {
        change,
        text: text.to_string(),
    }
}

fn diff_of(before: &str, after: &str) -> Vec<DiffLine> {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();
    let table = common_lengths(&old, &new);
    let mut lines = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < old.len() && column < new.len() {
        if old[row] == new[column] {
            lines.push(line_of(Change::Same, old[row]));
            row += 1;
            column += 1;
            continue;
        }
        let drops_old = table[row + 1][column] >= table[row][column + 1];
        if drops_old {
            lines.push(line_of(Change::Removed, old[row]));
            row += 1;
            continue;
        }
        lines.push(line_of(Change::Added, new[column]));
        column += 1;
    }
    for text in &old[row..] {
        lines.push(line_of(Change::Removed, text));
    }
    for text in &new[column..] {
        lines.push(line_of(Change::Added, text));
    }
    lines
}

fn diff_at(versions: &[Version], picked: usize) -> Vec<DiffLine> {
    let shown = &versions[picked - 1];
    if picked == 1 {
        return diff_of("", &shown.text);
    }
    let before = &versions[picked - 2];
    diff_of(&before.text, &shown.text)
}

fn changed_count(lines: &[DiffLine], change: Change) -> usize {
    lines.iter().filter(|line| line.change == change).count()
}

fn summary_of(lines: &[DiffLine]) -> String {
    let added = changed_count(lines, Change::Added);
    let removed = changed_count(lines, Change::Removed);
    let is_unchanged = added + removed == 0;
    if is_unchanged {
        return "Same text as the version before".to_string();
    }
    let added_label = count_of(added, "line", None);
    format!("{added_label} added, {removed} removed")
}

fn mark_of(change: Change) -> &'static str {
    match change {
        Change::Same => " ",
        Change::Added => "+",
        Change::Removed => "-",
    }
}

fn line_look_of(change: Change) -> Look {
    match change {
        Change::Same => Look::new().text_color(theme().muted_foreground),
        Change::Added => Look::new()
            .bg(theme().success.opacity(0.1))
            .text_color(theme().success_foreground),
        Change::Removed => Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink)
            .line_through(),
    }
}

fn row_look_of(is_picked: bool) -> Look {
    if is_picked {
        return cn([
            pick_look(),
            row_look(),
            Look::new()
                .bg(theme().foreground.opacity(0.06))
                .hover(|look| look.bg(theme().foreground.opacity(0.06))),
        ]);
    }
    cn([pick_look(), row_look()])
}

fn restored_from(versions: &[Version], picked: usize) -> Version {
    let source = &versions[picked - 1];
    Version {
        number: versions.len() + 1,
        author: "You",
        when: "Just now",
        note: format!("Restore version {picked}"),
        text: source.text.clone(),
    }
}

pub struct AiStudio03 {
    key: Key,
}

component!(AiStudio03);
ndekoui_gpui::default_new!(AiStudio03);

#[allow(dead_code)]
impl AiStudio03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let versions = use_signal(window, cx, seeded_versions);
        let picked = use_signal(window, cx, || SEEDS.len());
        let notice = use_signal(window, cx, String::new);
        let current = versions();
        let live = current.len();
        let shown = picked();
        let lines = diff_at(&current, shown);
        let summary = summary_of(&lines);
        let restore = {
            let notice = notice.clone();
            let picked = picked.clone();
            move |_| {
                let restored = restored_from(&versions.peek(), *picked.peek());
                let number = restored.number;
                versions.write().push(restored);
                picked.set(number);
                notice.set(format!("Version {number} is now live"));
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(48.0)))
            .title("Prompt versions")
            .hint("Each version is compared with the one before it.")
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_4()
                            .md(|look| look.grid_columns(&[Track::Rem(14.0), Track::Fr(1.0)])),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .children(current.iter().rev().map(|version| {
                                div().id(version.number).look(enter_look()).child(
                                    html::button()
                                        .look(row_look_of(version.number == shown))
                                        .aria_pressed(version.number == shown)
                                        .on_click({
                                            let number = version.number;
                                            {
                                                let picked = picked.clone();
                                                move |_| picked.set(number)
                                            }
                                        })
                                        .child(
                                            Avatar::new()
                                                .look(Look::new().size_6())
                                                .seed(version.author),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_center()
                                                                .gap_1p5()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(format!(
                                                            "Version {}",
                                                            version.number
                                                        ))
                                                        .when(version.number == live, |parent| {
                                                            parent.child(
                                                                Badge::new()
                                                                    .variant(BadgeVariant::Success)
                                                                    .child("Live"),
                                                            )
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .block()
                                                                .truncate()
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(format!(
                                                            "{}, {}",
                                                            version.when, version.note
                                                        )),
                                                ),
                                        ),
                                )
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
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
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_size(px(13.0))
                                                    .svg_look(|look| look.size_3p5()),
                                            )
                                            .child(HistoryIcon::new())
                                            .child(summary),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .disabled(shown == live)
                                            .on_click(restore)
                                            .child(RotateCcwIcon::new())
                                            .child("Restore this version"),
                                    ),
                            )
                            .child(
                                div()
                                    .id(shown)
                                    .look(cn([well_look(), Look::new().overflow_hidden().py_2()]))
                                    .role(Role::List)
                                    .children(lines.iter().enumerate().map(|(index, line)| {
                                        div()
                                            .id(index)
                                            .look(cn([line_look(), line_look_of(line.change)]))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .w_2()
                                                            .flex_shrink_0()
                                                            .select_none(),
                                                    )
                                                    .data("aria-hidden", true)
                                                    .child(mark_of(line.change)),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0())
                                                    .child(line.text.clone()),
                                            )
                                    })),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(notice()))
    }
}
