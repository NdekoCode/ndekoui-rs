use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChevronRightIcon, LoaderCircleIcon, MailIcon, PlusIcon, ShieldCheckIcon,
};
use ndekoui_leptos::motion::{PresenceRow, TravelGroup, use_row_presence, use_swap, use_travel};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// The step's mark: its icon on a raised tile.
#[component]
fn MarkTile(children: Children) -> impl IntoView {
    view! {
        <span class="keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg">
            {children()}
        </span>
    }
}

/// A spinner while the provider is waited for, its logo otherwise.
fn provider_glyph_of(provider: &'static Provider, is_connecting: bool) -> AnyView {
    if is_connecting {
        return view! { <LoaderCircleIcon class="animate-spin" /> }.into_any();
    }
    view! { <BrandLogo brand=provider.brand /> }.into_any()
}

/// Continue with a provider: its logo and name, or a spinner while the provider is waited for.
#[component]
fn ProviderButton(
    provider: &'static Provider,
    #[prop(into)] connecting: Signal<Option<ProviderId>>,
    is_locked: Signal<bool>,
    on_press: Callback<ProviderId>,
) -> impl IntoView {
    let is_connecting = Signal::derive(move || connecting.get() == Some(provider.id));
    let glyph_key = Signal::derive(move || is_connecting.get().to_string());
    let label = Signal::derive(move || provider_label_of(provider, is_connecting.get()));
    let press = move |_: ev::MouseEvent| on_press.run(provider.id);
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            disabled=is_locked
            focusable_when_disabled=true
            on_click=press
            class="w-full"
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-2"
            >
                <Swap swap_key=glyph_key>
                    {move || provider_glyph_of(provider, is_connecting.get())}
                </Swap>
                <Swap swap_key=label>{move || label.get()}</Swap>
            </AnimatedSize>
        </Button>
    }
}

/// The ways in: a provider the person already has, or a code by email.
#[component]
pub fn StartStep(
    state: Signal<AuthState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<AuthAction>,
    on_request: Callback<()>,
    on_provider: Callback<ProviderId>,
) -> impl IntoView {
    let connecting = Memo::new(move |_| state.with(|state| state.connecting));
    let is_sending = Memo::new(move |_| state.with(|state| state.is_sending));
    let is_waiting = Signal::derive(move || connecting.with(Option::is_some));
    let is_locked = Signal::derive(move || {
        let waiting = is_waiting.get();
        let sending = is_sending.get();
        waiting || sending
    });
    let email = Signal::derive(move || state.with(|state| state.email.clone()));
    let email_error = Signal::derive(move || state.with(|state| state.email_error.clone()));
    let has_email_error = Signal::derive(move || email_error.with(Option::is_some));
    let send_state = Signal::derive(move || busy_of(is_sending.get()));
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        let pressed_class = pressed_solid_of(is_pressed);
        cn(&["w-full", pressed_class])
    });
    let send_labels = MorphLabels::new("Email me a code", "Sending code", "Code sent");
    let type_email = Callback::new(move |value: String| {
        on_action.run(AuthAction::EmailTyped { value });
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_request.run(());
    };
    let providers = move || {
        let buttons = PROVIDERS.iter().map(|provider| {
            view! {
                <ProviderButton
                    provider=provider
                    connecting=connecting
                    is_locked=is_locked
                    on_press=on_provider
                />
            }
        });
        buttons.collect_view()
    };
    let title = format!("Sign in to {PRODUCT_NAME}");
    view! {
        <CardHead
            mark=|| view! { <MarkTile><MailIcon class="size-5" /></MarkTile> }
            title=title
        >
            "One press with an account you already have, or a code by email. No password to remember."
        </CardHead>
        <div class="flex flex-col gap-2">{providers}</div>
        <div class="text-muted-foreground flex items-center gap-3 text-xs">
            <span aria-hidden="true" class="bg-border h-(--hairline) flex-1"></span>
            "or with your email"
            <span aria-hidden="true" class="bg-border h-(--hairline) flex-1"></span>
        </div>
        <form novalidate=true on:submit=submit class="flex flex-col gap-4">
            <Field invalid=has_email_error class="gap-0">
                <FieldLabel class="mb-1.5">"Work email"</FieldLabel>
                <Input
                    attr:r#type="email"
                    attr:inputmode="email"
                    attr:autocomplete="email"
                    attr:data-email="true"
                    attr:placeholder=EMAIL_PLACEHOLDER
                    attr:readonly=move || is_locked.get()
                    value=email
                    on_value_change=type_email
                />
                <FieldProblem problem=email_error />
            </Field>
            <MorphButton
                r#type="submit"
                size=ButtonSize::Lg
                state=send_state
                labels=send_labels
                disabled=is_waiting
                class=send_class
            />
        </form>
    }
}

