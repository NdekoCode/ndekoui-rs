use gpui::Role;
use ndekoui_gpui::icons::{
    CircleCheckIcon, EyeIcon, HeartIcon, RocketIcon, SmileIcon, ThumbsUpIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::comment_model::{CommentItem, comment_of};
use super::parts::comment_parts::CommentBlock;
use super::parts::motion_parts::{ENTER, EXIT, RollingCount};
use super::parts::people::{CURRENT_USER_ID, is_current_user, person_of};

fn chip_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.94))
}

fn mine_chip_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .ring_color(theme().primary.opacity(0.3))
        .hover(|look| look.bg(theme().primary.opacity(0.15)))
        .dark(|look| look.bg(theme().primary.opacity(0.2)))
}

fn picker_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn picker_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.94))
}

fn mine_picker_button_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
}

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

fn glyph_of(id: ReactionId, look: Look) -> AnyElement {
    match id {
        ReactionId::Agree => ThumbsUpIcon::new().look(look).into_any_element(),
        ReactionId::Love => HeartIcon::new().look(look).into_any_element(),
        ReactionId::Done => CircleCheckIcon::new().look(look).into_any_element(),
        ReactionId::Looking => EyeIcon::new().look(look).into_any_element(),
        ReactionId::Ship => RocketIcon::new().look(look).into_any_element(),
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

fn chip_look_of(is_mine: bool) -> Look {
    if is_mine {
        return cn([chip_look(), mine_chip_look()]);
    }
    chip_look()
}

fn picker_button_look_of(is_mine: bool) -> Look {
    if is_mine {
        return cn([picker_button_look(), mine_picker_button_look()]);
    }
    picker_button_look()
}

fn is_mine_in(reactions: &[Reaction], id: ReactionId) -> bool {
    let mut candidates = reactions.iter();
    let found = candidates.find(|reaction| reaction.id == id);
    found.is_some_and(is_mine)
}

fn layout_of(reactions: &[Reaction]) -> String {
    let ids: Vec<String> = reactions
        .iter()
        .map(|reaction| format!("{:?}", reaction.id))
        .collect();
    ids.join("\n")
}

struct ReactionChip {
    key: Key,
    reaction: Reaction,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<ReactionId>,
}

component!(ReactionChip);

impl ReactionChip {
    #[track_caller]
    pub fn new(reaction: Reaction, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            reaction,
            presence,
            motion,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(ReactionId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ReactionChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            reaction,
            presence,
            motion,
            on_toggle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = reaction.id;
        let kind = kind_of(id);
        let count = reaction.people_ids.len();
        let mine = is_mine(&reaction);
        let names = who_reacted_of(&reaction.people_ids);
        let who = capitalized(&names);
        let name = kind.label;
        let lowered = kind.label.to_lowercase();
        div()
            .look(presence.look())
            .child(
                Tooltip::new()
                    .child(
                        TooltipTrigger::new()
                            .look(chip_look_of(mine))
                            .plain(true)
                            .aria_pressed(mine)
                            .aria_label(format!("{name}, {count}. {who}"))
                            .on_click({
                                let id = id.clone();
                                move |_| on_toggle.call(id)
                            })
                            .child(glyph_of(id, Look::new().size_3p5()))
                            .child(RollingCount::new().value(count)),
                    )
                    .child(TooltipContent::new().child(format!("{who} reacted with {lowered}"))),
            )
            .carried(presence)
    }
}

struct PickerButton {
    key: Key,
    kind: ReactionKind,
    is_mine: bool,
    on_pick: EventHandler<ReactionId>,
}

component!(PickerButton);

impl PickerButton {
    #[track_caller]
    pub fn new(kind: ReactionKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            is_mine: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_mine(mut self, is_mine: bool) -> Self {
        self.is_mine = is_mine;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ReactionId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for PickerButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            kind,
            is_mine,
            on_pick,
            ..
        } = self;

        let id = kind.id;
        div().child(
            Tooltip::new()
                .child(
                    TooltipTrigger::new()
                        .look(picker_button_look_of(is_mine))
                        .plain(true)
                        .aria_pressed(is_mine)
                        .aria_label(kind.label)
                        .on_click({
                            let id = id.clone();
                            move |_| on_pick.call(id)
                        })
                        .child(glyph_of(id, Look::new().size_4())),
                )
                .child(TooltipContent::new().child(kind.label)),
        )
    }
}

struct ReactionPicker {
    key: Key,
    reactions: Vec<Reaction>,
    on_pick: EventHandler<ReactionId>,
}

component!(ReactionPicker);

impl ReactionPicker {
    #[track_caller]
    pub fn new(reactions: Vec<Reaction>) -> Self {
        Self {
            key: Key::here(),
            reactions,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ReactionId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ReactionPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            reactions, on_pick, ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let pick = {
            let is_open = is_open.clone();
            move |id: ReactionId| {
                on_pick.call(id);
                is_open.set(false);
            }
        };
        let change_open = {
            let is_open = is_open.clone();
            move |(open, _): (bool, OpenChangeReason)| is_open.set(open)
        };
        Popover::new()
            .open(is_open())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(picker_trigger_look())
                    .aria_label("Add a reaction")
                    .child(SmileIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_auto().p_1())
                    .side(Side::Top)
                    .align(Align::Start)
                    .child(
                        div()
                            .look(Look::new().flex().gap_0p5())
                            .role(Role::List)
                            .aria_label("Reactions")
                            .children(KINDS.into_iter().map(|kind| {
                                PickerButton::new(kind)
                                    .key(kind.label)
                                    .is_mine(is_mine_in(&reactions, kind.id))
                                    .on_pick(pick.clone())
                            })),
                    ),
            )
    }
}

pub struct Comment03 {
    key: Key,
}

component!(Comment03);
ndekoui_gpui::default_new!(Comment03);

#[allow(dead_code)]
impl Comment03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = chip_motion_of(reduce);
        let reactions = use_signal(window, cx, first_reactions);
        let current = reactions();
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout_of(&current), &ENTER, reduce);
        let list = use_presence_list(
            window,
            cx,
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
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comment with reactions")
            .child(
                CommentBlock::new(shown)
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child(words),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_2().flex().flex_wrap().items_center().gap_1())
                            .role(Role::List)
                            .aria_label("Reactions")
                            .children(rows.into_iter().map(|row| {
                                ReactionChip::new(row.item, row.presence, motion)
                                    .key(format!("{:?}", row.key))
                                    .on_toggle(toggle)
                            }))
                            .child(
                                div().child(ReactionPicker::new(current.clone()).on_pick(toggle)),
                            ),
                    ),
            )
    }
}
