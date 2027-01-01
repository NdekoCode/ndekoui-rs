use gpui::{ClickEvent, Role};
use ndekoui_gpui::command::CommandRoot;
use ndekoui_gpui::icons::{
    BookOpenIcon, CalendarIcon, FileSpreadsheetIcon, FileTextIcon, HistoryIcon, Icon, ImageIcon,
    MapPinIcon, PinIcon, StickyNoteIcon, UsersIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

use super::parts::looks::{foot_look, inner_look, palette_look};

struct Document {
    name: &'static str,
    place: &'static str,
    icon: Icon,
}

const DOCUMENTS: [Document; 8] = [
    Document {
        name: "Spring menu",
        place: "Kitchen",
        icon: FileTextIcon,
    },
    Document {
        name: "Flour prices",
        place: "Buying",
        icon: FileSpreadsheetIcon,
    },
    Document {
        name: "Delivery routes",
        place: "Van",
        icon: MapPinIcon,
    },
    Document {
        name: "Holiday calendar",
        place: "Team",
        icon: CalendarIcon,
    },
    Document {
        name: "Oven manual",
        place: "Kitchen",
        icon: BookOpenIcon,
    },
    Document {
        name: "Window photos",
        place: "Shop",
        icon: ImageIcon,
    },
    Document {
        name: "Supplier list",
        place: "Buying",
        icon: UsersIcon,
    },
    Document {
        name: "Night shift notes",
        place: "Team",
        icon: StickyNoteIcon,
    },
];

const RECENT_KEPT: usize = 4;

#[derive(Clone, Debug, PartialEq)]
struct Shelf {
    pinned: Vec<usize>,
    recent: Vec<usize>,
    lit: Option<usize>,
    opened: Option<usize>,
}

impl Shelf {
    fn new() -> Self {
        Self {
            pinned: vec![0],
            recent: vec![2, 4, 1],
            lit: None,
            opened: None,
        }
    }

    fn light(&mut self, name: &str) {
        let mut documents = DOCUMENTS.iter();
        self.lit = documents.position(|document| document.name.eq_ignore_ascii_case(name));
    }

    fn open(&mut self, index: usize) {
        self.opened = Some(index);
        if self.pinned.contains(&index) {
            return;
        }
        self.recent.retain(|kept| *kept != index);
        self.recent.insert(0, index);
        self.recent.truncate(RECENT_KEPT);
    }

    fn toggle_pin(&mut self, index: usize) {
        if self.pinned.contains(&index) {
            self.pinned.retain(|kept| *kept != index);
            self.recent.insert(0, index);
            self.recent.truncate(RECENT_KEPT);
            return;
        }
        self.recent.retain(|kept| *kept != index);
        self.pinned.push(index);
    }

    fn forget(&mut self, index: usize) {
        self.recent.retain(|kept| *kept != index);
    }

    fn others(&self) -> Vec<usize> {
        let indexes = 0..DOCUMENTS.len();
        let others = indexes.filter(|index| !self.pinned.contains(index));
        others
            .filter(|index| !self.recent.contains(index))
            .collect()
    }

    fn groups(&self) -> Vec<(&'static str, Vec<usize>)> {
        let groups = [
            ("Pinned", self.pinned.clone()),
            ("Recent", self.recent.clone()),
            ("Everything else", self.others()),
        ];
        let filled = groups.into_iter().filter(|(_, rows)| !rows.is_empty());
        filled.collect()
    }

    fn rows_in(&self, group: &str) -> Vec<usize> {
        match group {
            "Pinned" => self.pinned.clone(),
            "Recent" => self.recent.clone(),
            _ => self.others(),
        }
    }

    fn is_lit_pinned(&self) -> bool {
        self.lit.is_some_and(|lit| self.pinned.contains(&lit))
    }

    fn is_lit_recent(&self) -> bool {
        self.lit.is_some_and(|lit| self.recent.contains(&lit))
    }

    fn message(&self) -> String {
        match self.opened {
            Some(index) => format!("{} is open", DOCUMENTS[index].name),
            None => "Pick a document to open it".to_string(),
        }
    }
}

fn pin_text_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin"
}

pub struct CommandPalette03 {
    key: Key,
}

component!(CommandPalette03);
ndekoui_gpui::default_new!(CommandPalette03);

#[allow(dead_code)]
impl CommandPalette03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandPalette03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shelf = use_signal(window, cx, Shelf::new);
        let pin_lit = {
            let shelf = shelf.clone();
            move |_: ClickEvent| {
                let lit = shelf.peek().lit;
                if let Some(index) = lit {
                    shelf.write().toggle_pin(index);
                }
            }
        };
        let forget_lit = {
            let shelf = shelf.clone();
            move |_: ClickEvent| {
                let lit = shelf.peek().lit;
                if let Some(index) = lit {
                    shelf.write().forget(index);
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_3(),
            )
            .role(Role::Region)
            .aria_label("Documents")
            .child(
                div().look(palette_look()).child(
                    CommandRoot::new()
                        .look(inner_look())
                        .label("Open a document")
                        .on_value_change({
                            let shelf = shelf.clone();
                            move |next: String| shelf.write().light(&next)
                        })
                        .child(
                            CommandInput::new()
                                .placeholder("Open a document")
                                .aria_label("Search a document"),
                        )
                        .child(
                            CommandList::new()
                                .look(Look::new().max_h_80())
                                .child(CommandEmpty::new().child("No document has that name"))
                                .children(shelf.read().groups().into_iter().map(|group| {
                                    CommandGroup::new().key(group.0).heading(group.0).children(
                                        shelf.read().rows_in(group.0).into_iter().map(|index| {
                                            CommandItem::new()
                                                .key(index)
                                                .value(DOCUMENTS[index].name)
                                                .on_select({
                                                    let index = index.clone();
                                                    let shelf = shelf.clone();
                                                    move |_: String| shelf.write().open(index)
                                                })
                                                .child(
                                                    (DOCUMENTS[index].icon)
                                                        .draw()
                                                        .into_any_element(),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex_1().truncate())
                                                        .child(DOCUMENTS[index].name),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(DOCUMENTS[index].place),
                                                )
                                                .when(
                                                    shelf.read().pinned.contains(&index),
                                                    |parent| {
                                                        parent.child(
                                                            PinIcon::new().look(
                                                                Look::new()
                                                                    .text_color(theme().primary_ink)
                                                                    .size_3p5(),
                                                            ),
                                                        )
                                                    },
                                                )
                                        }),
                                    )
                                })),
                        )
                        .child(
                            div()
                                .look(foot_look())
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().flex_1().truncate())
                                        .role(Role::Status)
                                        .child(shelf.read().message()),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .disabled(!shelf.read().is_lit_recent())
                                        .on_click(forget_lit)
                                        .child(HistoryIcon::new())
                                        .child("Forget"),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .disabled(shelf.read().lit.is_none())
                                        .on_click(pin_lit)
                                        .child(PinIcon::new())
                                        .child(pin_text_of(shelf.read().is_lit_pinned())),
                                ),
                        ),
                ),
            )
    }
}
