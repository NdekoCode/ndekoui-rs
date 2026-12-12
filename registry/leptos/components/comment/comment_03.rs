use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CircleCheckIcon, EyeIcon, HeartIcon, RocketIcon, SmileIcon, ThumbsUpIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::comment_model::{CommentItem, comment_of};
use super::parts::comment_parts::CommentBlock;
use super::parts::motion_parts::{ENTER, EXIT, RollingCount};
use super::parts::people::{CURRENT_USER_ID, is_current_user, person_of};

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

#[derive(Clone, Copy)]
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

fn glyph_of(id: ReactionId, class: &'static str) -> AnyView {
    match id {
        ReactionId::Agree => view! { <ThumbsUpIcon class=class /> }.into_any(),
        ReactionId::Love => view! { <HeartIcon class=class /> }.into_any(),
        ReactionId::Done => view! { <CircleCheckIcon class=class /> }.into_any(),
        ReactionId::Looking => view! { <EyeIcon class=class /> }.into_any(),
        ReactionId::Ship => view! { <RocketIcon class=class /> }.into_any(),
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

/// The reaction `id` names, or the one the chip showed last once it is gone.
fn held_reaction_of(
    previous: Option<&Reaction>,
    reactions: &[Reaction],
    id: ReactionId,
) -> Reaction {
    let mut candidates = reactions.iter();
    let found = candidates.find(|reaction| reaction.id == id);
    if let Some(reaction) = found {
        return reaction.clone();
    }
    let gone = Reaction {
        id,
        people_ids: Vec::new(),
    };
    previous.cloned().unwrap_or(gone)
}

fn is_mine_in(reactions: &[Reaction], id: ReactionId) -> bool {
    let mut candidates = reactions.iter();
    let found = candidates.find(|reaction| reaction.id == id);
    found.is_some_and(is_mine)
}

#[component]
fn ReactionChip(
    id: ReactionId,
    reactions: RwSignal<Vec<Reaction>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_toggle: Callback<ReactionId>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let kind = kind_of(id);
    let reaction = Memo::new(move |previous: Option<&Reaction>| {
        reactions.with(|reactions| held_reaction_of(previous, reactions, id))
    });
    let count = Signal::derive(move || reaction.with(|reaction| reaction.people_ids.len()));
    let mine = Signal::derive(move || reaction.with(is_mine));
    let who = Signal::derive(move || {
        let names = reaction.with(|reaction| who_reacted_of(&reaction.people_ids));
        capitalized(&names)
    });
    let label = move || {
        let who = who.get();
        let total = count.get();
        let name = kind.label;
        format!("{name}, {total}. {who}")
    };
    let tip = move || {
        let lowered = kind.label.to_lowercase();
        let who = who.get();
        format!("{who} reacted with {lowered}")
    };
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <Tooltip>
                <TooltipTrigger
                    plain=true
                    attr:aria-pressed=move || mine.get().to_string()
                    attr:aria-label=label
                    on_click=move |_| on_toggle.run(id)
                    class=Signal::derive(move || chip_class_of(mine.get()))
                >
                    {glyph_of(id, "size-3.5")}
                    <RollingCount value=count />
                </TooltipTrigger>
                <TooltipContent>{tip}</TooltipContent>
            </Tooltip>
        </li>
    }
}

#[component]
fn PickerButton(
    kind: ReactionKind,
    reactions: RwSignal<Vec<Reaction>>,
    on_pick: Callback<ReactionId>,
) -> impl IntoView {
    let id = kind.id;
    let mine = Signal::derive(move || reactions.with(|reactions| is_mine_in(reactions, id)));
    view! {
        <li>
            <Tooltip>
                <TooltipTrigger
                    plain=true
                    attr:aria-pressed=move || mine.get().to_string()
                    attr:aria-label=kind.label
                    on_click=move |_| on_pick.run(id)
                    class=Signal::derive(move || picker_button_class_of(mine.get()))
                >
                    {glyph_of(id, "size-4")}
                </TooltipTrigger>
                <TooltipContent>{kind.label}</TooltipContent>
            </Tooltip>
        </li>
    }
}

#[component]
fn ReactionPicker(
    reactions: RwSignal<Vec<Reaction>>,
    on_pick: Callback<ReactionId>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let pick = Callback::new(move |id: ReactionId| {
        on_pick.run(id);
        is_open.set(false);
    });
    let change_open = move |(open, _): (bool, OpenChangeReason)| is_open.set(open);
    let buttons = move || {
        KINDS
            .into_iter()
            .map(|kind| view! { <PickerButton kind=kind reactions=reactions on_pick=pick /> })
            .collect_view()
    };
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=PICKER_TRIGGER attr:aria-label="Add a reaction">
                <SmileIcon class="size-3.5" />
            </PopoverTrigger>
            <PopoverContent side=Side::Top align=Align::Start class="w-auto p-1">
                <ul class="flex gap-0.5" aria-label="Reactions">
                    {buttons}
                </ul>
            </PopoverContent>
        </Popover>
    }
}

/// A comment with reaction chips that count who reacted, and a picker to
/// add one; the chips open, close and slide into place.
#[component]
pub fn Comment03() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || chip_motion_of(should_reduce_motion.get()));
    let reactions = RwSignal::new(first_reactions());
    let drawn = RwSignal::new(reactions.get_untracked());
    let slide = use_layout_slide();
    // Effects run after mount, and never on the server. The chips are
    // measured before the page shows the new list, then slide there.
    Effect::new(move |_| {
        let next = reactions.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(ENTER, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |reaction: &Reaction| reaction.id,
        PresenceMode::PopLayout,
    );
    let toggle = Callback::new(move |id: ReactionId| {
        reactions.update(|current| *current = toggled_reactions(current, id));
    });
    let words = comment().body;
    view! {
        <section aria-label="Comment with reactions" class="w-full max-w-md">
            <CommentBlock comment=comment()>
                <p class="text-[13px] leading-5">{words}</p>
                <ul
                    aria-label="Reactions"
                    class="mt-2 flex flex-wrap items-center gap-1"
                    node_ref=slide.node()
                >
                    <For each=move || rows.rows() key=|row| row.key let:row>
                        <ReactionChip
                            id=row.key
                            reactions=reactions
                            presence=row.presence
                            motion=motion
                            on_toggle=toggle
                        />
                    </For>
                    <li>
                        <ReactionPicker reactions=reactions on_pick=toggle />
                    </li>
                </ul>
            </CommentBlock>
        </section>
    }
}
