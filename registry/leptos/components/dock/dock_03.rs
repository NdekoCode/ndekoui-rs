use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    HouseIcon, Icon, IconProps, InboxIcon, ListChecksIcon, MailIcon, PlusIcon, ShoppingBagIcon,
    UserRoundIcon,
};
use ndekoui_leptos::use_id;

use crate::components::ui::page_moves::focus_on;

const PHONE: &str = "bg-card hairline-ring ring-border relative flex h-[30rem] w-full min-w-0 max-w-80 flex-col overflow-hidden rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "surface-raised absolute inset-x-3 bottom-3 z-20 grid h-14 grid-cols-5 items-center rounded-full px-1";

const TAB: &str = "text-muted-foreground focus-visible:ring-ring/40 aria-[current=page]:text-primary-ink relative mx-auto flex size-11 cursor-pointer items-center justify-center rounded-full outline-none transition-[color,scale] duration-150 focus-visible:ring-[3px] active:scale-90 motion-reduce:transition-colors [&_svg]:size-5";

const MARK: &str = "bg-primary absolute bottom-1 h-1 w-4 rounded-full transition-[opacity,scale] duration-200 starting:scale-x-0 starting:opacity-0";

const COUNT: &str = "bg-primary text-primary-foreground absolute top-0.5 right-0 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] font-semibold tabular-nums";

const CREATE: &str = "bg-primary text-primary-foreground focus-visible:ring-ring/40 mx-auto flex size-11 cursor-pointer items-center justify-center rounded-full outline-none transition-[scale,rotate] duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-90 aria-expanded:rotate-45 motion-reduce:transition-none [&_svg]:size-5";

const VEIL: &str =
    "bg-background/70 absolute inset-0 z-10 transition-opacity duration-200 starting:opacity-0";

const CHOICE: &str = "surface-raised hover:bg-foreground/[0.03] focus-visible:ring-ring/40 flex h-11 w-52 cursor-pointer items-center gap-3 rounded-full px-4 text-[13px] font-medium outline-none transition-[opacity,translate] duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] starting:translate-y-6 starting:opacity-0 motion-reduce:transition-opacity [&_svg]:size-4";

struct Place {
    name: &'static str,
    icon: Icon,
    lines: &'static [&'static str],
}

const PLACES: [Place; 4] = [
    Place {
        name: "Today",
        icon: HouseIcon,
        lines: &["Bake the rye order", "Call the mill", "Close at six"],
    },
    Place {
        name: "Orders",
        icon: ShoppingBagIcon,
        lines: &["Harbor Row, 40 loaves", "Pinecrest, 12 loaves"],
    },
    Place {
        name: "Inbox",
        icon: InboxIcon,
        lines: &[
            "Milo asks about Thursday",
            "The mill sent a price",
            "A thank you note",
        ],
    },
    Place {
        name: "Profile",
        icon: UserRoundIcon,
        lines: &["Ines Varga", "Morning shift"],
    },
];

struct Creation {
    name: &'static str,
    icon: Icon,
    place: usize,
}

const CREATIONS: [Creation; 3] = [
    Creation {
        name: "New order",
        icon: ShoppingBagIcon,
        place: 1,
    },
    Creation {
        name: "New message",
        icon: MailIcon,
        place: 2,
    },
    Creation {
        name: "New task",
        icon: ListChecksIcon,
        place: 0,
    },
];

const INBOX: usize = 2;

#[derive(Clone, Debug, PartialEq)]
struct Phone {
    place: usize,
    unread: usize,
    is_creating: bool,
    added: Vec<(usize, &'static str)>,
}

impl Phone {
    fn new() -> Self {
        Self {
            place: 0,
            unread: 3,
            is_creating: false,
            added: Vec::new(),
        }
    }

    fn visit(&mut self, place: usize) {
        self.place = place;
        self.is_creating = false;
        if place == INBOX {
            self.unread = 0;
        }
    }

    fn create(&mut self, index: usize) {
        let creation = &CREATIONS[index];
        self.added.push((creation.place, creation.name));
        self.visit(creation.place);
    }

