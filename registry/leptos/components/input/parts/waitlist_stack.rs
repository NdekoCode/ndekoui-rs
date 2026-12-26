use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;

#[derive(Clone, Debug, PartialEq)]
pub struct WaitlistPerson {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StackEntry {
    pub id: String,
    pub name: String,
    pub is_arrival: bool,
    pub label: Option<String>,
}

impl StackEntry {
    pub fn of(person: &WaitlistPerson) -> Self {
        Self {
            id: person.id.clone(),
            name: person.name.clone(),
            is_arrival: false,
            label: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct StackItem {
    entry: StackEntry,
    slot: i32,
    is_hidden: bool,
}

pub const VISIBLE_AVATARS: usize = 4;

const LEAVER_SLOT: i32 = -1;

const FRONT_LAYER: i32 = 20;

const AVATAR_CLASS: &str = "ring-card absolute top-0 left-0 size-8 translate-x-(--at) ring-2 transition-[translate,opacity] duration-500 ease-(--ease-out-strong) data-[hidden=true]:opacity-0";

const ARRIVAL_CLASS: &str = "starting:translate-x-(--born) starting:opacity-0";

const COUNTER_CLASS: &str = "bg-muted text-muted-foreground ring-card relative z-30 ms-[calc(var(--step)*var(--visible))] flex h-8 min-w-8 items-center justify-center rounded-full px-2.5 text-xs font-medium ring-2 transition-[margin] duration-500 ease-(--ease-out-strong)";

fn stack_style_of(visible: usize) -> String {
    format!("--step:1.5rem;--visible:{visible}")
}

fn items_of(entries: &[StackEntry], leaver: Option<&WaitlistPerson>) -> Vec<StackItem> {
    let shown = entries.iter().take(VISIBLE_AVATARS + 1);
    let mut items: Vec<StackItem> = shown
        .zip(0..)
        .map(|(entry, slot)| StackItem {
            entry: entry.clone(),
            slot,
            is_hidden: slot >= VISIBLE_AVATARS as i32,
        })
        .collect();
    if let Some(leaver) = leaver {
        let gone = StackItem {
            entry: StackEntry::of(leaver),
            slot: LEAVER_SLOT,
            is_hidden: true,
        };
        items.push(gone);
    }
    items
}

fn slot_style_of(slot: i32) -> String {
    let layer = FRONT_LAYER - slot;
    format!(
        "--at:calc(var(--step) * {slot});--born:calc(var(--step) * {LEAVER_SLOT});z-index:{layer}"
    )
}

fn arrival_class_of(entry: &StackEntry) -> &'static str {
    if entry.is_arrival {
        return ARRIVAL_CLASS;
    }
    ""
}

fn unseen_if(is_hidden: bool) -> Option<&'static str> {
    if is_hidden {
        return Some("true");
    }
    None
}

fn label_of(entry: &StackEntry) -> String {
    let label = entry.label.clone();
    label.unwrap_or_else(|| entry.name.clone())
}

fn item_by_id(items: &[StackItem], id: &str) -> Option<StackItem> {
    let found = items.iter().find(|item| item.entry.id == id);
    found.cloned()
}

#[component]
fn StackAvatar(entry: StackEntry, #[prop(into)] items: Signal<Vec<StackItem>>) -> impl IntoView {
    let id = entry.id.clone();
    let current = Memo::new(move |_| items.with(|items| item_by_id(items, &id)));
    let slot = move || current.get().map_or(LEAVER_SLOT, |item| item.slot);
    let is_hidden = move || current.get().is_none_or(|item| item.is_hidden);
    let label = label_of(&entry);
    let class = cn(&[AVATAR_CLASS, arrival_class_of(&entry)]);
    view! {
        <Avatar
            seed=entry.name
            attr:role="img"
            attr:aria-label=label
            attr:aria-hidden=move || unseen_if(is_hidden())
            attr:data-hidden=move || is_hidden().to_string()
            style=Signal::derive(move || slot_style_of(slot()))
            class=class
        />
    }
}

#[component]
pub fn WaitlistStack(
    #[prop(into)] entries: Signal<Vec<StackEntry>>,
    #[prop(into)] leaver: Signal<Option<WaitlistPerson>>,
    #[prop(into)] count: Signal<f64>,
    caption: &'static str,
) -> impl IntoView {
    let items = Memo::new(move |_| {
        let current = entries.get();
        let gone = leaver.get();
        items_of(&current, gone.as_ref())
    });
    let visible = Memo::new(move |_| {
        let shown = entries.with(Vec::len);
        shown.min(VISIBLE_AVATARS)
    });
    let others = Signal::derive(move || {
        let shown = visible.get() as f64;
        let hidden = count.get() - shown;
        hidden.max(0.0)
    });
    let stack_style = move || stack_style_of(visible.get());
    view! {
        <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
            <div
                role="group"
                aria-label="People on the waitlist"
                style=stack_style
                class="relative flex h-8 items-center"
            >
                <For each=move || items.get() key=|item| item.entry.id.clone() let:item>
                    <StackAvatar entry=item.entry items=items />
                </For>
                <span class=COUNTER_CLASS>
                    <MotionNumber value=others prefix="+" />
                    <span class="sr-only">" others"</span>
                </span>
            </div>
            <p class="text-muted-foreground text-xs">{caption}</p>
        </div>
    }
}
