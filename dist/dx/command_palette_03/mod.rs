use dioxus::prelude::*;
use ndekoui_dioxus::command::CommandRoot;
use ndekoui_dioxus::icons::{
    BookOpenIcon, CalendarIcon, FileSpreadsheetIcon, FileTextIcon, HistoryIcon, Icon, IconProps,
    ImageIcon, MapPinIcon, PinIcon, StickyNoteIcon, UsersIcon,
};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::command::{
    CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

use self::parts::looks::{FOOT, INNER, PALETTE};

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

#[component]
pub fn CommandPalette03() -> Element {
    let mut shelf = use_signal(Shelf::new);
    let pin_lit = move |_: MouseEvent| {
        let lit = shelf.peek().lit;
        if let Some(index) = lit {
            shelf.write().toggle_pin(index);
        }
    };
    let forget_lit = move |_: MouseEvent| {
        let lit = shelf.peek().lit;
        if let Some(index) = lit {
            shelf.write().forget(index);
        }
    };
    rsx! {
        section { aria_label: "Documents", class: "flex w-full max-w-lg flex-col gap-3",
            div { class: PALETTE,
                CommandRoot {
                    label: "Open a document",
                    class: INNER,
                    on_value_change: move |next: String| shelf.write().light(&next),
                    CommandInput { placeholder: "Open a document", aria_label: "Search a document" }
                    CommandList { class: "max-h-80",
                        CommandEmpty { "No document has that name" }
                        for group in shelf.read().groups() {
                            CommandGroup { key: "{group.0}", heading: group.0,
                                for index in shelf.read().rows_in(group.0) {
                                    CommandItem {
                                        key: "{index}",
                                        value: DOCUMENTS[index].name,
                                        on_select: move |_: String| shelf.write().open(index),
                                        {(DOCUMENTS[index].icon)(IconProps::default())}
                                        span { class: "flex-1 truncate", {DOCUMENTS[index].name} }
                                        span { class: "text-muted-foreground text-xs",
                                            {DOCUMENTS[index].place}
                                        }
                                        if shelf.read().pinned.contains(&index) {
                                            PinIcon { class: "text-primary-ink size-3.5" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: FOOT,
                        p { role: "status", class: "min-w-0 flex-1 truncate",
                            {shelf.read().message()}
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            disabled: !shelf.read().is_lit_recent(),
                            onclick: forget_lit,
                            HistoryIcon {}
                            "Forget"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            disabled: shelf.read().lit.is_none(),
                            onclick: pin_lit,
                            PinIcon {}
                            {pin_text_of(shelf.read().is_lit_pinned())}
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
