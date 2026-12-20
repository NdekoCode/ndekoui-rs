use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BlocksIcon, PlusIcon, RefreshCwIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::animated_size::AnimatedSize;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{ButtonSize, ButtonVariant};
use crate::components::switch::Switch;

use self::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use self::parts::copy_button::CopyButton;
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::{SwapKind, chip_variants_of};
use self::parts::people::WORKSPACE_NAME;
use self::parts::role_select::{RoleSelect, TEAM_ROLES};
use self::parts::swap::Swap;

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
fn SectionTitle(id: Option<String>, children: Element) -> Element {
    rsx! {
        h3 { id, class: "text-[13px] font-medium", {children} }
    }
}

#[component]
fn JoinCode() -> Element {
    let mut code_index = use_signal(|| 0_usize);
    let action = use_timed_action();
    let code = CODES[code_index()];
    let code_text = code_text_of(code_index());
    let commit_new_code = move || {
        let next = next_code_of(*code_index.peek());
        code_index.set(next);
    };
    rsx! {
        section { class: "flex flex-col gap-2",
            SectionTitle { "Join with a code" }
            div { class: "flex flex-wrap items-center gap-2",
                Swap {
                    swap_key: code_text.clone(),
                    kind: SwapKind::Label,
                    class: "gap-1",
                    for part in code {
                        span { key: "{part}", class: CODE_PART, "{part}" }
                    }
                }
                CopyButton {
                    text: code_text,
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Copy the join code",
                    announcement: "Join code copied",
                    class: "text-muted-foreground",
                }
                ActionButton {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    state: action.state(),
                    onclick: move |_| action.run(commit_new_code),
                    idle_icon: rsx! {
                        RefreshCwIcon {}
                    },
                    class: "text-muted-foreground ml-auto",
                    labels: NEW_CODE_LABELS,
                }
            }
            p { class: "text-muted-foreground text-xs",
                "People type it in the app after they sign up. A new code ends the old one"
            }
        }
    }
}