fn slots_view() -> impl IntoView {
    let slots = (0..CODE_LENGTH).map(|index| {
        let is_separated = index == SEPARATOR_AFTER;
        let slot = index.to_string();
        view! {
            <OtpFieldInput
                attr:data-code-slot=slot
                aria_label=slot_label_of(index)
                class="@md:size-11"
            />
            {is_separated.then(|| view! { <OtpFieldSeparator /> })}
        }
    });
    slots.collect_view()
}

/// The code sent by email, with a way to have a new one sent.
#[component]
pub fn CodeStep(
    state: Signal<AuthState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<AuthAction>,
    on_submit: Callback<()>,
    on_resend: Callback<()>,
    on_restart: Callback<()>,
) -> impl IntoView {
    let email = move || state.with(|state| state.email.trim().to_string());
    let code = Signal::derive(move || state.with(|state| state.code.clone()));
    let code_error = Signal::derive(move || state.with(|state| state.code_error.clone()));
    let has_code_error = Signal::derive(move || code_error.with(Option::is_some));
    let is_checking = Memo::new(move |_| state.with(|state| state.is_checking));
    let is_resent = Memo::new(move |_| state.with(|state| state.is_resent));
    let resend_label = Signal::derive(move || resend_label_of(is_resent.get()));
    let sign_in_state = Signal::derive(move || busy_of(is_checking.get()));
    let sign_in_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("sign-in");
        let pressed_class = pressed_solid_of(is_pressed);
        cn(&["w-full @sm:w-auto", pressed_class])
    });
    let sign_in_labels = MorphLabels::new("Sign in", "Checking", "Signed in");
    let type_code = Callback::new(move |value: String| {
        on_action.run(AuthAction::CodeTyped { value });
    });
    let complete_code = Callback::new(move |_: String| on_submit.run(()));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_submit.run(());
    };
    let restart = move |_: ev::MouseEvent| on_restart.run(());
    let resend = move |_: ev::MouseEvent| on_resend.run(());
    let code_label = format!("{CODE_LENGTH}-digit code");
    view! {
        <CardHead
            mark=|| view! { <MarkTile><ShieldCheckIcon class="size-5" /></MarkTile> }
            title="Check your email"
        >
            "Enter the code sent to "
            <span class="text-foreground font-medium break-all">{email}</span>
            ". "
            <Button
                r#type="button"
                variant=ButtonVariant::Link
                on_click=restart
                class="h-auto px-0 text-[13px]"
            >
                "Use another email"
            </Button>
        </CardHead>
        <form novalidate=true on:submit=submit class="flex flex-col gap-5">
            <Field invalid=has_code_error class="gap-0">
                <FieldLabel class="mb-1.5">{code_label}</FieldLabel>
                <OtpField
                    length=CODE_LENGTH
                    value=code
                    autocomplete="one-time-code"
                    read_only=is_checking
                    on_value_change=type_code
                    on_value_complete=complete_code
                    class="gap-1.5 @md:gap-2"
                >
                    {slots_view()}
                </OtpField>
                <FieldProblem problem=code_error />
            </Field>
            <p class="bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs">
                "This preview sends no email. The code it accepts is "
                <span class="text-foreground font-medium tabular-nums">{PREVIEW_CODE_LABEL}</span>
            </p>
            <div class="flex flex-col-reverse gap-3 @sm:flex-row @sm:items-center @sm:justify-between">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=is_resent
                    on_click=resend
                    class="text-muted-foreground self-center @sm:self-auto"
                >
                    <AnimatedSize
                        r#as=AnimatedSizeAs::Span
                        axis=SizeAxis::Width
                        content_class="relative flex"
                    >
                        <Swap swap_key=resend_label>{move || resend_label.get()}</Swap>
                    </AnimatedSize>
                </Button>
                <MorphButton
                    r#type="submit"
                    size=ButtonSize::Lg
                    state=sign_in_state
                    labels=sign_in_labels
                    class=sign_in_class
                />
            </div>
        </form>
    }
}

