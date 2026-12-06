use std::borrow::Cow;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BlocksIcon, PlusIcon, RefreshCwIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::copy_button::CopyButton;
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of, use_slid_list};
use super::parts::people::WORKSPACE_NAME;
use super::parts::role_select::{RoleSelect, TEAM_ROLES};
use super::parts::swap::Swap;

const CODES: [[&str; 3]; 3] = [
    ["LAT", "7Q4M", "92K"],
    ["LAT", "P5ZR", "W8C"],
    ["LAT", "K2VF", "Y4D"],
];

const INITIAL_DOMAINS: [&str; 2] = ["lattice.example", "northfield.example"];

const FIRST_ROLE: &str = "member";

const NEW_CODE_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("New code"),
    working: Cow::Borrowed("Making a code"),
    done: Cow::Borrowed("New code ready"),
};

/// motion's transition for a `layout` change when the element names none.
const CHIP_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const CODE_PART: &str =
    "keycap-3d rounded-md px-2 py-1 font-mono text-[13px] font-medium tabular-nums";

const DOMAIN_LIST: &str = "relative flex flex-wrap items-start gap-1.5 pt-1";

const DOMAIN_BADGE: &str = "h-7 gap-1 pr-0.5 pl-2 text-[13px]";

const DOMAIN_REMOVE: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-6 cursor-pointer items-center justify-center rounded-[5px] outline-none focus-visible:ring-[3px]";

const ADD_DOMAIN: &str = "hairline-border border-foreground/25 text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground focus-visible:ring-ring/25 flex h-7 cursor-pointer items-center gap-1 rounded-md border-dashed px-2 text-[13px] outline-none focus-visible:ring-[3px]";

const DOMAIN_INPUT: &str = "hairline-border border-foreground/25 placeholder:text-muted-foreground/75 focus-visible:ring-ring/25 h-7 w-40 rounded-md border-dashed bg-transparent px-2 text-base outline-none focus-visible:border-solid focus-visible:ring-[3px] md:text-[13px]";

const DOMAIN_INPUT_ERROR: &str = "border-destructive/60";

const GEM_PLATE: &str =
    "gem-plate flex size-9 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

fn domain_line_of(is_on: bool, count: usize) -> &'static str {
    if !is_on {
        return "Only people you invite can join";
    }
    if count == 0 {
        return "Add a domain so people can join with their work e-mail";
    }
    if count == 1 {
        return "People with an address at this domain join without an invitation";
    }
    "People with an address at these domains join without an invitation"
}

fn normalize_domain(value: &str) -> String {
    let trimmed = value.trim();
    let lowered = trimmed.to_lowercase();
    let without_at = lowered.strip_prefix('@');
    let Some(without_at) = without_at else {
        return lowered;
    };
    without_at.to_string()
}

fn is_domain_label(label: &str) -> bool {
    let is_empty = label.is_empty();
    let mut characters = label.chars();
    let is_allowed = characters.all(|character| {
        let is_lower = character.is_ascii_lowercase();
        let is_digit = character.is_ascii_digit();
        is_lower || is_digit || character == '-'
    });
    !is_empty && is_allowed
}

/// Whether `value` reads as a domain like company.com: labels of lowercase
/// letters, digits and dashes, joined by dots, at least two of them.
fn is_domain(value: &str) -> bool {
    let labels: Vec<&str> = value.split('.').collect();
    let has_two = labels.len() >= 2;
    let all_valid = labels.iter().all(|label| is_domain_label(label));
    has_two && all_valid
}

/// What keeps `domain` off the list, if anything.
fn domain_problem_of(domain: &str, taken: &[String]) -> Option<String> {
    if !is_domain(domain) {
        return Some(format!("{domain} is not a domain like company.com"));
    }
    let is_taken = taken.iter().any(|item| item == domain);
    if is_taken {
        return Some(format!("{domain} is already on the list"));
    }
    None
}

fn first_domains() -> Vec<String> {
    let domains = INITIAL_DOMAINS.iter().map(|domain| domain.to_string());
    domains.collect()
}

fn code_text_of(code_index: usize) -> String {
    let code = CODES[code_index];
    code.join("-")
}

fn next_code_of(previous: usize) -> usize {
    let next = previous + 1;
    next % CODES.len()
}

fn input_class_of(has_error: bool) -> String {
    if has_error {
        return cn(&[DOMAIN_INPUT, DOMAIN_INPUT_ERROR]);
    }
    cn(&[DOMAIN_INPUT])
}

