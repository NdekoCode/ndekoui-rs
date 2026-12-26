use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::command::CommandRoot;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::command::{
    CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

const SCOPES: [&str; 4] = ["Orders", "Customers", "Products", "Notes"];

struct Entry {
    scope: usize,
    name: &'static str,
    about: &'static str,
}

const ENTRIES: [Entry; 12] = [
    Entry {
        scope: 0,
        name: "Order 1042",
        about: "Harbor Row, 40 rye loaves",
    },
    Entry {
        scope: 0,
        name: "Order 1043",
        about: "Pinecrest, two plum cakes",
    },
    Entry {
        scope: 0,
        name: "Order 1044",
        about: "Mill Bridge, 90 rolls",
    },
    Entry {
        scope: 1,
        name: "Harbor Row Hotel",
        about: "Orders every weekday",
    },
    Entry {
        scope: 1,
        name: "Pinecrest School",
        about: "Closed until Monday",
    },
    Entry {
        scope: 1,
        name: "Saltmarsh Market",
        about: "Pays by transfer",
    },
    Entry {
        scope: 2,
        name: "Rye loaf",
        about: "14 left today",
    },
    Entry {
        scope: 2,
        name: "Plum cake",
        about: "2 left today",
    },
    Entry {
        scope: 2,
        name: "Poppy roll",
        about: "48 left today",
    },
    Entry {
        scope: 3,
        name: "Rye starter",
        about: "Fed at five, again at noon",
    },
    Entry {
        scope: 3,
        name: "Harbor Row contact",
        about: "Ask for the kitchen door",
    },
    Entry {
        scope: 3,
        name: "Plum supplier",
        about: "Last delivery on the 28th",
    },
];

const CHIP: &str = "bg-primary/12 text-primary-ink focus-visible:ring-ring/40 flex h-6 cursor-pointer items-center gap-1 rounded-full px-2.5 text-xs font-medium outline-none transition-[opacity,scale] duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] starting:scale-90 starting:opacity-0 motion-reduce:transition-opacity [&_svg]:size-3";

const OFFER: &str = "text-muted-foreground hover:text-foreground hairline-ring ring-border focus-visible:ring-ring/40 flex h-6 cursor-pointer items-center rounded-full px-2.5 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[derive(Clone, Debug, Default, PartialEq)]
struct Search {
    query: String,
    scopes: Vec<usize>,
    opened: Option<usize>,
}

impl Search {
    fn type_text(&mut self, text: String) {
        let word = text.strip_suffix(':').map(str::to_lowercase);
        let scope = word.and_then(|word| scope_named(&word));
        if let Some(scope) = scope {
            self.add(scope);
            self.query = String::new();
            return;
        }
        self.query = text;
    }

    fn add(&mut self, scope: usize) {
        if !self.scopes.contains(&scope) {
            self.scopes.push(scope);
        }
    }

    fn remove(&mut self, scope: usize) {
        self.scopes.retain(|kept| *kept != scope);
    }

    fn shown_scopes(&self) -> Vec<usize> {
        if self.scopes.is_empty() {
            return (0..SCOPES.len()).collect();
        }
        self.scopes.clone()
    }

    fn free_scopes(&self) -> Vec<usize> {
        let scopes = 0..SCOPES.len();
        scopes
            .filter(|scope| !self.scopes.contains(scope))
            .collect()
    }

    fn message(&self) -> String {
        match self.opened {
            Some(index) => format!("{} is open", ENTRIES[index].name),
            None => "Type a group and a colon to stay in it, like notes:".to_string(),
        }
    }
}

fn scope_named(word: &str) -> Option<usize> {
    let mut scopes = SCOPES.iter();
    scopes.position(|scope| scope.to_lowercase() == word)
}

fn entries_in(scope: usize) -> Vec<usize> {
    let indexes = 0..ENTRIES.len();
    indexes
        .filter(|index| ENTRIES[*index].scope == scope)
        .collect()
}

fn words_for(index: usize) -> String {
    let entry = &ENTRIES[index];
    format!("{} {}", entry.name, entry.about)
}

#[component]
pub fn CommandPalette06() -> impl IntoView {
    let search = RwSignal::new(Search::default());
    let press_key = move |event: ev::KeyboardEvent| {
        let is_empty = search.read_untracked().query.is_empty();
        let drops_scope = is_empty && event.key() == "Backspace";
        if drops_scope {
            search.write().scopes.pop();
        }
    };
    view! {
        <section aria-label="Search the shop" class="flex w-full max-w-2xl flex-col gap-4">
            <div class="flex flex-col gap-1">
                <h2 class="text-xl font-semibold text-balance">"Search the shop"</h2>
                <p role="status" class="text-muted-foreground text-[13px]">
                    {move || search.read().message()}
                </p>
            </div>
            <div
                class="bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <CommandRoot
                    label="Search the shop"
                    class="flex flex-col **:data-[slot=command-input-wrapper]:h-12"
                >
                    <div on:keydown=press_key>
                        <CommandInput
                            placeholder="Orders, customers, products, notes"
                            aria_label="Search the shop"
                            value=Signal::derive(move || search.read().query.clone())
                            on_value_change=move |next: String| search.write().type_text(next)
                        />
                    </div>
                    <div
                        class="hairline-b border-border flex flex-wrap items-center gap-1.5 px-3 py-2"
                        role="group"
                        aria-label="Where to search"
                    >
                        <For each=move || search.read().scopes.clone() key=|scope| *scope let:scope>
                            <button
                                type="button"
                                class=CHIP
                                aria-label=format!("Stop searching only in {}", SCOPES[scope])
                                on:click=move |_| search.write().remove(scope)
                            >
                                {SCOPES[scope]}
                                <XIcon />
                            </button>
                        </For>
                        <For each=move || search.read().free_scopes() key=|scope| *scope let:scope>
                            <button
                                type="button"
                                class=OFFER
                                aria-label=format!("Search in {}", SCOPES[scope])
                                on:click=move |_| search.write().add(scope)
                            >
                                {SCOPES[scope]}
                            </button>
                        </For>
                    </div>
                    <CommandList class="h-80 max-h-none">
                        <CommandEmpty>
                            "Nothing matches. Try fewer letters, or search everywhere."
                        </CommandEmpty>
                        <For each=move || search.read().shown_scopes() key=|scope| *scope let:scope>
                            <CommandGroup heading=SCOPES[scope]>
                                <For each=move || entries_in(scope) key=|index| *index let:index>
                                    <CommandItem
                                        class="h-10"
                                        value=words_for(index)
                                        on_select=move |_: String| search.write().opened = Some(index)
                                    >
                                        <span class="shrink-0 font-medium">
                                            {ENTRIES[index].name}
                                        </span>
                                        <span class="text-muted-foreground truncate text-xs">
                                            {ENTRIES[index].about}
                                        </span>
                                    </CommandItem>
                                </For>
                            </CommandGroup>
                        </For>
                    </CommandList>
                </CommandRoot>
            </div>
        </section>
    }
}
