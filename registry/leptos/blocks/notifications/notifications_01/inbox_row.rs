use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArchiveIcon, CheckIcon, MailIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipTrigger,
    use_tooltip_handle,
};

use super::data::{InboxItem, PEOPLE, Person, TEAM_KEY};
use super::inbox_glyphs::{IssueTypeGem, SenderAvatar};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

/// The spring AnimatedSize resizes with. It starts from rest, so the fade
/// leads and the freed space closes after it at the pace the list follows,
/// instead of snapping shut.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ENTER_OPACITY: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT_OPACITY: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const FADE_ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ENTER_OPACITY),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(EXIT_OPACITY),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_ENTER,
    delay: 0.0,
    exit_transition: FADE_EXIT,
    exit_delay: 0.0,
};

const ACTION_BUTTON: &str = "inline-flex size-6 cursor-pointer items-center justify-center rounded-md text-muted-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25";

const TITLE: &str = "truncate text-[13px] font-medium";

/// The action a row's button hands to the row's tooltip, whose label
/// follows the row's read state.
#[derive(Clone, Copy, PartialEq)]
enum RowAction {
    ReadToggle,
    Archive,
}

fn row_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn sender_of(item: &InboxItem) -> Person {
    let found = PEOPLE.iter().find(|person| person.id == item.sender_id);
    let Some(found) = found else {
        return PEOPLE[0];
    };
    *found
}

fn read_toggle_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn hint_label_of(action: RowAction, is_unread: bool) -> &'static str {
    if action == RowAction::Archive {
        return "Archive";
    }
    read_toggle_label_of(is_unread)
}

fn first_name_of(name: &str) -> &str {
    let mut words = name.split(' ');
    let first = words.next();
    first.unwrap_or_default()
}

fn event_line_of(sender_name: &str, item: &InboxItem) -> String {
    let first_name = first_name_of(sender_name);
    let Some(excerpt) = item.excerpt else {
        return format!("{first_name} {}", item.event);
    };
    format!("{first_name} {}: {excerpt}", item.event)
}

fn title_tone_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "";
    }
    "text-muted-foreground"
}

fn is_unread_in(items: &[InboxItem], item_id: &str) -> Option<bool> {
    let found = items.iter().find(|item| item.id == item_id);
    found.map(|item| item.is_unread)
}

/// The row's read state, kept at its last value once the row has left the
/// list, as React keeps a leaving row's last props.
fn kept_unread_of(found: Option<bool>, previous: Option<&bool>) -> bool {
    if let Some(found) = found {
        return found;
    }
    let Some(previous) = previous else {
        return false;
    };
    *previous
}

fn read_glyph_of(is_unread: bool) -> AnyView {
    if is_unread {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <MailIcon class="size-3.5" /> }.into_any()
}

/// One notification: the sender, the task and what happened, opening on a
/// press, with read and archive actions that show on hover or focus. It
/// folds open as it arrives and closed as it is archived.
#[component]
pub fn InboxRow(
    item: InboxItem,
    presence: PresenceRow,
    #[prop(into)] items: Signal<Vec<InboxItem>>,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let item_id = item.id;
    let is_unread = Memo::new(move |previous: Option<&bool>| {
        let found = items.with(|all| is_unread_in(all, item_id));
        kept_unread_of(found, previous)
    });
    let sender = sender_of(&item);
    let key = format!("{TEAM_KEY}-{}", item.task_number);
    let event_line = event_line_of(sender.name, &item);
    let action_hint = use_tooltip_handle::<RowAction>();
    let read_label = move || read_toggle_label_of(is_unread.get());
    let title_class = move || {
        let tone = title_tone_of(is_unread.get());
        cn(&[TITLE, tone])
    };
    let open = move |_: leptos::ev::MouseEvent| on_open.run(item_id);
    let toggle_read = Callback::new(move |_: leptos::ev::MouseEvent| on_toggle_read.run(item_id));
    let archive = Callback::new(move |_: leptos::ev::MouseEvent| on_archive.run(item_id));
    let hint = move || {
        let action = action_hint.payload();
        action.map(|action| hint_label_of(action, is_unread.get()))
    };
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="group/row hover:bg-foreground/[0.03] focus-within:bg-foreground/[0.03] relative flex items-start gap-3 rounded-lg px-2.5 py-2.5">
                <Show when=move || is_unread.get()>
                    <span
                        aria-hidden="true"
                        class="bg-primary absolute start-1 top-[1.15rem] size-1.5 rounded-full"
                    ></span>
                </Show>
                <SenderAvatar person=sender kind=item.kind />
                <button
                    type="button"
                    on:click=open
                    class="focus-visible:after:ring-ring/25 min-w-0 flex-1 cursor-pointer text-left outline-none after:absolute after:inset-0 after:rounded-lg focus-visible:after:ring-[3px]"
                >
                    <span class="flex min-w-0 items-center gap-1.5">
                        <IssueTypeGem issue_type=item.task_type />
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {key}
                        </span>
                        <span class=title_class>{item.task_title}</span>
                    </span>
                    <span class="text-muted-foreground mt-0.5 line-clamp-1 block text-xs">
                        <span aria-hidden="true" class="hidden pointer-coarse:inline">
                            {item.age}
                            " · "
                        </span>
                        {event_line}
                    </span>
                    <span class="sr-only">
                        ", "
                        {item.age}
                        <Show when=move || is_unread.get()>", unread"</Show>
                    </span>
                </button>
                <span class="relative z-10 flex h-5 shrink-0 items-center">
                    <span
                        aria-hidden="true"
                        class="text-muted-foreground text-xs tabular-nums transition-opacity duration-150 group-focus-within/row:opacity-0 group-hover/row:opacity-0 pointer-coarse:hidden"
                    >
                        {item.age}
                    </span>
                    <span class="absolute end-0 flex items-center gap-0.5 opacity-0 transition-opacity duration-150 group-focus-within/row:opacity-100 group-hover/row:opacity-100 pointer-coarse:static pointer-coarse:opacity-100">
                        <TooltipTrigger
                            handle=action_hint
                            payload=TooltipPayload::new(RowAction::ReadToggle)
                            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                            attr:aria-label=read_label
                            on_click=toggle_read
                            class=ACTION_BUTTON
                        >
                            {move || read_glyph_of(is_unread.get())}
                        </TooltipTrigger>
                        <TooltipTrigger
                            handle=action_hint
                            payload=TooltipPayload::new(RowAction::Archive)
                            close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                            attr:aria-label="Archive"
                            on_click=archive
                            class=ACTION_BUTTON
                        >
                            <ArchiveIcon class="size-3.5" />
                        </TooltipTrigger>
                        <Tooltip handle=action_hint>
                            <TooltipContent glide=true>{hint}</TooltipContent>
                        </Tooltip>
                    </span>
                </span>
            </div>
        </li>
    }
}
