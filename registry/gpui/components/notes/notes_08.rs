use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{HistoryIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::switch::Switch;

use super::parts::library::{card_look, enter_look};
use super::parts::word_diff::{Change, DiffWord, count_of_change, diff_of};

fn shell_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .max_w(rems(48.0))
        .overflow_hidden()
        .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(16.0)]))
}

fn version_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
}

#[derive(Clone, Debug, PartialEq)]
struct Version {
    id: u32,
    author: &'static str,
    at: &'static str,
    note: String,
    text: &'static str,
}

fn version_of(
    id: u32,
    author: &'static str,
    at: &'static str,
    note: &str,
    text: &'static str,
) -> Version {
    Version {
        id,
        author,
        at,
        note: note.to_string(),
        text,
    }
}

fn first_versions() -> Vec<Version> {
    vec![
        version_of(
            4,
            "Mira Solberg",
            "Today, 11:20",
            "Moved the start time",
            "Doors open at nine and the first talk starts at ten. Lunch is served in the courtyard, with a tent in case of rain. Speakers send their slides by Thursday evening.",
        ),
        version_of(
            3,
            "Ilan Brandt",
            "Today, 09:05",
            "Added the rain plan",
            "Doors open at nine and the first talk starts at half past nine. Lunch is served in the courtyard, with a tent in case of rain. Speakers send their slides by Friday.",
        ),
        version_of(
            2,
            "Mira Solberg",
            "Yesterday, 17:48",
            "Wrote the lunch part",
            "Doors open at nine and the first talk starts at half past nine. Lunch is served in the courtyard. Speakers send their slides by Friday.",
        ),
        version_of(
            1,
            "Noor Haddad",
            "Mon 14 Dec, 10:12",
            "First draft",
            "Doors open at nine. Speakers send their slides by Friday.",
        ),
    ]
}

fn words_of(versions: &[Version], id: u32) -> Vec<DiffWord> {
    let Some(index) = versions.iter().position(|version| version.id == id) else {
        return Vec::new();
    };
    let older = versions.get(index + 1);
    let older_text = older.map_or("", |version| version.text);
    diff_of(older_text, versions[index].text)
}

fn shown_words(words: Vec<DiffWord>, shows_changes: bool) -> Vec<DiffWord> {
    if shows_changes {
        return words;
    }
    let kept = words
        .into_iter()
        .filter(|word| word.change != Change::Removed);
    kept.map(|word| DiffWord {
        change: Change::Kept,
        ..word
    })
    .collect()
}

fn restored(versions: &[Version], id: u32) -> Option<Version> {
    let source = versions.iter().find(|version| version.id == id)?;
    let newest = versions.iter().map(|version| version.id).max()?;
    Some(Version {
        id: newest + 1,
        author: "Mira Solberg",
        at: "Just now",
        note: format!("Restored from {}", source.at),
        text: source.text,
    })
}

struct Word {
    key: Key,
    word: DiffWord,
}

roots!(Word);

impl Word {
    #[track_caller]
    pub fn new(word: DiffWord) -> Self {
        Self {
            key: Key::here(),
            word,
        }
    }
}

impl RenderRoots for Word {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { word, .. } = self;

        match word.change {
            Change::Added => Roots::new()
                .child(
                    div()
                        .look(word.change.look().hugs_letters())
                        .child(word.text.clone()),
                )
                .child(" "),
            Change::Removed => Roots::new()
                .child(
                    div()
                        .look(cn([Look::new().line_through(), word.change.look()]).hugs_letters())
                        .child(word.text.clone()),
                )
                .child(" "),
            Change::Kept => Roots::new().child(format!("{} ", word.text)),
        }
    }
}

struct VersionRow {
    key: Key,
    version: Version,
    is_latest: bool,
    is_selected: bool,
    on_pick: EventHandler<u32>,
}

component!(VersionRow);

