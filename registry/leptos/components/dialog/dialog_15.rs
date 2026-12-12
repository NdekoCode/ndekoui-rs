use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
    InitialFocusTarget, InteractionType,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

/// One email field of the invite list.
#[derive(Clone, PartialEq)]
struct InviteRow {
    id: u32,
    email: String,
}

const INVITE_LINK: &str = "https://acme.example/join/k7p2m9";

const COPIED_RESET_MS: u64 = 1500;

const SENDING_DURATION_MS: u64 = 1000;

const ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const COPY_BUTTON: &str =
    "text-muted-foreground absolute inset-y-0 end-0.5 my-auto data-disabled:opacity-100";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ROW_TRANSITION: Transition = Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ROW_TRANSITION,
    delay: 0.0,
    exit_transition: ROW_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ROW_TRANSITION,
    delay: 0.0,
    exit_transition: ROW_TRANSITION,
    exit_delay: 0.0,
};

const GLYPH_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const GLYPH_VARIANTS: PresenceMotion = PresenceMotion {
    initial: GLYPH_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: GLYPH_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const GLYPH_FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn initial_rows() -> Vec<InviteRow> {
    vec![
        InviteRow {
            id: 1,
            email: "kofi@fernhill.studio".to_string(),
        },
        InviteRow {
            id: 2,
            email: "lena@fernhill.studio".to_string(),
        },
        InviteRow {
            id: 3,
            email: String::new(),
        },
    ]
}

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE_VARIANTS;
    }
    ROW_VARIANTS
}

fn glyph_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return GLYPH_FADE_VARIANTS;
    }
    GLYPH_VARIANTS
}

fn sent_label_of(count: usize) -> String {
    if count == 1 {
        return "1 invite sent".to_string();
    }
    format!("{count} invites sent")
}

/// What the submit button shows in each state.
fn submit_view_of(state: SubmitState, filled_count: usize) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Sending invites…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: sent_label_of(filled_count),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Send invites".to_string(),
        },
    }
}

fn is_filled(row: &InviteRow) -> bool {
    let email = row.email.trim();
    !email.is_empty()
}

fn filled_count_of(rows: &[InviteRow]) -> usize {
    let filled = rows.iter().filter(|row| is_filled(row));
    filled.count()
}

fn copy_glyph_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "copied";
    }
    "copy"
}

fn copy_glyph_icon(key: &str) -> AnyView {
    match key {
        "copied" => view! { <CheckIcon class="text-success-foreground" /> }.into_any(),
        _ => view! { <CopyIcon /> }.into_any(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy invite link"
}

fn copy_button_class() -> String {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    cn(&[&look, COPY_BUTTON])
}

fn next_row_id_of(rows: &[InviteRow]) -> u32 {
    let ids = rows.iter().map(|row| row.id);
    let highest_id = ids.max().unwrap_or(0);
    highest_id + 1
}

fn index_of(rows: &[InviteRow], row_id: u32) -> usize {
    let position = rows.iter().position(|row| row.id == row_id);
    position.unwrap_or_default()
}

fn email_of(rows: &[InviteRow], row_id: u32) -> String {
    let row = rows.iter().find(|row| row.id == row_id);
    let Some(row) = row else {
        return String::new();
    };
    row.email.clone()
}

fn set_email(rows: &mut [InviteRow], row_id: u32, email: String) {
    let row = rows.iter_mut().find(|row| row.id == row_id);
    let Some(row) = row else {
        return;
    };
    row.email = email;
}

/// The shared ref for the input of the last row, else a ref of its own.
fn last_row_ref_of(
    index: usize,
    row_count: usize,
    last_input_ref: NodeRef<leptos::html::Input>,
) -> NodeRef<leptos::html::Input> {
    let is_last_row = index + 1 == row_count;
    if is_last_row {
        return last_input_ref;
    }
    NodeRef::new()
}

/// An invite dialog: email fields that grow by one, a submit button whose
/// label turns into the count sent, and a link to copy.
#[component]
pub fn Dialog15() -> impl IntoView {
    let id = use_id();
    let emails_label_id = format!("{id}-emails");
    let link_id = format!("{id}-link");
    let rows = RwSignal::new(initial_rows());
    let is_copied = RwSignal::new(false);
    let submit_state = RwSignal::new(SubmitState::Idle);
    let added_row_count = RwSignal::new(0_usize);
    let last_input_ref = NodeRef::<leptos::html::Input>::new();
    let filled_count = Signal::derive(move || rows.with(|current| filled_count_of(current)));
    let submit_view = Signal::derive(move || {
        let state = submit_state.get();
        let count = filled_count.get();
        submit_view_of(state, count)
    });
    let is_locked = Signal::derive(move || submit_state.get() != SubmitState::Idle);
    let is_submit_blocked = Signal::derive(move || {
        let is_busy = is_locked.get();
        let has_no_email = filled_count.get() == 0;
        is_busy || has_no_email
    });
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&trigger_look]);
    let focus_last_input = Callback::new(move |_: Option<InteractionType>| {
        let Some(input) = last_input_ref.get_untracked() else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(input.into())
    });
    let reset_on_open = move |open: bool| {
        if open {
            submit_state.set(SubmitState::Idle);
        }
    };
    let send_invites = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if is_submit_blocked.get_untracked() {
            return;
        }
        submit_state.set(SubmitState::Sending);
    };
    let add_row = move |_| {
        rows.update(|current| {
            let next_id = next_row_id_of(current);
            let new_row = InviteRow {
                id: next_id,
                email: String::new(),
            };
            current.push(new_row);
        });
        added_row_count.update(|count| *count += 1);
    };
    let copy_link = move |_| {
        spawn_local(async move {
            let has_written = write_text(INVITE_LINK).await;
            if !has_written {
                is_copied.set(false);
                return;
            }
            is_copied.set(true);
        });
    };
    // Effects run after mount, and never on the server. The row that "Add
    // another" makes hands its input to the ref as it mounts: that input
    // takes the focus then.
    Effect::new(move |_| {
        let Some(input) = last_input_ref.get() else {
            return;
        };
        let has_added_rows = added_row_count.get_untracked() > 0;
        if !has_added_rows {
            return;
        }
        let _ = input.focus();
    });
    Effect::new(move |_| {
        if submit_state.get() != SubmitState::Sending {
            return;
        }
        let timeout = start_timeout(
            move || submit_state.set(SubmitState::Sent),
            SENDING_DURATION_MS,
        );
        on_cleanup(move || timeout.clear());
    });
    Effect::new(move |_| {
        if !is_copied.get() {
            return;
        }
        let timeout = start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <Dialog on_open_change=reset_on_open>
            <DialogTrigger class=trigger_class>"Invite teammates"</DialogTrigger>
            <DialogContent initial_focus=focus_last_input>
                <div class="flex flex-col gap-4">
                    <span aria-hidden="true" class=ICON_TILE>
                        <UserRoundPlusIcon class="size-5" />
                    </span>
                    <DialogHeader>
                        <DialogTitle>"Invite teammates"</DialogTitle>
                        <DialogDescription>
                            "People you invite join Fernhill Studio and see every project shared with the team."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-5" on:submit=send_invites>
                    <div class="flex flex-col gap-2">
                        <span
                            id=emails_label_id.clone()
                            class="text-foreground text-[13px] leading-none font-medium"
                        >
                            "Invite by email"
                        </span>
                        <div
                            role="group"
                            aria-labelledby=emails_label_id.clone()
                            class="-my-1 flex flex-col"
                        >
                            <InviteList
                                rows=rows
                                is_locked=is_locked
                                last_input_ref=last_input_ref
                            />
                        </div>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="-ms-2.5 w-fit"
                            disabled=is_locked
                            on_click=add_row
                        >
                            <PlusIcon class="opacity-60" />
                            "Add another"
                        </Button>
                    </div>
                    <Button
                        r#type="submit"
                        size=ButtonSize::Lg
                        class="w-full data-disabled:opacity-100"
                        disabled=is_submit_blocked
                        focusable_when_disabled=true
                    >
                        <SubmitContent view=submit_view />
                    </Button>
                </form>
                <div class="mt-2 grid gap-2">
                    <Label attr:r#for=link_id.clone()>"Invite with a link"</Label>
                    <div class="relative">
                        <Input
                            id=link_id.clone()
                            attr:readonly=true
                            default_value=INVITE_LINK
                            class="pe-9"
                        />
                        <Tooltip>
                            <TooltipTrigger
                                delay=0u32
                                class=copy_button_class()
                                on_click=copy_link
                                button_disabled=is_copied
                                focusable_when_disabled=true
                                attr:aria-label=move || copy_label_of(is_copied.get())
                            >
                                <CopyGlyph is_copied=is_copied />
                            </TooltipTrigger>
                            <TooltipContent>"Copy invite link"</TooltipContent>
                        </Tooltip>
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    }
}

