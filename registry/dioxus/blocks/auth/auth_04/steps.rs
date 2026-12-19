use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronRightIcon, LoaderCircleIcon, MailIcon, PlusIcon, ShieldCheckIcon,
};
use ndekoui_dioxus::motion::{PresenceRow, TravelGroup, use_row_presence, use_swap, use_travel};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::brand_logos::BrandLogo;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::auth_frame::{CardHead, FieldProblem};
use super::data::{
    CODE_LENGTH, EMAIL_PLACEHOLDER, PERSON_NAME, PREVIEW_CODE_LABEL, PRODUCT_NAME, PROVIDERS,
    Provider, ProviderId, WORKSPACE_NAME_MAX_LENGTH, Workspace,
};
use super::session::{AuthAction, AuthState};

const SEPARATOR_AFTER: usize = 2;

const ROW: &str = "bg-foreground/[0.03] flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-start outline-none transition-[background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 focus-visible:ring-[3px]";

const CREATE_BUTTON: &str = "hairline-border border-foreground/20 text-muted-foreground hover:text-foreground hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg border-dashed px-2.5 py-2 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

/// The dashed row that invites a new workspace.
const ROW_PART: &str = "row";

/// The name and Create the dashed row opens into.
const FORM_PART: &str = "form";

fn busy_of(is_busy: bool) -> MorphState {
    if is_busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn members_of(count: u32) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn resend_label_of(is_resent: bool) -> String {
    if is_resent {
        return "New code sent".to_string();
    }
    "Send a new code".to_string()
}

fn provider_label_of(provider: &Provider, is_connecting: bool) -> String {
    if is_connecting {
        return format!("Waiting for {}", provider.name);
    }
    format!("Continue with {}", provider.name)
}

fn create_part_of(is_creating: bool) -> &'static str {
    if is_creating {
        return FORM_PART;
    }
    ROW_PART
}

fn mark_class_of(is_large: bool) -> &'static str {
    if is_large {
        return "size-14 rounded-xl";
    }
    ""
}

fn part_of(part: &&'static str) -> &'static str {
    part
}

/// The step's mark: its icon on a raised tile.
#[component]
fn MarkTile(children: Element) -> Element {
    rsx! {
        span { class: "keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg",
            {children}
        }
    }
}

/// Continue with a provider: its logo and name, or a spinner while the provider is waited for.
#[component]
fn ProviderButton(
    provider: &'static Provider,
    connecting: Option<ProviderId>,
    is_locked: bool,
    on_press: EventHandler<ProviderId>,
) -> Element {
    let is_connecting = connecting == Some(provider.id);
    let glyph_key = is_connecting.to_string();
    let label = provider_label_of(provider, is_connecting);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Lg,
            disabled: is_locked,
            focusable_when_disabled: true,
            onclick: move |_| on_press.call(provider.id),
            class: "w-full",
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex items-center gap-2",
                Swap { swap_key: glyph_key,
                    if is_connecting {
                        LoaderCircleIcon { class: "animate-spin" }
                    }
                    if !is_connecting {
                        BrandLogo { brand: provider.brand }
                    }
                }
                Swap { swap_key: label.clone(), "{label}" }
            }
        }
    }
}