/// The dashed row, or the name and Create it opens into, entering and leaving.
#[component]
fn CreatePart(
    part: &'static str,
    presence: PresenceRow,
    state: Signal<AuthState>,
    on_action: Callback<AuthAction>,
    on_toggle: Callback<()>,
    on_create: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let toggle = move |_: ev::MouseEvent| on_toggle.run(());
    if part == ROW_PART {
        return view! {
            <div style=move || presence.style() node_ref=presence.node()>
                <button
                    type="button"
                    data-create-workspace="true"
                    on:click=toggle
                    class=CREATE_BUTTON
                >
                    <span class="bg-foreground/[0.05] flex size-7 items-center justify-center rounded-md">
                        <PlusIcon class="size-4" />
                    </span>
                    "Create workspace"
                </button>
            </div>
        }
        .into_any();
    }
    let new_name = Signal::derive(move || state.with(|state| state.new_name.clone()));
    let new_name_error = Signal::derive(move || state.with(|state| state.new_name_error.clone()));
    let has_new_name_error = Signal::derive(move || new_name_error.with(Option::is_some));
    let type_name = Callback::new(move |value: String| {
        on_action.run(AuthAction::NewNameTyped { value });
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_create.run(());
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_toggle.run(());
    };
    let max_length = WORKSPACE_NAME_MAX_LENGTH.to_string();
    view! {
        <form
            novalidate=true
            on:submit=submit
            on:keydown=close_on_escape
            class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <Field invalid=has_new_name_error class="gap-0">
                <FieldLabel class="mb-1.5">"Workspace name"</FieldLabel>
                <Input
                    attr:data-new-workspace="true"
                    attr:autocomplete="organization"
                    attr:placeholder="Your team or company"
                    attr:maxlength=max_length
                    value=new_name
                    on_value_change=type_name
                />
                <FieldProblem problem=new_name_error />
            </Field>
            <div class="flex justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=toggle
                >
                    "Cancel"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm>
                    "Create and open"
                </Button>
            </div>
        </form>
    }
    .into_any()
}

/// An empty slot that invites an addition: a dashed row that opens into a name and Create.
#[component]
fn CreateRow(
    state: Signal<AuthState>,
    on_action: Callback<AuthAction>,
    on_toggle: Callback<()>,
    on_create: Callback<()>,
) -> impl IntoView {
    let is_creating = Memo::new(move |_| state.with(|state| state.is_creating));
    let shown = Signal::derive(move || create_part_of(is_creating.get()));
    let parts = use_swap(shown, |part: &&'static str| *part);
    view! {
        <For each=move || parts.rows() key=|row| row.key let:row>
            <CreatePart
                part=row.key
                presence=row.presence
                state=state
                on_action=on_action
                on_toggle=on_toggle
                on_create=on_create
            />
        </For>
    }
}

/// The mark of the workspace travels from its row to the middle of the card when it opens.
#[component]
fn WorkspaceMark(
    workspace: Workspace,
    marks: TravelGroup,
    #[prop(optional)] is_large: bool,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel_motion = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let group = marks.part(&workspace.id);
    let travel = use_travel(group, travel_motion);
    let mark_class = mark_class_of(is_large);
    view! {
        <span node_ref=travel.node() class="flex shrink-0">
            <CompanyMark seed=workspace.name size=CompanyMarkSize::Lg class=mark_class />
        </span>
    }
}

/// One workspace to open: its mark, name and member count.
#[component]
fn WorkspaceRow(
    workspace: Workspace,
    pressed: Signal<Option<&'static str>>,
    marks: TravelGroup,
    on_pick: Callback<String>,
) -> impl IntoView {
    let press_key = format!("workspace-{}", workspace.id);
    let row_class = move || {
        let is_pressed = pressed.with(|pressed| *pressed == Some(press_key.as_str()));
        let pressed_class = pressed_quiet_of(is_pressed);
        cn(&[ROW, pressed_class])
    };
    let id = workspace.id.clone();
    let picked_id = workspace.id.clone();
    let pick = move |_: ev::MouseEvent| on_pick.run(picked_id.clone());
    let name = workspace.name.clone();
    let members = members_of(workspace.members);
    view! {
        <li>
            <button type="button" data-workspace=id on:click=pick class=row_class>
                <WorkspaceMark workspace=workspace marks=marks />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{name}</span>
                    <span class="text-muted-foreground text-xs">{members}</span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
            </button>
        </li>
    }
}

/// The workspaces the person belongs to, and a way to make one.
#[component]
pub fn WorkspaceStep(
    state: Signal<AuthState>,
    pressed: Signal<Option<&'static str>>,
    marks: TravelGroup,
    on_action: Callback<AuthAction>,
    on_pick: Callback<String>,
    on_toggle_create: Callback<()>,
    on_create: Callback<()>,
    on_restart: Callback<()>,
) -> impl IntoView {
    let account = move || state.with(|state| state.account.clone());
    let workspaces = Memo::new(move |_| state.with(|state| state.workspaces.clone()));
    let restart = move |_: ev::MouseEvent| on_restart.run(());
    view! {
        <CardHead
            mark=|| view! { <Avatar seed=PERSON_NAME class="size-10" /> }
            title="Pick a workspace"
        >
            "Signed in as "
            <span class="text-foreground font-medium break-all">{account}</span>
            ". "
            <Button
                r#type="button"
                variant=ButtonVariant::Link
                on_click=restart
                class="h-auto px-0 text-[13px]"
            >
                "Not you?"
            </Button>
        </CardHead>
        <div class="flex flex-col gap-1.5">
            <ul aria-label="Your workspaces" class="flex flex-col gap-1.5">
                <For
                    each=move || workspaces.get()
                    key=|workspace| workspace.id.clone()
                    let:workspace
                >
                    <WorkspaceRow
                        workspace=workspace
                        pressed=pressed
                        marks=marks
                        on_pick=on_pick
                    />
                </For>
            </ul>
            <CreateRow
                state=state
                on_action=on_action
                on_toggle=on_toggle_create
                on_create=on_create
            />
        </div>
    }
}

/// The picked workspace on its way in.
#[component]
pub fn OpeningStep(workspace: Workspace, marks: TravelGroup) -> impl IntoView {
    let title = format!("Opening {}", workspace.name);
    view! {
        <div class="flex flex-col items-center gap-4 py-4 text-center">
            <WorkspaceMark workspace=workspace marks=marks is_large=true />
            <div class="flex flex-col items-center gap-1.5">
                <h1
                    data-step-heading="true"
                    tabindex="-1"
                    class="flex items-center gap-2 text-xl font-semibold text-balance outline-none"
                >
                    <LoaderCircleIcon class="text-muted-foreground size-5 shrink-0 animate-spin" />
                    {title}
                </h1>
                <p class="text-muted-foreground text-[13px]">"Loading its projects and timesheets"</p>
            </div>
        </div>
    }
}

/// The person is in: the workspace, who they are, and the ways out.
#[component]
pub fn DoneStep(
    workspace: Workspace,
    account: String,
    marks: TravelGroup,
    on_switch: Callback<()>,
    on_restart: Callback<()>,
) -> impl IntoView {
    let title = format!("You are in {}", workspace.name);
    let members = members_of(workspace.members);
    let members_line = format!("{members}. Signed in as ");
    let switch = move |_: ev::MouseEvent| on_switch.run(());
    let restart = move |_: ev::MouseEvent| on_restart.run(());
    view! {
        <div class="flex flex-col items-center gap-5 py-2 text-center">
            <span class="relative flex">
                <WorkspaceMark workspace=workspace marks=marks is_large=true />
                <StatusOrb
                    tone=StatusOrbTone::Success
                    size=StatusOrbSize::Sm
                    class="absolute -end-2.5 -bottom-2.5"
                />
            </span>
            <div class="flex flex-col items-center gap-1.5">
                <h1
                    data-step-heading="true"
                    tabindex="-1"
                    class="text-xl font-semibold text-balance outline-none"
                >
                    {title}
                </h1>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    {members_line}
                    <span class="text-foreground font-medium break-all">{account}</span>
                </p>
            </div>
            <div class="flex flex-wrap justify-center gap-2">
                <Button r#type="button" variant=ButtonVariant::Outline on_click=switch>
                    "Switch workspace"
                </Button>
                <Button r#type="button" variant=ButtonVariant::Ghost on_click=restart>
                    "Sign out"
                </Button>
            </div>
        </div>
    }
}