#[component]
fn DomainChip(
    domain: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let shown = domain_label_of(&domain);
    let remove_label = remove_label_of(&domain);
    rsx! {
        li {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Badge { variant: BadgeVariant::Secondary, class: DOMAIN_BADGE,
                "{shown}"
                button {
                    r#type: "button",
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(domain.clone()),
                    class: DOMAIN_REMOVE,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

#[component]
fn DomainSlot(taken_domains: Vec<String>, on_add: EventHandler<String>) -> Element {
    let mut is_open = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let error_id = use_id();
    let shown_error = error();
    let has_error = shown_error.is_some();
    let error_message = shown_error.unwrap_or_default();
    let typed = draft();
    let mut close = move || {
        is_open.set(false);
        draft.set(String::new());
        error.set(None);
    };
    let mut commit = move |taken: &[String]| {
        let domain = normalize_domain(&draft.peek());
        if domain.is_empty() {
            close();
            return;
        }
        let problem = domain_problem_of(&domain, taken);
        if let Some(problem) = problem {
            error.set(Some(problem));
            return;
        }
        on_add.call(domain);
        draft.set(String::new());
    };
    let taken_on_key = taken_domains.clone();
    let handle_key_down = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            commit(&taken_on_key);
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            close();
        }
    };
    let taken_on_blur = taken_domains.clone();
    let blur = move |_: FocusEvent| commit(&taken_on_blur);
    let focus_on_mount = move |event: MountedEvent| {
        spawn(async move {
            let _ = event.data().set_focus(true).await;
        });
    };
    if !is_open() {
        return rsx! {
            li { class: "flex",
                button {
                    r#type: "button",
                    onclick: move |_| is_open.set(true),
                    class: ADD_DOMAIN,
                    PlusIcon { class: "size-3.5" }
                    "Add domain"
                }
            }
        };
    }
    rsx! {
        li { class: "flex flex-col gap-1",
            input {
                onmounted: focus_on_mount,
                r#type: "text",
                autocomplete: "off",
                "spellcheck": "false",
                aria_label: "Domain to allow",
                aria_invalid: has_error.to_string(),
                aria_describedby: "{error_id}",
                placeholder: "company.com",
                value: "{typed}",
                oninput: move |event: FormEvent| {
                    draft.set(event.value());
                    error.set(None);
                },
                onkeydown: handle_key_down,
                onblur: blur,
                class: input_class_of(has_error),
            }
            if has_error {
                p { id: "{error_id}", class: "text-destructive-ink text-xs", "{error_message}" }
            }
        }
    }
}

/// The allowed domains as chips, then the slot that adds one.
#[component]
fn DomainList(domains: Signal<Vec<String>>) -> Element {
    let mut domains = domains;
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let variants = chip_variants_of(reduces_motion);
    let listed = domains();
    let slide = use_layout_slide();
    let layout = listed.join(",");
    // Before the list pops its leaving chips, so the slide reads where the
    // others stood.
    slide.follow(&layout, &CHIP_SLIDE, reduces_motion);
    let chips = use_presence_list(&listed, String::clone, PresenceMode::PopLayout);
    let rows = chips.rows();
    rsx! {
        ul {
            aria_label: "Allowed domains",
            class: DOMAIN_LIST,
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                DomainChip {
                    key: "{row.key}",
                    domain: row.item,
                    presence: row.presence,
                    motion: variants,
                    on_remove: move |domain: String| domains.write().retain(|item| *item != domain),
                }
            }
            DomainSlot {
                taken_domains: listed.clone(),
                on_add: move |domain: String| domains.write().push(domain),
            }
        }
    }
}

#[component]
fn DomainJoin() -> Element {
    let mut is_on = use_signal(|| true);
    let domains = use_signal(first_domains);
    let switch_id = use_id();
    let switched_on = is_on();
    let count = domains.read().len();
    let line = domain_line_of(switched_on, count);
    rsx! {
        section { class: "flex flex-col gap-2",
            div { class: "flex items-start justify-between gap-4",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    label {
                        r#for: "{switch_id}",
                        class: "text-[13px] font-medium",
                        "Join with a work e-mail"
                    }
                    Swap {
                        swap_key: line.to_string(),
                        kind: SwapKind::Label,
                        class: "text-muted-foreground flex min-w-0 text-xs",
                        content_class: "max-w-full min-w-0 whitespace-normal",
                        "{line}"
                    }
                }
                Switch {
                    id: "{switch_id}",
                    checked: switched_on,
                    on_checked_change: move |next: bool| is_on.set(next),
                }
            }
            AnimatedSize {
                if switched_on {
                    DomainList { domains }
                }
            }
        }
    }
}

#[component]
fn WorkspaceAccess() -> Element {
    let mut role = use_signal(|| FIRST_ROLE);
    let role_label_id = use_id();
    rsx! {
        div { class: "flex items-start gap-3 pr-8",
            span { class: GEM_PLATE,
                BlocksIcon { class: "size-4", stroke_width: 2.25 }
            }
            ModalHeader { class: "pr-0",
                ModalTitle { "Workspace access" }
                ModalDescription { "{access_line()}" }
            }
        }
        div { class: "flex flex-col gap-6 pt-1",
            JoinCode {}
            DomainJoin {}
            section { class: "flex items-center justify-between gap-4",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    SectionTitle { id: role_label_id, "Role of people who join" }
                    p { class: "text-muted-foreground text-xs",
                        "You can change it for each person later"
                    }
                }
                RoleSelect {
                    label: "Role of people who join",
                    value: role(),
                    options: TEAM_ROLES,
                    on_value_change: move |next: &'static str| role.set(next),
                    class: "text-foreground",
                }
            }
        }
        ModalFooter {
            ModalCloseButton { "Done" }
        }
    }
}

fn workspace_access(_: ()) -> Element {
    rsx! {
        WorkspaceAccess {}
    }
}

/// How people join without an invitation: a code to share, the work e-mail
/// domains that let them in, and the role they get.
#[component]
pub fn Modal07() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open the workspace access dialog",
            size: ModalSize::Md,
            content: workspace_access,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