fn domain_label_of(domain: &str) -> String {
    format!("@{domain}")
}

fn remove_label_of(domain: &str) -> String {
    format!("Remove {domain}")
}

fn access_line() -> String {
    format!("Choose how people join {WORKSPACE_NAME} without an invitation")
}

#[component]
fn SectionTitle(#[prop(optional, into)] id: Option<String>, children: Children) -> impl IntoView {
    view! {
        <h3 id=id class="text-[13px] font-medium">
            {children()}
        </h3>
    }
}

fn code_part_of(part: &'static str) -> impl IntoView {
    view! { <span class=CODE_PART>{part}</span> }
}

#[component]
fn JoinCode() -> impl IntoView {
    let code_index = RwSignal::new(0_usize);
    let action = use_timed_action();
    let code_text = Signal::derive(move || code_text_of(code_index.get()));
    let commit_new_code = move || {
        code_index.update(|previous| {
            let next = next_code_of(*previous);
            *previous = next;
        });
    };
    let make_new_code = Callback::new(move |_: ev::MouseEvent| action.run(commit_new_code));
    let code_parts = move || {
        let code = CODES[code_index.get()];
        let parts = code.into_iter().map(code_part_of);
        parts.collect_view()
    };
    view! {
        <section class="flex flex-col gap-2">
            <SectionTitle>"Join with a code"</SectionTitle>
            <div class="flex flex-wrap items-center gap-2">
                <Swap swap_key=code_text kind=SwapKind::Label class="gap-1">
                    {code_parts}
                </Swap>
                <CopyButton
                    text=code_text
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    aria_label="Copy the join code"
                    announcement="Join code copied"
                    class="text-muted-foreground"
                />
                <ActionButton
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    state=action.state()
                    on_click=make_new_code
                    idle_icon=|| view! { <RefreshCwIcon /> }
                    class="text-muted-foreground ml-auto"
                    labels=NEW_CODE_LABELS
                />
            </div>
            <p class="text-muted-foreground text-xs">
                "People type it in the app after they sign up. A new code ends the old one"
            </p>
        </section>
    }
}

#[component]
fn DomainChip(
    domain: String,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = domain_label_of(&domain);
    let remove_label = remove_label_of(&domain);
    let remove = move |_| on_remove.run(domain.clone());
    view! {
        <li class="flex" style=move || presence.style() node_ref=presence.node()>
            <Badge variant=BadgeVariant::Secondary class=DOMAIN_BADGE>
                {shown}
                <button type="button" aria-label=remove_label on:click=remove class=DOMAIN_REMOVE>
                    <XIcon class="size-3" />
                </button>
            </Badge>
        </li>
    }
}

#[component]
fn DomainSlot(
    #[prop(into)] taken_domains: Signal<Vec<String>>,
    on_add: Callback<String>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let input_ref = NodeRef::<html::Input>::new();
    let error_id = StoredValue::new(use_id());
    let has_error = move || error.with(Option::is_some);
    let open = move |_| {
        is_open.set(true);
        request_animation_frame(move || {
            if let Some(input) = input_ref.get_untracked() {
                let _ = input.focus();
            }
        });
    };
    let close = move || {
        is_open.set(false);
        draft.set(String::new());
        error.set(None);
    };
    let change_draft = move |event: ev::Event| {
        draft.set(event_target_value(&event));
        error.set(None);
    };
    let commit = move || {
        let domain = draft.with_untracked(|text| normalize_domain(text));
        if domain.is_empty() {
            close();
            return;
        }
        let problem = taken_domains.with_untracked(|taken| domain_problem_of(&domain, taken));
        if let Some(problem) = problem {
            error.set(Some(problem));
            return;
        }
        on_add.run(domain);
        draft.set(String::new());
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            commit();
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            close();
        }
    };
    let blur = move |_: ev::FocusEvent| commit();
    let input_class = move || input_class_of(has_error());
    let invalid = move || has_error().to_string();
    let closed_slot = move || {
        view! {
            <li class="flex">
                <button type="button" on:click=open class=ADD_DOMAIN>
                    <PlusIcon class="size-3.5" />
                    "Add domain"
                </button>
            </li>
        }
    };
    view! {
        <Show when=move || is_open.get() fallback=closed_slot>
            <li class="flex flex-col gap-1">
                <input
                    node_ref=input_ref
                    type="text"
                    autocomplete="off"
                    spellcheck="false"
                    aria-label="Domain to allow"
                    aria-invalid=invalid
                    aria-describedby=error_id.get_value()
                    placeholder="company.com"
                    prop:value=move || draft.get()
                    on:input=change_draft
                    on:keydown=handle_key_down
                    on:blur=blur
                    class=input_class
                />
                <Show when=has_error>
                    <p id=error_id.get_value() class="text-destructive-ink text-xs">
                        {move || error.get()}
                    </p>
                </Show>
            </li>
        </Show>
    }
}