/// The ways in: a provider the person already has, or a code by email.
#[component]
pub fn StartStep(
    state: AuthState,
    pressed: Option<&'static str>,
    on_action: EventHandler<AuthAction>,
    on_request: EventHandler<()>,
    on_provider: EventHandler<ProviderId>,
) -> Element {
    let is_waiting = state.connecting.is_some();
    let is_locked = is_waiting || state.is_sending;
    let has_email_error = state.email_error.is_some();
    let is_send_pressed = pressed == Some("send");
    let send_pressed_class = pressed_solid_of(is_send_pressed);
    let send_class = cn(&["w-full", send_pressed_class]);
    let send_labels = MorphLabels::new("Email me a code", "Sending code", "Code sent");
    let title = format!("Sign in to {PRODUCT_NAME}");
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_request.call(());
    };
    rsx! {
        CardHead {
            mark: rsx! {
                MarkTile {
                    MailIcon { class: "size-5" }
                }
            },
            title,
            "One press with an account you already have, or a code by email. No password to remember."
        }
        div { class: "flex flex-col gap-2",
            for provider in PROVIDERS.iter() {
                ProviderButton {
                    key: "{provider.name}",
                    provider,
                    connecting: state.connecting,
                    is_locked,
                    on_press: on_provider,
                }
            }
        }
        div { class: "text-muted-foreground flex items-center gap-3 text-xs",
            span {
                "aria-hidden": "true",
                class: "bg-border h-(--hairline) flex-1",
            }
            "or with your email"
            span {
                "aria-hidden": "true",
                class: "bg-border h-(--hairline) flex-1",
            }
        }
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-4",
            Field { invalid: has_email_error, class: "gap-0",
                FieldLabel { class: "mb-1.5", "Work email" }
                Input {
                    r#type: "email",
                    inputmode: "email",
                    autocomplete: "email",
                    "data-email": "true",
                    placeholder: EMAIL_PLACEHOLDER,
                    readonly: is_locked,
                    value: state.email.clone(),
                    on_value_change: move |value: String| on_action.call(AuthAction::EmailTyped { value }),
                }
                FieldProblem { problem: state.email_error.clone() }
            }
            MorphButton {
                r#type: "submit",
                size: ButtonSize::Lg,
                state: busy_of(state.is_sending),
                labels: send_labels,
                disabled: is_waiting,
                class: send_class,
            }
        }
    }
}

/// The code sent by email, with a way to have a new one sent.
#[component]
pub fn CodeStep(
    state: AuthState,
    pressed: Option<&'static str>,
    on_action: EventHandler<AuthAction>,
    on_submit: EventHandler<()>,
    on_resend: EventHandler<()>,
    on_restart: EventHandler<()>,
) -> Element {
    let email = state.email.trim().to_string();
    let has_code_error = state.code_error.is_some();
    let resend_label = resend_label_of(state.is_resent);
    let is_sign_in_pressed = pressed == Some("sign-in");
    let sign_in_pressed_class = pressed_solid_of(is_sign_in_pressed);
    let sign_in_class = cn(&["w-full @sm:w-auto", sign_in_pressed_class]);
    let sign_in_labels = MorphLabels::new("Sign in", "Checking", "Signed in");
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_submit.call(());
    };
    rsx! {
        CardHead {
            mark: rsx! {
                MarkTile {
                    ShieldCheckIcon { class: "size-5" }
                }
            },
            title: "Check your email",
            "Enter the code sent to "
            span { class: "text-foreground font-medium break-all", "{email}" }
            ". "
            Button {
                r#type: "button",
                variant: ButtonVariant::Link,
                onclick: move |_| on_restart.call(()),
                class: "h-auto px-0 text-[13px]",
                "Use another email"
            }
        }
        form {
            novalidate: true,
            onsubmit: submit,
            class: "flex flex-col gap-5",
            Field { invalid: has_code_error, class: "gap-0",
                FieldLabel { class: "mb-1.5", "{CODE_LENGTH}-digit code" }
                OtpField {
                    length: CODE_LENGTH,
                    value: state.code.clone(),
                    autocomplete: "one-time-code",
                    read_only: state.is_checking,
                    on_value_change: move |value: String| on_action.call(AuthAction::CodeTyped { value }),
                    on_value_complete: move |_: String| on_submit.call(()),
                    class: "gap-1.5 @md:gap-2",
                    for index in 0..CODE_LENGTH {
                        OtpFieldInput {
                            key: "{index}",
                            "data-code-slot": "{index}",
                            aria_label: slot_label_of(index),
                            class: "@md:size-11",
                        }
                        if index == SEPARATOR_AFTER {
                            OtpFieldSeparator {}
                        }
                    }
                }
                FieldProblem { problem: state.code_error.clone() }
            }
            p { class: "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs",
                "This preview sends no email. The code it accepts is "
                span { class: "text-foreground font-medium tabular-nums", "{PREVIEW_CODE_LABEL}" }
            }
            div { class: "flex flex-col-reverse gap-3 @sm:flex-row @sm:items-center @sm:justify-between",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: state.is_resent,
                    onclick: move |_| on_resend.call(()),
                    class: "text-muted-foreground self-center @sm:self-auto",
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        content_class: "relative flex",
                        Swap { swap_key: resend_label.clone(), "{resend_label}" }
                    }
                }
                MorphButton {
                    r#type: "submit",
                    size: ButtonSize::Lg,
                    state: busy_of(state.is_checking),
                    labels: sign_in_labels,
                    class: sign_in_class,
                }
            }
        }
    }
}