    fn lines(&self) -> Vec<(usize, &'static str)> {
        let own = PLACES[self.place].lines.iter().copied();
        let added = self.added.iter().filter(|(place, _)| *place == self.place);
        let added = added.map(|(_, name)| *name);
        own.chain(added).enumerate().collect()
    }

    fn badge_of(&self, place: usize) -> usize {
        if place == INBOX {
            return self.unread;
        }
        0
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

fn tab_label_of(place: usize, unread: usize) -> String {
    let name = PLACES[place].name;
    if unread == 0 {
        return name.to_string();
    }
    format!("{name}, {unread} unread")
}

fn create_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close the menu";
    }
    "Create"
}

fn delay_style_of(index: usize) -> String {
    let steps_from_button = CREATIONS.len() - 1 - index;
    let delay = steps_from_button * 40;
    format!("transition-delay:{delay}ms")
}

#[component]
fn PlaceTab(index: usize, phone: RwSignal<Phone>) -> impl IntoView {
    view! {
        <button
            type="button"
            aria-label=move || tab_label_of(index, phone.read().badge_of(index))
            aria-current=move || current_of(phone.read().place == index)
            class=TAB
            on:click=move |_| phone.write().visit(index)
        >
            {(PLACES[index].icon)(IconProps::builder().build())}
            <Show when=move || phone.read().place == index>
                <span aria-hidden="true" class=MARK></span>
            </Show>
            <Show when={ move || phone.read().badge_of(index) > 0 }>
                <span aria-hidden="true" class=COUNT>
                    {move || phone.read().badge_of(index).to_string()}
                </span>
            </Show>
        </button>
    }
}

#[component]
pub fn Dock03() -> impl IntoView {
    let phone = RwSignal::new(Phone::new());
    let id = use_id();
    let create_id = RwSignal::new(id);
    let press_key = move |event: ev::KeyboardEvent| {
        let is_closing = event.key() == "Escape" && phone.read_untracked().is_creating;
        if is_closing {
            event.stop_propagation();
            phone.write().is_creating = false;
            focus_on(&create_id.read_untracked());
        }
    };
    let toggle = move |_: ev::MouseEvent| {
        let is_creating = phone.read_untracked().is_creating;
        phone.write().is_creating = !is_creating;
    };
    view! {
        <div role="group" aria-label="Phone app with a tab dock" class=PHONE on:keydown=press_key>
            <For each=move || [phone.read().place] key=|place| *place let:place>
                <section
                    class="flex flex-1 flex-col gap-3 p-5 transition-opacity duration-200 starting:opacity-0"
                >
                    <h3 class="text-xl font-semibold">{PLACES[place].name}</h3>
                    <ul class="flex flex-col">
                        <For each=move || phone.read().lines() key=|line| line.0 let:line>
                            <li
                                class="hairline-b border-border flex h-11 items-center text-[13px] transition-colors last:border-b-0"
                            >
                                {line.1}
                            </li>
                        </For>
                    </ul>
                </section>
            </For>
            <Show when=move || phone.read().is_creating>
                <div class=VEIL on:click=move |_| phone.write().is_creating = false></div>
                <div
                    class="absolute inset-x-0 bottom-20 z-20 flex flex-col items-center gap-2"
                    role="group"
                    aria-label="Create"
                >
                    <For each=move || 0..CREATIONS.len() key=|index| *index let:index>
                        <button
                            type="button"
                            class=CHOICE
                            style=delay_style_of(index)
                            on:click=move |_| phone.write().create(index)
                        >
                            {(CREATIONS[index].icon)(IconProps::builder().build())}
                            {CREATIONS[index].name}
                        </button>
                    </For>
                </div>
            </Show>
            <nav aria-label="Main" class=BAR>
                <PlaceTab index=0 phone=phone />
                <PlaceTab index=1 phone=phone />
                <button
                    type="button"
                    id=create_id.read_untracked().clone()
                    aria-label=move || create_label_of(phone.read().is_creating)
                    aria-expanded=move || phone.read().is_creating.to_string()
                    class=CREATE
                    on:click=toggle
                >
                    <PlusIcon />
                </button>
                <PlaceTab index=2 phone=phone />
                <PlaceTab index=3 phone=phone />
            </nav>
        </div>
    }
}
