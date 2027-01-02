use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    FolderIcon, FolderPlusIcon, HashIcon, NoteEditIcon, StickyNoteIcon, TrashIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::{Caret, focus_later, hold_typing};
use super::model::View;
use super::store::{Store, act};

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| {
            look.size_4()
                .flex_shrink_0()
                .text_color(theme().muted_foreground)
        })
}

fn tag_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_0p5()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .svg_look(|look| look.size_3().flex_shrink_0())
}

const FOLDERS_OPENER: &str = "[data-sheet-open=\"folders\"]";

const NAMING_OPENER: &str = "[aria-label=\"New folder\"]:not([inert] *)";

fn row_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn tag_tone_of(is_current: bool) -> Look {
    if is_current {
        return Look::new()
            .bg(theme().foreground)
            .text_color(theme().background);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn show_view(store: Store, view: View) {
    act(store, |notebook| notebook.show(view));
    focus_later(FOLDERS_OPENER.to_string(), Caret::Kept);
}

struct ViewRow {
    key: Key,
    store: Store,
    view: View,
    label: String,
    children: Vec<AnyElement>,
}

component!(ViewRow);

impl ViewRow {
    #[track_caller]
    pub fn new(store: Store, view: View) -> Self {
        Self {
            key: Key::here(),
            store,
            view,
            label: String::new(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl ParentElement for ViewRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ViewRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            view,
            label,
            children,
            ..
        } = self;

        let is_current = store.read().view == view;
        let count = store.read().count_in(&view);
        let press = move |_| show_view(store, view.clone());
        div().child(
            html::button()
                .look(cn([row_look(), row_tone_of(is_current)]))
                .when(is_current, |parent| parent.aria_current("page"))
                .on_click(press)
                .children(children)
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().truncate())
                        .child(label),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0))
                                .font_weight(FontWeight::NORMAL)
                                .tabular(),
                        )
                        .child(count.to_string()),
                ),
        )
    }
}

struct NewFolder {
    key: Key,
    store: Store,
    is_open: Signal<bool>,
}

component!(NewFolder);

impl NewFolder {
    #[track_caller]
    pub fn new(store: Store, is_open: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            store,
            is_open,
        }
    }
}

impl RenderOnce for NewFolder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, is_open, .. } = self;

        let name = use_signal(window, cx, String::new);
        let problem = use_signal(window, cx, || None::<&'static str>);
        let submit = {
            let is_open = is_open.clone();
            move |_: FormEvent| {
                prevent_default();
                let found = store.peek().folder_problem(&name.peek());
                if found.is_some() {
                    problem.set(found);
                    return;
                }
                act(store, |notebook| notebook.create_folder(&name.peek()));
                is_open.set(false);
                focus_later(NAMING_OPENER.to_string(), Caret::Kept);
                focus_later(FOLDERS_OPENER.to_string(), Caret::Kept);
            }
        };
        let press = move |event: KeyDownEvent| {
            hold_typing(&event);
            if html::key_of(&event) == WebKey::Escape {
                stop_propagation();
                is_open.set(false);
                focus_later(NAMING_OPENER.to_string(), Caret::Kept);
            }
        };
        let change = move |text: String| {
            name.set(text);
            problem.set(None);
        };
        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_1p5().px_1().py_1())
                .child(
                    Input::new()
                        .data("new-folder", true)
                        .aria_label("Folder name")
                        .aria_invalid(problem().is_some())
                        .placeholder("Folder name, then Enter")
                        .value(name())
                        .on_value_change(change)
                        .on_key_down(press),
                )
                .when_some(problem(), |parent, text| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Alert)
                            .child(text),
                    )
                }),
        )
    }
}

pub struct Folders {
    key: Key,
    store: Store,
}

component!(Folders);

#[allow(dead_code)]
impl Folders {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Folders {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let is_naming = use_signal(window, cx, || false);
        let folders = store.read().folders.clone();
        let tags = store.read().tags();
        let view = store.read().view.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .overflow_y_scroll(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_2(),
                    )
                    .child(
                        NoteEditIcon::new().look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .size(rems(1.125)),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Inkwell Row"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .child(
                        ViewRow::new(store, View::All)
                            .label("All notes")
                            .child(StickyNoteIcon::new()),
                    )
                    .child(
                        ViewRow::new(store, View::Trash)
                            .label("Trash")
                            .child(TrashIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::Navigation)
                    .aria_label("Folders")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_7()
                                    .items_center()
                                    .justify_between()
                                    .pl_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Folders"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("New folder")
                                    .aria_expanded(is_naming())
                                    .on_click(move |_| {
                                        is_naming.set(true);
                                        focus_later("[data-new-folder]".to_string(), Caret::Kept);
                                    })
                                    .child(FolderPlusIcon::new()),
                            ),
                    )
                    .when(is_naming(), |parent| {
                        parent.child(NewFolder::new(store, is_naming))
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .children(folders.into_iter().map(|folder| {
                                ViewRow::new(store, View::Folder(folder.id))
                                    .key(folder.id.to_string())
                                    .label(folder.name.clone())
                                    .child(FolderIcon::new())
                            })),
                    ),
            )
            .when(!tags.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5().px_2())
                        .role(Role::Region)
                        .aria_label("Tags")
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Tags"),
                        )
                        .child(div().look(Look::new().flex().flex_wrap().gap_1()).children(
                            tags.into_iter().map(|tag| {
                                html::button()
                                    .key(tag.clone())
                                    .look(cn([
                                        tag_look(),
                                        tag_tone_of(view == View::Tag(tag.clone())),
                                    ]))
                                    .aria_pressed(view == View::Tag(tag.clone()))
                                    .on_click({
                                        let tag = tag.clone();
                                        {
                                            let store = store.clone();
                                            move |_| show_view(store, View::Tag(tag.clone()))
                                        }
                                    })
                                    .child(HashIcon::new())
                                    .child(div().look(Look::new().truncate()).child(tag))
                            }),
                        )),
                )
            })
    }
}
