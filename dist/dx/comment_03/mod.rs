use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleCheckIcon, EyeIcon, HeartIcon, RocketIcon, SmileIcon, ThumbsUpIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use self::parts::comment_model::{CommentItem, comment_of};
use self::parts::comment_parts::CommentBlock;
use self::parts::motion_parts::{ENTER, EXIT, RollingCount};
use self::parts::people::{CURRENT_USER_ID, is_current_user, person_of};

const CHIP: &str = "hairline-ring ring-foreground/12 text-muted-foreground hover:bg-foreground/[0.04] focus-visible:ring-ring/25 inline-flex h-6 cursor-pointer items-center gap-1 rounded-full px-2 text-xs font-medium transition-[color,background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.94]";

const MINE_CHIP: &str =
    "bg-primary/10 text-primary-ink ring-primary/30 hover:bg-primary/15 dark:bg-primary/20";

const PICKER_TRIGGER: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 inline-flex size-6 cursor-pointer items-center justify-center rounded-full outline-none focus-visible:ring-[3px]";

const PICKER_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-8 cursor-pointer items-center justify-center rounded-md transition-[background-color,color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.94]";

const MINE_PICKER_BUTTON: &str = "bg-primary/10 text-primary-ink";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ReactionId {
    Agree,
    Love,
    Done,
    Looking,
    Ship,
}

#[derive(Clone, Copy, PartialEq)]
struct ReactionKind {
    id: ReactionId,
    label: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct Reaction {
    id: ReactionId,
    people_ids: Vec<&'static str>,
}

const KINDS: [ReactionKind; 5] = [
    ReactionKind {
        id: ReactionId::Agree,
        label: "Agree",
    },
    ReactionKind {
        id: ReactionId::Love,
        label: "Love it",
    },
    ReactionKind {
        id: ReactionId::Done,
        label: "Done",
    },
    ReactionKind {
        id: ReactionId::Looking,
        label: "Looking into it",
    },
    ReactionKind {
        id: ReactionId::Ship,
        label: "Ship it",
    },
];

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const CHIP_MOTION: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn comment() -> CommentItem {
    comment_of(
        "r1",
        "leo",
        "2026-11-05T10:12:00",
        "The export now matches the ledger to the cent on last month. I will open it for the billing team tomorrow morning.",
    )
}

fn first_reactions() -> Vec<Reaction> {
    vec![
        Reaction {
            id: ReactionId::Agree,
            people_ids: vec!["sana", "mei", CURRENT_USER_ID],
        },
        Reaction {
            id: ReactionId::Ship,
            people_ids: vec!["tomas"],
        },
    ]
}

fn chip_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    CHIP_MOTION
}

fn kind_of(id: ReactionId) -> ReactionKind {
    let mut candidates = KINDS.iter();
    let found = candidates.find(|kind| kind.id == id);
    found.copied().unwrap_or(KINDS[0])
}

fn glyph_of(id: ReactionId, class: &'static str) -> Element {
    match id {
        ReactionId::Agree => rsx! {
            ThumbsUpIcon { class }
        },
        ReactionId::Love => rsx! {
            HeartIcon { class }
        },
        ReactionId::Done => rsx! {
            CircleCheckIcon { class }
        },
        ReactionId::Looking => rsx! {
            EyeIcon { class }
        },
        ReactionId::Ship => rsx! {
            RocketIcon { class }
        },
    }
}

fn first_name_of(person_id: &str) -> &'static str {
    if is_current_user(person_id) {
        return "you";
    }
    person_of(person_id).first_name
}

