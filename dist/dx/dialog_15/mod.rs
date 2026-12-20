use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
    InitialFocusTarget, InteractionType,
};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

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

fn copy_glyph_icon(key: &str) -> Element {
    match key {
        "copied" => rsx! {
            CheckIcon { class: "text-success-foreground" }
        },
        _ => rsx! {
            CopyIcon {}
        },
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

fn set_email(rows: &mut [InviteRow], row_id: u32, email: String) {
    let row = rows.iter_mut().find(|row| row.id == row_id);
    let Some(row) = row else {
        return;
    };
    row.email = email;
}

/// The id the input of the last row takes, for the dialog to focus it, or
/// none for the other rows.
fn last_row_id_of(index: usize, row_count: usize, last_input_id: &str) -> Option<String> {
    let is_last_row = index + 1 == row_count;
    if !is_last_row {
        return None;
    }
    Some(last_input_id.to_string())
}

/// An invite dialog: email fields that grow by one, a submit button whose
/// label turns into the count sent, and a link to copy.
#[component]
pub fn Dialog15() -> Element {
    let id = use_id();
    let emails_label_id = format!("{id}-emails");
    let link_id = format!("{id}-link");
    let last_input_id = format!("{id}-last-email");
    let mut rows = use_signal(initial_rows);
    let mut is_copied = use_signal(|| false);
    let mut submit_state = use_signal(|| SubmitState::Idle);
    let mut added_row_count = use_signal(|| 0_usize);
    let filled_count = rows.with(|current| filled_count_of(current));
    let submit_view = submit_view_of(submit_state(), filled_count);
    let is_locked = submit_state() != SubmitState::Idle;
    let has_no_email = filled_count == 0;
    let is_submit_blocked = is_locked || has_no_email;
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&trigger_look]);
    let copy_class = copy_button_class();
    let copy_label = copy_label_of(is_copied());
    let focus_id = last_input_id.clone();
    let focus_last_input = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_id.clone();
        InitialFocusTarget::Element(target_id)
    });
    let reset_on_open = move |open: bool| {
        if open {
            submit_state.set(SubmitState::Idle);
        }
    };
    let send_invites = move |event: FormEvent| {
        event.prevent_default();
        if is_submit_blocked {
            return;
        }
        submit_state.set(SubmitState::Sending);
    };
    let add_row = move |_| {
        rows.with_mut(|current| {
            let next_id = next_row_id_of(current);
            let new_row = InviteRow {
                id: next_id,
                email: String::new(),
            };
            current.push(new_row);
        });
        added_row_count.with_mut(|count| *count += 1);
    };
    let copy_link = move |_| {
        spawn(async move {
            let has_written = write_text(INVITE_LINK.to_string()).await;
            if !has_written {
                is_copied.set(false);
                return;
            }
            is_copied.set(true);
        });
    };
    use_cleanup_effect(move || {
        if submit_state() != SubmitState::Sending {
            return;
        }
        let timeout = start_timeout(
            move || submit_state.set(SubmitState::Sent),
            SENDING_DURATION_MS,
        );
        on_cleanup(move || timeout.clear());
    });
    use_cleanup_effect(move || {
        if !is_copied() {
            return;
        }
        let timeout = start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    rsx! {
        Dialog { on_open_change: reset_on_open,
            DialogTrigger { class: trigger_class, "Invite teammates" }
            DialogContent { initial_focus: focus_last_input,
                div { class: "flex flex-col gap-4",
                    span { aria_hidden: "true", class: ICON_TILE,
                        UserRoundPlusIcon { class: "size-5" }
                    }
                    DialogHeader {
                        DialogTitle { "Invite teammates" }
                        DialogDescription {
                            "People you invite join Fernhill Studio and see every project shared with the team."
                        }
                    }
                }
                form { class: "flex flex-col gap-5", onsubmit: send_invites,
                    div { class: "flex flex-col gap-2",
                        span {
                            id: "{emails_label_id}",
                            class: "text-foreground text-[13px] leading-none font-medium",
                            "Invite by email"
                        }
                        div {
                            role: "group",
                            aria_labelledby: "{emails_label_id}",
                            class: "-my-1 flex flex-col",
                            InviteList {
                                rows,
                                is_locked,
                                added_row_count: added_row_count(),
                                last_input_id,
                            }
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "-ms-2.5 w-fit",
                            disabled: is_locked,
                            onclick: add_row,
                            PlusIcon { class: "opacity-60" }
                            "Add another"
                        }
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Lg,
                        class: "w-full data-disabled:opacity-100",
                        disabled: is_submit_blocked,
                        focusable_when_disabled: true,
                        SubmitContent { view: submit_view }
                    }
                }
                div { class: "mt-2 grid gap-2",
                    Label { r#for: "{link_id}", "Invite with a link" }
                    div { class: "relative",
                        Input {
                            id: "{link_id}",
                            readonly: true,
                            default_value: INVITE_LINK,
                            class: "pe-9",
                        }
                        Tooltip {
                            TooltipTrigger {
                                delay: 0u32,
                                class: copy_class,
                                onclick: copy_link,
                                button_disabled: is_copied(),
                                focusable_when_disabled: true,
                                aria_label: "{copy_label}",
                                CopyGlyph { is_copied: is_copied() }
                            }
                            TooltipContent { "Copy invite link" }
                        }
                    }
                }
            }
        }
    }
}

/// The email fields, each opening its height as it comes.
#[component]
fn InviteList(
    rows: Signal<Vec<InviteRow>>,
    is_locked: bool,
    added_row_count: usize,
    last_input_id: String,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_variants_of(should_reduce_motion());
    let current_rows = rows();
    let row_count = current_rows.len();
    let list = use_presence_list(&current_rows, |row: &InviteRow| row.id, PresenceMode::Sync);
    let drawn_rows = list.rows();
    rsx! {
        for (index, row) in drawn_rows.into_iter().enumerate() {
            InviteInput {
                key: "{row.key}",
                row: row.item,
                index,
                input_id: last_row_id_of(index, row_count, &last_input_id),
                added_row_count,
                presence: row.presence,
                motion: row_motion,
                is_locked,
                rows,
            }
        }
    }
}

/// One email field, entering its place. The input of the last row takes
/// the focus as it mounts once "Add another" has made rows.
#[component]
fn InviteInput(
    row: InviteRow,
    index: usize,
    input_id: Option<String>,
    added_row_count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_locked: bool,
    mut rows: Signal<Vec<InviteRow>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let position = index + 1;
    let label = format!("Email {position}");
    let row_id = row.id;
    let is_last_row = input_id.is_some();
    let has_added_rows = added_row_count > 0;
    let takes_focus = is_last_row && has_added_rows;
    let change_email = move |email: String| {
        rows.with_mut(|current| set_email(current, row_id, email));
    };
    let focus_on_mount = move |event: MountedEvent| {
        if !takes_focus {
            return;
        }
        spawn(async move {
            let _ = event.data().set_focus(true).await;
        });
    };
    rsx! {
        div {
            class: "-mx-1 overflow-hidden px-1 py-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Input {
                id: input_id,
                r#type: "email",
                aria_label: "{label}",
                placeholder: "teammate@fernhill.studio",
                value: row.email,
                readonly: is_locked,
                on_value_change: change_email,
                onmounted: focus_on_mount,
            }
        }
    }
}

/// The copy button's glyph: a copy icon that turns into a check.
#[component]
fn CopyGlyph(is_copied: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let glyph_motion = glyph_variants_of(should_reduce_motion());
    let glyph = copy_glyph_of(is_copied);
    let glyphs = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let glyph_rows = glyphs.rows();
    rsx! {
        for row in glyph_rows {
            GlyphRow {
                key: "{row.key}",
                glyph: row.item,
                presence: row.presence,
                motion: glyph_motion,
            }
        }
    }
}

/// One glyph of the swap, entering and leaving its place.
#[component]
fn GlyphRow(glyph: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {copy_glyph_icon(glyph)}
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