impl VersionRow {
    #[track_caller]
    pub fn new(version: Version) -> Self {
        Self {
            key: Key::here(),
            version,
            is_latest: false,
            is_selected: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_latest(mut self, is_latest: bool) -> Self {
        self.is_latest = is_latest;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(u32) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for VersionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            version,
            is_latest,
            is_selected,
            on_pick,
            ..
        } = self;

        let id = version.id;
        div().look(enter_look()).child(
            html::button()
                .look(version_look())
                .aria_pressed(is_selected)
                .on_click(move |_| on_pick.call(id))
                .child(
                    Avatar::new()
                        .look(Look::new().size_6())
                        .seed(version.author),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(Look::new().truncate().text_size(px(13.0)))
                                .child(version.note.clone()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(version.at),
                        ),
                )
                .when(is_latest, |parent| {
                    parent.child(Badge::new().variant(BadgeVariant::Success).child("Current"))
                }),
        )
    }
}

pub struct Notes08 {
    key: Key,
}

component!(Notes08);
ndekoui_gpui::default_new!(Notes08);

#[allow(dead_code)]
impl Notes08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let versions = use_signal(window, cx, first_versions);
        let selected = use_signal(window, cx, || 4_u32);
        let shows_changes = use_signal(window, cx, || true);
        let words = words_of(&versions.read(), selected());
        let added = count_of_change(&words, Change::Added);
        let removed = count_of_change(&words, Change::Removed);
        let latest = versions.read().first().map(|version| version.id);
        let is_latest = latest == Some(selected());
        let author = versions
            .read()
            .iter()
            .find(|version| version.id == selected())
            .map(|version| version.author)
            .unwrap_or_default();
        let shown = shown_words(words, shows_changes());
        let restore = {
            let selected = selected.clone();
            let versions = versions.clone();
            move |_| {
                let Some(version) = restored(&versions.peek(), *selected.peek()) else {
                    return;
                };
                let new_id = version.id;
                let previous_id = *selected.peek();
                versions.write().insert(0, version);
                selected.set(new_id);
                let undo = {
                    let selected = selected.clone();
                    let versions = versions.clone();
                    move |_: &ClickEvent| {
                        let versions = versions;
                        let selected = selected;
                        versions.write().retain(|version| version.id != new_id);
                        selected.set(previous_id);
                    }
                };
                let options = ToastOptions::new().action(ToastAction::new("Undo", undo));
                toast::success("Version restored", options);
            }
        };
        div()
            .look(cn([card_look(), shell_look()]))
            .role(Role::Region)
            .aria_label("Version history")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().p_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Open day, running order"),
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
                                    .role(Role::Status)
                                    .child(format!("{author}: {added} added, {removed} removed")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_h(rems(9.0))
                                    .text_sm()
                                    .line_height(rems(1.75)),
                            )
                            .children(shown.into_iter().enumerate().flat_map(|(index, word)| {
                                Word::new(word).key(index).roots(window, cx)
                            })),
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
                                    .gap_3(),
                            )
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .cursor_pointer()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        Switch::new()
                                            .checked(shows_changes())
                                            .on_checked_change(move |next| shows_changes.set(next)),
                                    )
                                    .child("Show changes"),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .disabled(is_latest)
                                    .on_click(restore)
                                    .child(RotateCcwIcon::new())
                                    .child("Restore this version"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.02))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_2()
                            .sm(|look| look.min_h_80()),
                    )
                    .role(Role::Complementary)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .px_2p5()
                                    .pt_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(HistoryIcon::new().look(Look::new().size_3p5()))
                            .child("Versions"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .children(versions().into_iter().map(|version| {
                                VersionRow::new(version.clone())
                                    .key(version.id.to_string())
                                    .is_latest(latest == Some(version.id))
                                    .is_selected(selected() == version.id)
                                    .on_pick({
                                        let selected = selected.clone();
                                        move |id| selected.set(id)
                                    })
                            })),
                    ),
            )
    }
}