/// The dashed row, or the name and Create it opens into, entering and leaving.
#[component]
fn CreatePart(
    part: &'static str,
    presence: PresenceRow,
    state: AuthState,
    on_action: EventHandler<AuthAction>,
    on_toggle: EventHandler<()>,
    on_create: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    if part == ROW_PART {
        return rsx! {
            div {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                button {
                    r#type: "button",
                    "data-create-workspace": "true",
                    onclick: move |_| on_toggle.call(()),
                    class: CREATE_BUTTON,
                    span { class: "bg-foreground/[0.05] flex size-7 items-center justify-center rounded-md",
                        PlusIcon { class: "size-4" }
                    }
                    "Create workspace"
                }
            }
        };
    }
    let has_new_name_error = state.new_name_error.is_some();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_create.call(());
    };
    let close_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        on_toggle.call(());
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            onkeydown: close_on_escape,
            class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Field { invalid: has_new_name_error, class: "gap-0",
                FieldLabel { class: "mb-1.5", "Workspace name" }
                Input {
                    "data-new-workspace": "true",
                    autocomplete: "organization",
                    placeholder: "Your team or company",
                    maxlength: "{WORKSPACE_NAME_MAX_LENGTH}",
                    value: state.new_name.clone(),
                    on_value_change: move |value: String| on_action.call(AuthAction::NewNameTyped { value }),
                }
                FieldProblem { problem: state.new_name_error.clone() }
            }
            div { class: "flex justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_toggle.call(()),
                    "Cancel"
                }
                Button { r#type: "submit", size: ButtonSize::Sm, "Create and open" }
            }
        }
    }
}

/// An empty slot that invites an addition: a dashed row that opens into a name and Create.
#[component]
fn CreateRow(
    state: AuthState,
    on_action: EventHandler<AuthAction>,
    on_toggle: EventHandler<()>,
    on_create: EventHandler<()>,
) -> Element {
    let shown = create_part_of(state.is_creating);
    let parts = use_swap(&shown, part_of);
    let rows = parts.rows();
    rsx! {
        for row in rows {
            CreatePart {
                key: "{row.key}",
                part: row.key,
                presence: row.presence,
                state: state.clone(),
                on_action,
                on_toggle,
                on_create,
            }
        }
    }
}

/// The mark of the workspace travels from its row to the middle of the card when it opens.
#[component]
fn WorkspaceMark(
    workspace: Workspace,
    marks: TravelGroup,
    #[props(default)] is_large: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let group = marks.part(&workspace.id);
    let travel = use_travel(group, spring_of(should_reduce_motion()));
    let mark_class = mark_class_of(is_large);
    rsx! {
        span {
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            class: "flex shrink-0",
            CompanyMark {
                seed: workspace.name.clone(),
                size: CompanyMarkSize::Lg,
                class: mark_class,
            }
        }
    }
}

/// One workspace to open: its mark, name and member count.
#[component]
fn WorkspaceRow(
    workspace: Workspace,
    pressed: Option<&'static str>,
    marks: TravelGroup,
    on_pick: EventHandler<String>,
) -> Element {
    let press_key = format!("workspace-{}", workspace.id);
    let is_pressed = pressed == Some(press_key.as_str());
    let pressed_class = pressed_quiet_of(is_pressed);
    let row_class = cn(&[ROW, pressed_class]);
    let picked_id = workspace.id.clone();
    let members = members_of(workspace.members);
    rsx! {
        li {
            button {
                r#type: "button",
                "data-workspace": "{workspace.id}",
                onclick: move |_| on_pick.call(picked_id.clone()),
                class: row_class,
                WorkspaceMark { workspace: workspace.clone(), marks }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{workspace.name}" }
                    span { class: "text-muted-foreground text-xs", "{members}" }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
            }
        }
    }
}

