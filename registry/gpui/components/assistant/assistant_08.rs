use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, PencilIcon, PlusIcon, Trash2Icon, UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::switch::Switch;

use super::parts::panel::{PanelCard, enter_look, focus_on_mount, hint_look, well_look};

const START: [(&str, &str); 5] = [
    ("Prefers short replies", "You said it on 3 June"),
    (
        "Works from Bergen, Monday to Thursday",
        "From your calendar, 28 May",
    ),
    ("Eats no nuts", "You said it on 12 May"),
    ("Writes to clients in English", "Noticed in 14 emails"),
    ("Visits the workshop this Friday", "Forgotten after Friday"),
];

#[derive(Clone, PartialEq)]
struct Memory {
    id: usize,
    text: String,
    origin: String,
}

#[derive(Clone, PartialEq)]
struct Forgotten {
    place: usize,
    memory: Memory,
}

fn starting_memories() -> Vec<Memory> {
    let entries = START.into_iter().enumerate();
    let memories = entries.map(|(id, (text, origin))| Memory {
        id,
        text: text.to_string(),
        origin: origin.to_string(),
    });
    memories.collect()
}

fn next_id_of(memories: &[Memory]) -> usize {
    let highest = memories.iter().map(|memory| memory.id).max();
    let after = highest.map_or(0, |highest| highest + 1);
    after.max(START.len())
}

fn edit_id_of(base: &str, id: usize) -> String {
    format!("{base}-edit-{id}")
}

fn undo_id_of(base: &str) -> String {
    format!("{base}-undo")
}

fn status_of(count: usize, is_on: bool) -> String {
    let things = count_of(count, "thing", None);
    if !is_on {
        return format!("Paused. {things} kept, none used");
    }
    format!("{things} remembered")
}

