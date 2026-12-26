use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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

#[component]
fn StackAvatar(item: StackItem) -> Element {
    let label = label_of(&item.entry);
    let class = cn(&[AVATAR_CLASS, arrival_class_of(&item.entry)]);
    let is_hidden = item.is_hidden;
    rsx! {
        Avatar {
            seed: item.entry.name,
            role: "img",
            aria_label: label,
            aria_hidden: unseen_if(is_hidden),
            "data-hidden": "{is_hidden}",
            style: slot_style_of(item.slot),
            class,
        }
    }
}

#[component]
pub fn WaitlistStack(
    entries: Vec<StackEntry>,
    leaver: Option<WaitlistPerson>,
    count: f64,
    caption: &'static str,
) -> Element {
    let items = items_of(&entries, leaver.as_ref());
    let visible = entries.len().min(VISIBLE_AVATARS);
    let shown = visible as f64;
    let hidden = count - shown;
    let others = hidden.max(0.0);
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-3 gap-y-1",
            div {
                role: "group",
                aria_label: "People on the waitlist",
                style: stack_style_of(visible),
                class: "relative flex h-8 items-center",
                for item in items {
                    StackAvatar { key: "{item.entry.id}", item: item.clone() }
                }
                span { class: COUNTER_CLASS,
                    MotionNumber { value: others, prefix: "+" }
                    span { class: "sr-only", " others" }
                }
            }
            p { class: "text-muted-foreground text-xs", "{caption}" }
        }
    }
}
