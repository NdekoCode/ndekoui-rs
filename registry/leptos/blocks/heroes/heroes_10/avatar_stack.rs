use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;

use super::data::{HERO, Member, VISIBLE_COUNT};
use super::stack::Stack;

const AVATAR: &str = "outline-background absolute top-0 left-0 size-9 translate-x-[calc(var(--slot)*1.5rem)] outline-2 transition-[translate,opacity] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none";

const ARRIVING: &str = "starting:opacity-0 starting:translate-x-[calc((var(--slot)_-_1)*1.5rem)]";

fn slot_style_of(slot: usize) -> String {
    format!("--slot:{slot}")
}

/// The newest avatar slides in from beside the stack; the first ones are
/// simply there.
fn arrival_class_of(is_newest: bool, has_joined: bool) -> &'static str {
    let is_arriving = is_newest && has_joined;
    if is_arriving {
        return ARRIVING;
    }
    ""
}

fn tuck_class_of(is_tucked: bool) -> &'static str {
    if is_tucked {
        return "opacity-0";
    }
    "opacity-100"
}

fn slot_of(members: &[Member], id: u32) -> Option<usize> {
    members.iter().position(|member| member.id == id)
}

/// One avatar in its slot, which it reads from the stack as newer members
/// push it along.
#[component]
fn SlotAvatar(member: Member, stack: Signal<Stack>, has_joined: Signal<bool>) -> impl IntoView {
    let id = member.id;
    let slot = Memo::new(move |last: Option<&usize>| {
        let found = stack.with(|current| slot_of(&current.members, id));
        let kept = last.copied().unwrap_or_default();
        found.unwrap_or(kept)
    });
    let style = Signal::derive(move || slot_style_of(slot.get()));
    let class = Signal::derive(move || {
        let current = slot.get();
        let tuck = tuck_class_of(current >= VISIBLE_COUNT);
        let arrival = arrival_class_of(current == 0, has_joined.get());
        cn(&[AVATAR, tuck, arrival])
    });
    view! { <Avatar seed=member.name style=style class=class /> }
}

/// Avatars overlap in slots. Each one reads its slot from a custom property
/// and its position follows it with a transition, so a new member shifts
/// the others along without any layout work.
#[component]
pub fn AvatarStack(#[prop(into)] stack: Signal<Stack>, has_joined: Signal<bool>) -> impl IntoView {
    let members = move || stack.with(|current| current.members.clone());
    let count = Signal::derive(move || {
        let current = stack.with(|current| current.count);
        f64::from(current)
    });
    view! {
        <div class="flex items-center gap-3">
            <div class="flex items-center">
                <div aria-hidden="true" class="relative h-9 w-24 shrink-0">
                    <For each=members key=|member| member.id let:member>
                        <SlotAvatar member=member stack=stack has_joined=has_joined />
                    </For>
                </div>
                <span class="bg-card hairline-ring ring-border outline-background relative z-10 inline-flex h-9 items-center rounded-full px-3 text-[13px] font-medium outline-2">
                    <MotionNumber value=count class="tabular-nums" />
                </span>
            </div>
            <div class="flex flex-col items-start text-start">
                <p class="text-[13px]">{HERO.count_caption}</p>
                <p class="text-muted-foreground text-xs">{HERO.count_note}</p>
            </div>
        </div>
    }
}