/// The email fields, each opening its height as it comes.
#[component]
fn InviteList(
    rows: RwSignal<Vec<InviteRow>>,
    is_locked: Signal<bool>,
    last_input_ref: NodeRef<leptos::html::Input>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let list = use_presence_list(rows, |row: &InviteRow| row.id, PresenceMode::Sync);
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <InviteInput
                row_id=row.key
                presence=row.presence
                motion=row_motion
                rows=rows
                is_locked=is_locked
                last_input_ref=last_input_ref
            />
        </For>
    }
}

/// One email field, entering its place. Its email and its position come
/// from the rows, as the list keeps a row drawn while its email changes.
#[component]
fn InviteInput(
    row_id: u32,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    rows: RwSignal<Vec<InviteRow>>,
    is_locked: Signal<bool>,
    last_input_ref: NodeRef<leptos::html::Input>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let index = rows.with_untracked(|current| index_of(current, row_id));
    let row_count = rows.with_untracked(Vec::len);
    let input_ref = last_row_ref_of(index, row_count, last_input_ref);
    let position = index + 1;
    let label = format!("Email {position}");
    let value = Signal::derive(move || rows.with(|current| email_of(current, row_id)));
    let change_email = move |email: String| {
        rows.update(|current| set_email(current, row_id, email));
    };
    view! {
        <div
            class="-mx-1 overflow-hidden px-1 py-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <Input
                node_ref=input_ref
                attr:r#type="email"
                attr:aria-label=label
                attr:placeholder="teammate@fernhill.studio"
                value=value
                attr:readonly=move || is_locked.get()
                on_value_change=change_email
            />
        </div>
    }
}

/// The copy button's glyph: a copy icon that turns into a check.
#[component]
fn CopyGlyph(#[prop(into)] is_copied: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let glyph_motion = Signal::derive(move || glyph_variants_of(should_reduce_motion.get()));
    let glyph = Signal::derive(move || copy_glyph_of(is_copied.get()));
    let glyphs = use_swap(glyph, |glyph: &&'static str| *glyph);
    view! {
        <For each=move || glyphs.rows() key=|row| row.key let:row>
            <GlyphRow glyph=row.item presence=row.presence motion=glyph_motion />
        </For>
    }
}

/// One glyph of the swap, entering and leaving its place.
#[component]
fn GlyphRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {copy_glyph_icon(glyph)}
        </span>
    }
}
