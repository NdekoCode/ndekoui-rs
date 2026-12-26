use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FilesIcon, MailPlusIcon, SendIcon, XIcon};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ENTER, OrgRole, PANEL_FOOT, RoleSelect, is_email,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::textarea::Textarea;

const SEND_MS: u64 = 1300;

const TEAM_EMAILS: [&str; 2] = ["oskar@fernhollow.example", "priya@fernhollow.example"];

const SAMPLE_LIST: &str = "Tomas Reyle <tomas@fernhollow.example>, amara@fernhollow.example; juno.hask@quillmoor.example\npriya@fernhollow.example\nlena@fernhollow\ntomas@fernhollow.example";

const LINE: &str =
    "flex min-h-11 flex-wrap items-center gap-x-2 gap-y-1 px-4 py-1.5 sm:flex-nowrap sm:px-5";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Ready,
    OnTeam,
    Broken,
}

#[derive(Clone, PartialEq, Eq)]
struct Entry {
    email: String,
    role: OrgRole,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Sending,
    Sent(usize),
}

fn verdict_of(email: &str) -> Verdict {
    if !is_email(email) {
        return Verdict::Broken;
    }
    if TEAM_EMAILS.contains(&email) {
        return Verdict::OnTeam;
    }
    Verdict::Ready
}

fn address_in(chunk: &str) -> Vec<String> {
    let after_open = chunk.split_once('<').map(|(_, rest)| rest);
    let bracketed = after_open.and_then(|rest| rest.split_once('>'));
    if let Some((address, _)) = bracketed {
        return vec![address.trim().to_lowercase()];
    }
    chunk.split_whitespace().map(str::to_lowercase).collect()
}

fn addresses_of(text: &str) -> Vec<String> {
    let chunks = text.split([',', ';', '\n']);
    chunks.flat_map(address_in).collect()
}

fn with_added(entries: &[Entry], text: &str, role: OrgRole) -> Vec<Entry> {
    let mut next = entries.to_vec();
    for email in addresses_of(text) {
        let is_listed = next.iter().any(|entry| entry.email == email);
        if !is_listed {
            next.push(Entry { email, role });
        }
    }
    next
}

fn added_line_of(typed: usize, added: usize) -> String {
    if typed == 0 {
        return "Type or paste at least one email".to_string();
    }
    let repeated = typed.saturating_sub(added);
    let added_text = count_of(added, "address added", Some("addresses added"));
    if repeated == 0 {
        return added_text;
    }
    let repeated_text = count_of(repeated, "repeat skipped", Some("repeats skipped"));
    format!("{added_text}, {repeated_text}")
}

fn ready_count_of(entries: &[Entry]) -> usize {
    let ready = entries
        .iter()
        .filter(|entry| verdict_of(&entry.email) == Verdict::Ready);
    ready.count()
}

fn kept_count_of(entries: &[Entry]) -> usize {
    entries.len() - ready_count_of(entries)
}