fn who_reacted_of(people_ids: &[&'static str]) -> String {
    let names: Vec<&str> = people_ids.iter().map(|id| first_name_of(id)).collect();
    let Some((last, all_but_last)) = names.split_last() else {
        return String::new();
    };
    if all_but_last.is_empty() {
        return last.to_string();
    }
    let joined = all_but_last.join(", ");
    format!("{joined} and {last}")
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    let Some(first) = letters.next() else {
        return String::new();
    };
    let upper: String = first.to_uppercase().collect();
    let rest = letters.as_str();
    format!("{upper}{rest}")
}

fn toggled_reactions(reactions: &[Reaction], id: ReactionId) -> Vec<Reaction> {
    let mut candidates = reactions.iter();
    let existing = candidates.find(|reaction| reaction.id == id);
    let Some(existing) = existing else {
        let mut added = reactions.to_vec();
        added.push(Reaction {
            id,
            people_ids: vec![CURRENT_USER_ID],
        });
        return added;
    };
    let has_mine = existing.people_ids.contains(&CURRENT_USER_ID);
    let mut updated = reactions.to_vec();
    for reaction in &mut updated {
        if reaction.id != id {
            continue;
        }
        if has_mine {
            reaction
                .people_ids
                .retain(|person_id| *person_id != CURRENT_USER_ID);
            continue;
        }
        reaction.people_ids.push(CURRENT_USER_ID);
    }
    updated.retain(|reaction| !reaction.people_ids.is_empty());
    updated
}

fn is_mine(reaction: &Reaction) -> bool {
    reaction.people_ids.contains(&CURRENT_USER_ID)
}

fn chip_class_of(is_mine: bool) -> String {
    if is_mine {
        return cn(&[CHIP, MINE_CHIP]);
    }
    CHIP.to_string()
}

fn picker_button_class_of(is_mine: bool) -> String {
    if is_mine {
        return cn(&[PICKER_BUTTON, MINE_PICKER_BUTTON]);
    }
    PICKER_BUTTON.to_string()
}

fn is_mine_in(reactions: &[Reaction], id: ReactionId) -> bool {
    let mut candidates = reactions.iter();
    let found = candidates.find(|reaction| reaction.id == id);
    found.is_some_and(is_mine)
}

/// The reaction ids, one per line, so the list slides when they change.
fn layout_of(reactions: &[Reaction]) -> String {
    let ids: Vec<String> = reactions
        .iter()
        .map(|reaction| format!("{:?}", reaction.id))
        .collect();
    ids.join("\n")
}

#[component]
fn ReactionChip(
    reaction: Reaction,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<ReactionId>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = reaction.id;
    let kind = kind_of(id);
    let count = reaction.people_ids.len();
    let mine = is_mine(&reaction);
    let names = who_reacted_of(&reaction.people_ids);
    let who = capitalized(&names);
    let name = kind.label;
    let lowered = kind.label.to_lowercase();
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            Tooltip {
                TooltipTrigger {
                    plain: true,
                    aria_pressed: "{mine}",
                    aria_label: "{name}, {count}. {who}",
                    onclick: move |_| on_toggle.call(id),
                    class: chip_class_of(mine),
                    {glyph_of(id, "size-3.5")}
                    RollingCount { value: count }
                }
                TooltipContent { "{who} reacted with {lowered}" }
            }
        }
    }
}

#[component]
fn PickerButton(kind: ReactionKind, is_mine: bool, on_pick: EventHandler<ReactionId>) -> Element {
    let id = kind.id;
    rsx! {
        li {
            Tooltip {
                TooltipTrigger {
                    plain: true,
                    aria_pressed: "{is_mine}",
                    aria_label: kind.label,
                    onclick: move |_| on_pick.call(id),
                    class: picker_button_class_of(is_mine),
                    {glyph_of(id, "size-4")}
                }
                TooltipContent { "{kind.label}" }
            }
        }
    }
}

#[component]
fn ReactionPicker(reactions: Vec<Reaction>, on_pick: EventHandler<ReactionId>) -> Element {
    let mut is_open = use_signal(|| false);
    let pick = move |id: ReactionId| {
        on_pick.call(id);
        is_open.set(false);
    };
    let change_open = move |(open, _): (bool, OpenChangeReason)| is_open.set(open);
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger { class: PICKER_TRIGGER, aria_label: "Add a reaction",
                SmileIcon { class: "size-3.5" }
            }
            PopoverContent { side: Side::Top, align: Align::Start, class: "w-auto p-1",
                ul { class: "flex gap-0.5", aria_label: "Reactions",
                    for kind in KINDS {
                        PickerButton {
                            key: "{kind.label}",
                            kind,
                            is_mine: is_mine_in(&reactions, kind.id),
                            on_pick: pick,
                        }
                    }
                }
            }
        }
    }
}

/// A comment with reaction chips that count who reacted, and a picker to
/// add one; the chips open, close and slide into place.
#[component]
pub fn Comment03() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = chip_motion_of(reduce);
    let mut reactions = use_signal(first_reactions);
    let current = reactions();
    let slide = use_layout_slide();
    // Measures the chips before the list below changes the page.
    slide.follow(&layout_of(&current), &ENTER, reduce);
    let list = use_presence_list(
        &current,
        |reaction: &Reaction| reaction.id,
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    let toggle = move |id: ReactionId| {
        let next = toggled_reactions(&reactions.peek(), id);
        reactions.set(next);
    };
    let shown = comment();
    let words = shown.body.clone();
    rsx! {
        section { aria_label: "Comment with reactions", class: "w-full max-w-md",
            CommentBlock { comment: shown,
                p { class: "text-[13px] leading-5", "{words}" }
                ul {
                    aria_label: "Reactions",
                    class: "mt-2 flex flex-wrap items-center gap-1",
                    "data-ndekoui-slide": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    for row in rows {
                        ReactionChip {
                            key: "{row.key:?}",
                            reaction: row.item,
                            presence: row.presence,
                            motion,
                            on_toggle: toggle,
                        }
                    }
                    li {
                        ReactionPicker { reactions: current.clone(), on_pick: toggle }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
