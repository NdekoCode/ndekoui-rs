use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{TagIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger,
};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::library::{NOTES, Note, card_look, enter_look, in_one_paragraph};

const TAGS: [&str; 4] = ["Planning", "Research", "Farm", "Home"];

fn tag_button_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .bg(theme().card)
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.97))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
                .ring_color(theme().primary.opacity(0.3))
        })
}

fn add_tag_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.05))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_3p5())
}

#[derive(Clone, Debug, PartialEq)]
struct TaggedNote {
    note: Note,
    tags: Vec<&'static str>,
}

fn first_notes() -> Vec<TaggedNote> {
    let notes = NOTES.iter().take(6);
    notes
        .map(|note| TaggedNote {
            note: *note,
            tags: note.tags.to_vec(),
        })
        .collect()
}

fn matches(note: &TaggedNote, chosen: &[&'static str], needs_all: bool) -> bool {
    if chosen.is_empty() {
        return true;
    }
    let mut wanted = chosen.iter();
    if needs_all {
        return wanted.all(|tag| note.tags.contains(tag));
    }
    wanted.any(|tag| note.tags.contains(tag))
}

fn count_with(notes: &[TaggedNote], tag: &str) -> usize {
    let tagged = notes.iter().filter(|note| note.tags.contains(&tag));
    tagged.count()
}

fn toggle_tag(tags: &mut Vec<&'static str>, tag: &'static str) {
    if tags.contains(&tag) {
        tags.retain(|kept| *kept != tag);
        return;
    }
    tags.push(tag);
}

fn retag(notes: &mut [TaggedNote], id: &str, tag: &'static str) {
    let found = notes.iter_mut().find(|note| note.note.id == id);
    if let Some(note) = found {
        toggle_tag(&mut note.tags, tag);
    }
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("any", "Any tag"),
        Segment::new("all", "All tags"),
    ]
}

struct TagMenu {
    key: Key,
    note: TaggedNote,
    on_toggle: EventHandler<&'static str>,
}

component!(TagMenu);

impl TagMenu {
    #[track_caller]
    pub fn new(note: TaggedNote) -> Self {
        Self {
            key: Key::here(),
            note,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for TagMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            note, on_toggle, ..
        } = self;

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(add_tag_look())
                    .aria_label(format!("Change the tags of {}", note.note.title))
                    .child(TagIcon::new()),
            )
            .child(
                DropdownMenuContent::new().children(TAGS.into_iter().map(|tag| {
                    DropdownMenuCheckboxItem::new()
                        .key(tag)
                        .checked(note.tags.contains(&tag))
                        .on_checked_change({
                            let on_toggle = on_toggle.clone();
                            let tag = tag;
                            move |_| on_toggle.call(tag)
                        })
                        .child(tag)
                })),
            )
    }
}

pub struct Notes05 {
    key: Key,
}

component!(Notes05);
ndekoui_gpui::default_new!(Notes05);

#[allow(dead_code)]
impl Notes05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let notes = use_signal(window, cx, first_notes);
        let chosen = use_signal(window, cx, Vec::<&'static str>::new);
        let mode = use_signal(window, cx, || "any".to_string());
        let needs_all = mode() == "all";
        let kept: Vec<TaggedNote> = notes()
            .into_iter()
            .filter(|note| matches(note, &chosen.read(), needs_all))
            .collect();
        let has_filter = !chosen.read().is_empty();
        div()
            .look(Look::new().flex().w_full().max_w(rems(48.0)).flex_col().gap_4())
            .role(Role::Region)
            .aria_label("Notes by tag")
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .children(
                        TAGS
                            .into_iter()
                            .map(|tag| {
                                html::button()
                                    .key(tag)
                                    .look(tag_button_look())
                                    .aria_pressed(chosen.read().contains(&tag))
                                    .on_click({
                                        let chosen = chosen.clone();
                                        let tag = tag;
                                        move |_| toggle_tag(&mut chosen.write(), tag)
                                    })
                                    .child(tag)
                                    .child(
                                        div()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).tabular(),
                                            )
                                            .child(count_with(&notes.read(), tag).to_string()),
                                    )
                            }),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().ml_auto())
                            .label("How tags combine")
                            .value(mode())
                            .segments(mode_segments())
                            .on_value_change(move |next| mode.set(next)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().gap_2())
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
                            .child(count_of(kept.len(), "note", None)),
                    )
                    .when(
                        has_filter,
                        |parent| {
                            parent
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| chosen.set(Vec::new()))
                                        .child(XIcon::new())
                                        .child("Clear filters"),
                                )
                        },
                    ),
            )
            .when(
                kept.is_empty(),
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    cn([
                                        card_look(),
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_6()
                                            .py_12()
                                            .text_center()
                                            .text_size(px(13.0)),
                                    ]),
                                )
                                .child(
                                    "No note carries this mix of tags. Switch to any tag, or clear the filters.",
                                ),
                        )
                },
            )
            .child(
                div()
                    .look(Look::new().grid().gap_3().sm(|look| look.grid_cols(2)))
                    .role(Role::List)
                    .children(
                        kept
                            .into_iter()
                            .map(|note| {
                                div()
                                    .id(note.note.id)
                                    .look(
                                        cn([
                                            card_look(),
                                            enter_look(),
                                            Look::new().flex().flex_col().gap_2().p_4(),
                                        ]),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(note.note.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .line_clamp(2)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(in_one_paragraph(note.note.body)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mt_auto()
                                                    .flex()
                                                    .min_h_6()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .pt_1(),
                                            )
                                            .children(
                                                note
                                                    .tags
                                                    .iter()
                                                    .map(|tag| {
                                                        Badge::new()
                                                            .key(*tag)
                                                            .variant(BadgeVariant::Secondary)
                                                            .child(*tag)
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().ml_auto())
                                                    .child(
                                                        TagMenu::new(note.clone())
                                                            .on_toggle({
                                                                let notes = notes.clone();
                                                                move |tag| retag(&mut notes.write(), note.note.id, tag)
                                                            }),
                                                    ),
                                            ),
                                    )
                            }),
                    ),
            )
    }
}