fn send_labels_of(ready: usize) -> MorphLabels {
    let invitations = count_of(ready, "invitation", None);
    let idle = format!("Send {invitations}");
    MorphLabels::new(idle, "Sending", "Sent")
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Sending {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn left_out_line_of(entries: &[Entry]) -> String {
    let kept = kept_count_of(entries);
    if kept == 0 {
        return "Everyone on the list gets an email".to_string();
    }
    count_of(kept, "address is left out", Some("addresses are left out"))
}

fn role_of(entries: &[Entry], email: &str) -> OrgRole {
    let entry = entries.iter().find(|entry| entry.email == email);
    entry.map_or(OrgRole::Member, |entry| entry.role)
}

#[component]
fn EntryLine(entry: Entry, entries: RwSignal<Vec<Entry>>) -> impl IntoView {
    let verdict = verdict_of(&entry.email);
    let email = StoredValue::new(entry.email.clone());
    let role = Signal::derive(move || {
        email.with_value(|email| entries.with(|entries| role_of(entries, email)))
    });
    let change_role = move |picked: OrgRole| {
        let email = email.get_value();
        entries.update(|entries| {
            for listed in entries.iter_mut() {
                if listed.email == email {
                    listed.role = picked;
                }
            }
        });
    };
    let remove = move |_: ev::MouseEvent| {
        let email = email.get_value();
        entries.update(|entries| entries.retain(|listed| listed.email != email));
    };
    let state = match verdict {
        Verdict::Ready => view! {
            <RoleSelect
                value=role
                label=format!("Role of {}", entry.email)
                on_value_change=change_role
            />
        }
        .into_any(),
        Verdict::OnTeam => {
            view! { <Badge variant=BadgeVariant::Secondary>"Already a member"</Badge> }.into_any()
        }
        Verdict::Broken => {
            view! { <Badge variant=BadgeVariant::Destructive>"Not an email"</Badge> }.into_any()
        }
    };
    view! {
        <li class=cn(&[LINE, ENTER])>
            <span class="min-w-0 flex-1 basis-40 truncate" title=entry.email.clone()>
                {entry.email.clone()}
            </span>
            {state}
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground"
                attr:aria-label=format!("Remove {}", entry.email)
                on_click=remove
            >
                <XIcon class="size-3.5" />
            </Button>
        </li>
    }
}

#[component]
pub fn AuthKit28() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let role = RwSignal::new(OrgRole::Member);
    let entries = RwSignal::new(Vec::<Entry>::new());
    let notice = RwSignal::new(String::new());
    let phase = RwSignal::new(Phase::Editing);
    let timeouts = use_timeouts();
    let draft_text = Signal::derive(move || draft.get());
    let ready = Memo::new(move |_| entries.with(|entries| ready_count_of(entries)));
    let has_entries = move || entries.with(|entries| !entries.is_empty());
    let is_blocked = Signal::derive(move || ready.get() == 0);
    let left_out_line = move || entries.with(|entries| left_out_line_of(entries));
    let morph = Signal::derive(move || morph_of(phase.get()));
    let labels = Signal::derive(move || send_labels_of(ready.get()));

    let add = move || {
        let text = draft.get_untracked();
        let picked = role.get_untracked();
        let before = entries.with_untracked(Vec::len);
        let next = entries.with_untracked(|entries| with_added(entries, &text, picked));
        let added = next.len() - before;
        let typed = addresses_of(&text).len();
        notice.set(added_line_of(typed, added));
        entries.set(next);
        draft.set(String::new());
    };
    let add_on_key = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let has_modifier = event.meta_key() || event.ctrl_key();
        if is_enter && has_modifier {
            event.prevent_default();
            add();
        }
    };
    let send = move |_: ev::MouseEvent| {
        phase.set(Phase::Sending);
        let finish = move || {
            let sent = ready.get_untracked();
            phase.set(Phase::Sent(sent));
        };
        timeouts.schedule(finish, SEND_MS);
    };
    let restart = move |_: ev::MouseEvent| {
        entries.update(|entries| {
            entries.retain(|entry| verdict_of(&entry.email) == Verdict::Broken);
        });
        notice.set(String::new());
        phase.set(Phase::Editing);
    };
    let change_draft = move |value: String| draft.set(value);
    let change_role = move |picked: OrgRole| role.set(picked);
    let fill_sample = move |_: ev::MouseEvent| draft.set(SAMPLE_LIST.to_string());

    let form = move || {
        view! {
            <AccountPanel
                class="max-w-xl"
                title="Invite people"
                line="They join Fernhollow as soon as they accept"
                action=move || {
                    view! {
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=fill_sample
                        >
                            <FilesIcon class="size-3.5" />
                            "Fill in a sample list"
                        </Button>
                    }
                }
            >
                <div class="flex flex-col gap-2 px-4 pb-4 sm:px-5">
                    <Textarea
                        attr:aria-label="Emails to invite"
                        attr:placeholder="Paste a list. Commas, semicolons, new lines and Name <email> all work"
                        class="min-h-24"
                        value=draft_text
                        on_value_change=change_draft
                        on:keydown=add_on_key
                    />
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="text-muted-foreground flex items-center text-xs">
                            "Invite as"
                            <RoleSelect
                                value=role
                                label="Role of the people you add"
                                on_value_change=change_role
                            />
                        </span>
                        <p
                            aria-live="polite"
                            class="text-muted-foreground min-w-0 flex-1 text-xs"
                        >
                            {move || notice.get()}
                        </p>
                        <Button variant=ButtonVariant::Secondary on_click=move |_| add()>
                            <MailPlusIcon />
                            "Add to list"
                        </Button>
                    </div>
                </div>
                <Show when=has_entries>
                    <ul class="hairline-t border-border flex flex-col py-1.5">
                        <For
                            each=move || entries.get()
                            key=|entry| entry.email.clone()
                            let:entry
                        >
                            <EntryLine entry=entry entries=entries />
                        </For>
                    </ul>
                    <div class=PANEL_FOOT>
                        <span>{left_out_line}</span>
                        <MorphButton
                            state=morph
                            labels=labels
                            idle_icon=|| view! { <SendIcon /> }
                            disabled=is_blocked
                            on_click=send
                        />
                    </div>
                </Show>
            </AccountPanel>
        }
    };
    let sent_line = move || {
        let Phase::Sent(sent) = phase.get() else {
            return String::new();
        };
        let invitations = count_of(sent, "invitation is", Some("invitations are"));
        format!("{invitations} on the way. Each link works for 7 days.")
    };
    let is_sent = move || matches!(phase.get(), Phase::Sent(_));

    view! {
        <Show when=is_sent fallback=form>
            <AccountPanel
                class="max-w-xl"
                title="Invite people"
                line="They join Fernhollow as soon as they accept"
            >
                <div class=cn(
                    &["flex flex-col items-center gap-4 px-5 pt-6 pb-8 text-center", ENTER],
                )>
                    <DrawnCheck tone=DrawnCheckTone::Success />
                    <p role="status" class="text-pretty">
                        {sent_line}
                    </p>
                    <Button variant=ButtonVariant::Outline on_click=restart>
                        "Invite more people"
                    </Button>
                </div>
            </AccountPanel>
        </Show>
    }
}
