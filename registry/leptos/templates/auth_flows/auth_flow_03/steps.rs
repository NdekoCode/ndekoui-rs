use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, ChevronRightIcon, PlusIcon, UsersIcon};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::choices::{ChoiceChips, ColorChoice};
use super::data::{ADDRESS_HOST, INVITE_CODE, ORGANISATION, SIZES, Step, Way};
use super::parts::{PreviewNote, StepTitle, TextField};
use super::rules::slug_of;
use super::session::Session;

const WAY: &str = "bg-card hairline-ring ring-border hover:ring-foreground/20 focus-visible:ring-ring/25 group flex w-full cursor-pointer items-center gap-4 rounded-xl p-4 text-left outline-none transition-[box-shadow,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100";

const WAY_MARK: &str =
    "keycap-3d text-primary-ink flex size-10 shrink-0 items-center justify-center rounded-lg";

fn address_line_of(name: &str) -> String {
    let slug = slug_of(name);
    if slug.is_empty() {
        return format!("Your address will end in {ADDRESS_HOST}");
    }
    format!("Your address will be {slug}.{ADDRESS_HOST}")
}

#[component]
pub fn BackButton(session: Session, step: Step) -> impl IntoView {
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            on_click=move |_: ev::MouseEvent| session.go_to(step)
        >
            <ArrowLeftIcon />
            "Back"
        </Button>
    }
}

#[component]
pub fn ChoiceStep(session: Session) -> impl IntoView {
    let takes_focus = session.has_moved.get_untracked();
    view! {
        <StepTitle title="Where will you work?" takes_focus=takes_focus>
            "Start an organisation, or join one that already exists."
        </StepTitle>
        <div class="flex flex-col gap-3">
            <button type="button" class=WAY on:click=move |_| session.start(Way::Create)>
                <span aria-hidden="true" class=WAY_MARK>
                    <PlusIcon class="size-4.5" />
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="text-sm font-medium">"Create an organisation"</span>
                    <span class="text-muted-foreground text-[13px]">
                        "You name it, invite people and pick a plan."
                    </span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4" />
            </button>
            <button type="button" class=WAY on:click=move |_| session.start(Way::Join)>
                <span aria-hidden="true" class=WAY_MARK>
                    <UsersIcon class="size-4.5" />
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="text-sm font-medium">"Join with an invitation"</span>
                    <span class="text-muted-foreground text-[13px]">"Someone sent you a code."</span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4" />
            </button>
        </div>
    }
}

#[component]
pub fn DetailsStep(session: Session) -> impl IntoView {
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        session.save_details();
    };
    let address_line = move || session.name.with(|name| address_line_of(name));
    view! {
        <StepTitle title="Name your organisation" takes_focus=true>
            "Members see the name and the colour."
        </StepTitle>
        <form novalidate=true on:submit=submit class="flex flex-col gap-5">
            <div class="flex flex-col gap-1.5">
                <TextField
                    label="Organisation name"
                    autocomplete="organization"
                    placeholder="Quarry Lane Repairs"
                    value=session.name
                    error=session.name_error
                />
                <p class="text-muted-foreground text-xs break-all">{address_line}</p>
            </div>
            <ChoiceChips label="How many people?" options=&SIZES value=session.size />
            <ColorChoice label="Colour" value=session.color />
            <div class="flex gap-2">
                <BackButton session=session step=Step::Choice />
                <SubmitButton
                    label="Continue"
                    working_label="Saving"
                    is_working=false
                    class="min-w-0 flex-1"
                />
            </div>
        </form>
    }
}

#[component]
pub fn CodeStep(session: Session) -> impl IntoView {
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        session.check_invitation();
    };
    view! {
        <StepTitle title="Enter your invitation code" takes_focus=true>
            "It is at the bottom of the email you received."
        </StepTitle>
        <form novalidate=true on:submit=submit class="flex flex-col gap-4">
            <TextField
                label="Invitation code"
                placeholder="ABC-0000"
                value=session.code
                error=session.code_error
                read_only=session.is_checking
            />
            <PreviewNote text="The code in this preview is" secret=INVITE_CODE />
            <div class="flex gap-2">
                <BackButton session=session step=Step::Choice />
                <SubmitButton
                    label="Find the organisation"
                    working_label="Looking"
                    is_working=session.is_checking
                    class="min-w-0 flex-1"
                />
            </div>
        </form>
    }
}

#[component]
pub fn OrganisationStep(session: Session) -> impl IntoView {
    let members = ORGANISATION
        .members
        .map(|member| view! { <Avatar seed=member class="ring-card size-7 ring-2" /> });
    view! {
        <StepTitle title="Is this the right place?" takes_focus=true>
            {format!("{} invited you as a member.", ORGANISATION.invited_by)}
        </StepTitle>
        <div class="bg-card hairline-ring ring-border flex items-center gap-4 rounded-xl p-4">
            <CompanyMark seed=ORGANISATION.name size=CompanyMarkSize::Lg />
            <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-medium">{ORGANISATION.name}</p>
                <p class="text-muted-foreground truncate text-xs">{ORGANISATION.line}</p>
            </div>
            <div aria-hidden="true" class="flex -space-x-2 max-sm:hidden">
                {members.collect_view()}
            </div>
        </div>
        <div class="flex gap-2">
            <BackButton session=session step=Step::Code />
            <Button
                size=ButtonSize::Lg
                class="min-w-0 flex-1"
                on_click=move |_: ev::MouseEvent| session.prepare()
            >
                {format!("Join {}", ORGANISATION.name)}
            </Button>
        </div>
    }
}
