use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FilesIcon, MailPlusIcon, SendIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, OrgRole, RoleSelect, enter_look, is_email, panel_foot_look,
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

fn line_look() -> Look {
    Look::new()
        .flex()
        .min_h_11()
        .flex_wrap()
        .items_center()
        .gap_x_2()
        .gap_y_1()
        .px_4()
        .py_1p5()
        .sm(|look| look.flex_nowrap().px_5())
}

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

struct EntryLine {
    key: Key,
    entry: Entry,
    on_role: EventHandler<OrgRole>,
    on_remove: EventHandler<()>,
}

component!(EntryLine);

impl EntryLine {
    #[track_caller]
    pub fn new(entry: Entry) -> Self {
        Self {
            key: Key::here(),
            entry,
            on_role: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_role(mut self, on_role: impl Fn(OrgRole) + 'static) -> Self {
        self.on_role = Callback::new(on_role);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for EntryLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry,
            on_role,
            on_remove,
            ..
        } = self;

        let verdict = verdict_of(&entry.email);
        let email = &entry.email;
        div()
            .look(cn([line_look(), enter_look()]))
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .flex_basis(rems(10.0))
                            .truncate(),
                    )
                    .title(email.to_string())
                    .child(email.to_string()),
            )
            .child(match verdict {
                Verdict::Ready => RoleSelect::new(entry.role)
                    .label(format!("Role of {email}"))
                    .on_value_change(move |role: OrgRole| on_role.call(role))
                    .into_any_element(),
                Verdict::OnTeam => Badge::new()
                    .variant(BadgeVariant::Secondary)
                    .child("Already a member")
                    .into_any_element(),
                Verdict::Broken => Badge::new()
                    .variant(BadgeVariant::Destructive)
                    .child("Not an email")
                    .into_any_element(),
            })
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {email}"))
                    .on_click(move |_| on_remove.call(()))
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
    }
}

pub struct AuthKit28 {
    key: Key,
}

component!(AuthKit28);
ndekoui_gpui::default_new!(AuthKit28);

#[allow(dead_code)]
impl AuthKit28 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit28 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = use_signal(window, cx, String::new);
        let role = use_signal(window, cx, || OrgRole::Member);
        let entries = use_signal(window, cx, Vec::<Entry>::new);
        let notice = use_signal(window, cx, String::new);
        let phase = use_signal(window, cx, || Phase::Editing);
        let timeouts = use_timeouts(window, cx);
        let list = entries();
        let ready = ready_count_of(&list);
        let has_entries = !list.is_empty();
        let is_blocked = ready == 0;
        let left_out_line = left_out_line_of(&list);

        let add = {
            let draft = draft.clone();
            let entries = entries.clone();
            let notice = notice.clone();
            let role = role.clone();
            move || {
                let text = draft.peek().clone();
                let before = entries.peek().len();
                let next = with_added(&entries.peek(), &text, *role.peek());
                let added = next.len() - before;
                let typed = addresses_of(&text).len();
                notice.set(added_line_of(typed, added));
                entries.set(next);
                draft.set(String::new());
            }
        };
        let add_on_key = {
            let add = add.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                let modifiers = event.keystroke.modifiers;
                let has_modifier = modifiers.platform || modifiers.control;
                if is_enter && has_modifier {
                    prevent_default();
                    add();
                }
            }
        };
        let send = {
            let entries = entries.clone();
            let phase = phase.clone();
            move |_: ClickEvent| {
                phase.set(Phase::Sending);
                let finish = {
                    let entries = entries.clone();
                    let phase = phase.clone();
                    move || {
                        let sent = ready_count_of(&entries.peek());
                        phase.set(Phase::Sent(sent));
                    }
                };
                timeouts.schedule(finish, SEND_MS);
            }
        };
        let restart = {
            let entries = entries.clone();
            let notice = notice.clone();
            let phase = phase.clone();
            move |_: ClickEvent| {
                entries
                    .write()
                    .retain(|entry| verdict_of(&entry.email) == Verdict::Broken);
                notice.set(String::new());
                phase.set(Phase::Editing);
            }
        };

        if let Phase::Sent(sent) = phase() {
            let invitations = count_of(sent, "invitation is", Some("invitations are"));
            return AccountPanel::new()
                .look(Look::new().max_w(rems(36.0)))
                .title("Invite people")
                .line("They join Fernhollow as soon as they accept")
                .child(
                    div()
                        .look(cn([
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_4()
                                .px_5()
                                .pt_6()
                                .pb_8()
                                .text_center(),
                            enter_look(),
                        ]))
                        .child(DrawnCheck::new().tone(DrawnCheckTone::Success))
                        .child(div().look(Look::new()).role(Role::Status).child(format!(
                            "{invitations} on the way. Each link works for 7 days."
                        )))
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(restart)
                                .child("Invite more people"),
                        ),
                )
                .into_any_element();
        }

        AccountPanel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Invite people")
            .line("They join Fernhollow as soon as they accept")
            .action(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let draft = draft.clone();
                        move |_| draft.set(SAMPLE_LIST.to_string())
                    })
                    .child(FilesIcon::new().look(Look::new().size_3p5()))
                    .child("Fill in a sample list")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .px_4()
                            .pb_4()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h_24())
                            .aria_label("Emails to invite")
                            .placeholder(
                                "Paste a list. Commas, semicolons, new lines and Name <email> all work",
                            )
                            .value(draft())
                            .on_value_change(move |value: String| draft.set(value))
                            .on_key_down(add_on_key),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Invite as")
                                    .child(
                                        RoleSelect::new(role())
                                            .label("Role of the people you add")
                                            .on_value_change(move |picked: OrgRole| role.set(picked)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .flex_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(notice.to_string()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(move |_| add())
                                    .child(MailPlusIcon::new())
                                    .child("Add to list"),
                            ),
                    ),
            )
            .when(
                has_entries,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .hairline_t()
                                        .border_color(theme().border)
                                        .flex()
                                        .flex_col()
                                        .py_1p5(),
                                )
                                .role(Role::List)
                                .children(
                                    list
                                        .into_iter()
                                        .map(|entry| {
                                            EntryLine::new(entry.clone())
                                                .key(entry.email.clone())
                                                .on_role({
                                                    let email = entry.email.clone();
                                                    {
                                                        let entries = entries.clone();
                                                        move |picked: OrgRole| {
                                                            for listed in entries.write().iter_mut() {
                                                                if listed.email == email {
                                                                    listed.role = picked;
                                                                }
                                                            }
                                                        }
                                                    }
                                                })
                                                .on_remove({
                                                    let email = entry.email.clone();
                                                    {
                                                        let entries = entries.clone();
                                                        move |_: ()| {
                                                            entries.write().retain(|listed| listed.email != email)
                                                        }
                                                    }
                                                })
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .look(panel_foot_look())
                                .child(div().child(left_out_line))
                                .child(
                                    MorphButton::new()
                                        .state(morph_of(phase()))
                                        .labels(send_labels_of(ready))
                                        .idle_icon(move || SendIcon::new().into_any_element())
                                        .disabled(is_blocked)
                                        .on_click(send),
                                ),
                        )
                },
            )
            .into_any_element()
    }
}