/// The allowed domains as chips, then the slot that adds one.
#[component]
fn DomainList(domains: RwSignal<Vec<String>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let listed = Memo::new(move |_| domains.get());
    let slide = use_layout_slide();
    let drawn = use_slid_list(listed, slide, CHIP_SLIDE, should_reduce_motion);
    let chips = use_presence_list(drawn, String::clone, PresenceMode::PopLayout);
    let add_domain = Callback::new(move |domain: String| domains.update(|list| list.push(domain)));
    let remove_domain = Callback::new(move |domain: String| {
        domains.update(|list| list.retain(|item| *item != domain));
    });
    view! {
        <ul aria-label="Allowed domains" class=DOMAIN_LIST node_ref=slide.node()>
            <For each=move || chips.rows() key=|row| row.key.clone() let:row>
                <DomainChip
                    domain=row.item
                    presence=row.presence
                    motion=variants
                    on_remove=remove_domain
                />
            </For>
            <DomainSlot taken_domains=listed on_add=add_domain />
        </ul>
    }
}

#[component]
fn DomainJoin() -> impl IntoView {
    let is_on = RwSignal::new(true);
    let domains = RwSignal::new(first_domains());
    let switch_id = use_id();
    let switch_for = switch_id.clone();
    let line = Signal::derive(move || {
        let count = domains.with(Vec::len);
        let is_switched_on = is_on.get();
        let shown = domain_line_of(is_switched_on, count);
        shown.to_string()
    });
    let checked = Signal::derive(move || is_on.get());
    let change_is_on = Callback::new(move |next: bool| is_on.set(next));
    view! {
        <section class="flex flex-col gap-2">
            <div class="flex items-start justify-between gap-4">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <label for=switch_for class="text-[13px] font-medium">
                        "Join with a work e-mail"
                    </label>
                    <Swap
                        swap_key=line
                        kind=SwapKind::Label
                        class="text-muted-foreground flex min-w-0 text-xs"
                        content_class="max-w-full min-w-0 whitespace-normal"
                    >
                        {move || line.get()}
                    </Swap>
                </div>
                <Switch id=switch_id checked=checked on_checked_change=change_is_on />
            </div>
            <AnimatedSize>
                <Show when=move || is_on.get()>
                    <DomainList domains=domains />
                </Show>
            </AnimatedSize>
        </section>
    }
}

#[component]
fn WorkspaceAccess() -> impl IntoView {
    let role = RwSignal::new(FIRST_ROLE);
    let role_label_id = use_id();
    let change_role = Callback::new(move |next: &'static str| role.set(next));
    view! {
        <div class="flex items-start gap-3 pr-8">
            <span class=GEM_PLATE>
                <BlocksIcon class="size-4" stroke_width=2.25 />
            </span>
            <ModalHeader class="pr-0">
                <ModalTitle>"Workspace access"</ModalTitle>
                <ModalDescription>{access_line()}</ModalDescription>
            </ModalHeader>
        </div>
        <div class="flex flex-col gap-6 pt-1">
            <JoinCode />
            <DomainJoin />
            <section class="flex items-center justify-between gap-4">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <SectionTitle id=role_label_id>"Role of people who join"</SectionTitle>
                    <p class="text-muted-foreground text-xs">
                        "You can change it for each person later"
                    </p>
                </div>
                <RoleSelect
                    label="Role of people who join"
                    value=role
                    options=TEAM_ROLES
                    on_value_change=change_role
                    class="text-foreground"
                />
            </section>
        </div>
        <ModalFooter>
            <ModalCloseButton>"Done"</ModalCloseButton>
        </ModalFooter>
    }
}

/// How people join without an invitation: a code to share, the work e-mail
/// domains that let them in, and the role they get.
#[component]
pub fn Modal07() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the workspace access dialog" size=ModalSize::Md>
            <WorkspaceAccess />
        </ModalPreview>
    }
}