fn list_look_of(is_on: bool) -> Look {
    if is_on {
        return Look::new().flex().flex_col().gap_1p5().transition(
            Moves::OPACITY,
            200,
            Curve::Default,
        );
    }
    Look::new()
        .flex()
        .flex_col()
        .gap_1p5()
        .opacity(0.55)
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn rewritten(memories: &[Memory], id: usize, text: &str) -> Vec<Memory> {
    let mut next = memories.to_vec();
    for memory in next.iter_mut() {
        if memory.id == id {
            memory.text = text.to_string();
            memory.origin = "Edited by you, just now".to_string();
        }
    }
    next
}

pub struct Assistant08 {
    key: Key,
}

component!(Assistant08);
ndekoui_gpui::default_new!(Assistant08);

#[allow(dead_code)]
impl Assistant08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memories = use_signal(window, cx, starting_memories);
        let is_on = use_signal(window, cx, || true);
        let editing = use_signal(window, cx, || None::<usize>);
        let draft = use_signal(window, cx, String::new);
        let added = use_signal(window, cx, String::new);
        let forgotten = use_signal(window, cx, || None::<Forgotten>);
        let base_id = use_id(window, cx);
        let base = use_signal(window, cx, || base_id);
        let count = memories.read().len();
        let stop_edit = {
            let base = base.clone();
            let editing = editing.clone();
            move |id: usize| {
                editing.set(None);
                focus_on(&edit_id_of(&base.peek(), id));
            }
        };
        let save = {
            let draft = draft.clone();
            let memories = memories.clone();
            let stop_edit = stop_edit.clone();
            move |id: usize| {
                let text = draft.peek().trim().to_string();
                if !text.is_empty() {
                    let next = rewritten(&memories.peek(), id, &text);
                    memories.set(next);
                }
                stop_edit(id);
            }
        };
        let forget = {
            let base = base.clone();
            let editing = editing.clone();
            let forgotten = forgotten.clone();
            let memories = memories.clone();
            move |place: usize| {
                let memory = memories.write().remove(place);
                forgotten.set(Some(Forgotten { place, memory }));
                editing.set(None);
                focus_on(&undo_id_of(&base.peek()));
            }
        };
        let bring_back = {
            let base = base.clone();
            let forgotten = forgotten.clone();
            let memories = memories.clone();
            move |_| {
                let last = forgotten.write().take();
                if let Some(last) = last {
                    let place = last.place.min(memories.peek().len());
                    let id = next_id_of(&memories.peek());
                    let memory = Memory { id, ..last.memory };
                    memories.write().insert(place, memory);
                    focus_on(&edit_id_of(&base.peek(), id));
                }
            }
        };
        let add = {
            let added = added.clone();
            let memories = memories.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = added.peek().trim().to_string();
                if text.is_empty() {
                    return;
                }
                let id = next_id_of(&memories.peek());
                let origin = "Added by you, just now".to_string();
                memories.write().insert(0, Memory { id, text, origin });
                added.set(String::new());
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(32.0)))
            .title("What the assistant remembers")
            .hint("Used in every new chat. Correct it or make it forget.")
            .note("Example entries.")
            .action(
                Label::new()
                    .look(Look::new().font_weight(FontWeight::NORMAL))
                    .child("Use memory")
                    .child(Switch::new().checked(is_on()).on_checked_change({
                        let is_on = is_on.clone();
                        move |next: bool| is_on.set(next)
                    }))
                    .into_any_element(),
            )
            .child(control::form(
                add,
                div()
                    .look(Look::new().flex().gap_1p5())
                    .child(
                        Input::new()
                            .value(added())
                            .aria_label("Something to remember")
                            .placeholder("Something to remember")
                            .on_value_change(move |next: String| added.set(next)),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .variant(ButtonVariant::Outline)
                            .child(PlusIcon::new())
                            .child("Remember"),
                    ),
            ))
            .when(count == 0, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_8()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("Nothing is remembered. New chats start from zero."),
                )
            })
            .child(div().look(list_look_of(is_on())).role(Role::List).children(
                memories().into_iter().enumerate().map(|(place, memory)| {
                    div()
                        .id(memory.id)
                        .look(cn([
                            well_look(),
                            enter_look(),
                            Look::new()
                                .flex()
                                .min_h(rems(3.5))
                                .items_center()
                                .gap_1()
                                .py_2()
                                .pl_3()
                                .pr_2(),
                        ]))
                        .map(|parent| {
                            if editing() == Some(memory.id) {
                                return parent.child(control::form(
                                    {
                                        let memory = memory.clone();
                                        let save = save.clone();
                                        move |_: FormEvent| {
                                            prevent_default();
                                            save(memory.id);
                                        }
                                    },
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .items_center()
                                                .gap_1(),
                                        )
                                        .on_key_down({
                                            let memory = memory.clone();
                                            let stop_edit = stop_edit.clone();
                                            move |event: KeyDownEvent| {
                                                if html::key_of(&event) == WebKey::Escape {
                                                    stop_edit(memory.id);
                                                }
                                            }
                                        })
                                        .child(
                                            Input::new()
                                                .look(Look::new().bg(theme().card))
                                                .value(draft())
                                                .aria_label("Edit this memory")
                                                .on_mounted(focus_on_mount)
                                                .on_value_change({
                                                    let draft = draft.clone();
                                                    move |next: String| draft.set(next)
                                                }),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("submit")
                                                .size(ButtonSize::IconSm)
                                                .variant(ButtonVariant::Ghost)
                                                .aria_label("Save")
                                                .child(CheckIcon::new()),
                                        )
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::IconSm)
                                                .variant(ButtonVariant::Ghost)
                                                .aria_label("Cancel the edit")
                                                .on_click({
                                                    let stop_edit = stop_edit.clone();
                                                    move |_| stop_edit(memory.id)
                                                })
                                                .child(XIcon::new()),
                                        ),
                                ));
                            }
                            parent
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1())
                                        .child(
                                            div()
                                                .look(Look::new().text_size(px(13.0)))
                                                .child(memory.text.clone()),
                                        )
                                        .child(
                                            div().look(hint_look()).child(memory.origin.clone()),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::IconSm)
                                        .variant(ButtonVariant::Ghost)
                                        .id(edit_id_of(&base.peek(), memory.id))
                                        .aria_label(format!("Edit: {}", memory.text))
                                        .on_click({
                                            let text = memory.text.clone();
                                            {
                                                let draft = draft.clone();
                                                let editing = editing.clone();
                                                let memory = memory.clone();
                                                move |_| {
                                                    draft.set(text.clone());
                                                    editing.set(Some(memory.id));
                                                }
                                            }
                                        })
                                        .child(PencilIcon::new()),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::IconSm)
                                        .variant(ButtonVariant::Ghost)
                                        .aria_label(format!("Forget: {}", memory.text))
                                        .on_click({
                                            let forget = forget.clone();
                                            move |_| forget(place)
                                        })
                                        .child(Trash2Icon::new()),
                                )
                        })
                }),
            ))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_8()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(div().look(hint_look()).child(status_of(count, is_on())))
                    .when_some(forgotten(), |parent, last| {
                        parent.child(
                            Button::new()
                                .look(Look::new().min_w_0())
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .id(undo_id_of(&base.peek()))
                                .aria_label(format!("Bring back: {}", last.memory.text))
                                .on_click(bring_back)
                                .child(UndoIcon::new())
                                .child("Bring back the last one"),
                        )
                    }),
            )
    }
}