/// The workspaces the person belongs to, and a way to make one.
#[component]
pub fn WorkspaceStep(
    state: AuthState,
    pressed: Option<&'static str>,
    marks: TravelGroup,
    on_action: EventHandler<AuthAction>,
    on_pick: EventHandler<String>,
    on_toggle_create: EventHandler<()>,
    on_create: EventHandler<()>,
    on_restart: EventHandler<()>,
) -> Element {
    rsx! {
        CardHead {
            mark: rsx! {
                Avatar { seed: PERSON_NAME, class: "size-10" }
            },
            title: "Pick a workspace",
            "Signed in as "
            span { class: "text-foreground font-medium break-all", "{state.account}" }
            ". "
            Button {
                r#type: "button",
                variant: ButtonVariant::Link,
                onclick: move |_| on_restart.call(()),
                class: "h-auto px-0 text-[13px]",
                "Not you?"
            }
        }
        div { class: "flex flex-col gap-1.5",
            ul {
                "aria-label": "Your workspaces",
                class: "flex flex-col gap-1.5",
                for workspace in state.workspaces.iter() {
                    WorkspaceRow {
                        key: "{workspace.id}",
                        workspace: workspace.clone(),
                        pressed,
                        marks,
                        on_pick,
                    }
                }
            }
            CreateRow {
                state: state.clone(),
                on_action,
                on_toggle: on_toggle_create,
                on_create,
            }
        }
    }
}

/// The picked workspace on its way in.
#[component]
pub fn OpeningStep(workspace: Workspace, marks: TravelGroup) -> Element {
    let title = format!("Opening {}", workspace.name);
    rsx! {
        div { class: "flex flex-col items-center gap-4 py-4 text-center",
            WorkspaceMark { workspace, marks, is_large: true }
            div { class: "flex flex-col items-center gap-1.5",
                h1 {
                    "data-step-heading": "true",
                    tabindex: "-1",
                    class: "flex items-center gap-2 text-xl font-semibold text-balance outline-none",
                    LoaderCircleIcon { class: "text-muted-foreground size-5 shrink-0 animate-spin" }
                    "{title}"
                }
                p { class: "text-muted-foreground text-[13px]", "Loading its projects and timesheets" }
            }
        }
    }
}

/// The person is in: the workspace, who they are, and the ways out.
#[component]
pub fn DoneStep(
    workspace: Workspace,
    account: String,
    marks: TravelGroup,
    on_switch: EventHandler<()>,
    on_restart: EventHandler<()>,
) -> Element {
    let title = format!("You are in {}", workspace.name);
    let members = members_of(workspace.members);
    let members_line = format!("{members}. Signed in as ");
    rsx! {
        div { class: "flex flex-col items-center gap-5 py-2 text-center",
            span { class: "relative flex",
                WorkspaceMark { workspace, marks, is_large: true }
                StatusOrb {
                    tone: StatusOrbTone::Success,
                    size: StatusOrbSize::Sm,
                    class: "absolute -end-2.5 -bottom-2.5",
                }
            }
            div { class: "flex flex-col items-center gap-1.5",
                h1 {
                    "data-step-heading": "true",
                    tabindex: "-1",
                    class: "text-xl font-semibold text-balance outline-none",
                    "{title}"
                }
                p { class: "text-muted-foreground text-[13px] text-pretty",
                    "{members_line}"
                    span { class: "text-foreground font-medium break-all", "{account}" }
                }
            }
            div { class: "flex flex-wrap justify-center gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_switch.call(()),
                    "Switch workspace"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_restart.call(()),
                    "Sign out"
                }
            }
        }
    }
}
