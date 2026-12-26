use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CalendarIcon, EyeIcon, MailIcon, TriangleAlertIcon, UserShieldIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::ENTER;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::auth_card::{AuthCard, StepSwap};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

const JOIN_MS: u64 = 1100;

const INVITED_EMAIL: &str = "ines@quillmoor.example";

const OTHER_EMAIL: &str = "ines.valcourt@postbox.example";

const TEAM: [&str; 4] = [
    "Oskar Vell",
    "Priya Sandhill",
    "Tomas Reyle",
    "Amara Dunfield",
];

const FACE: &str = "ring-card size-8 ring-2 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity";

const FACT: &str = "flex items-start gap-3 px-3 py-2.5";

const FACT_ICON: &str = "text-muted-foreground mt-px size-4 shrink-0";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    WrongAccount,
    Ready,
    Joining,
    Joined,
    Declined,
}

fn step_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Joined => "joined",
        Stage::Declined => "declined",
        _ => "invitation",
    }
}

fn morph_of(stage: Stage) -> MorphState {
    if stage == Stage::Joining {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn join_labels() -> MorphLabels {
    MorphLabels::new("Join Quillmoor", "Joining", "Joined")
}

fn own_face_of(stage: Stage) -> &'static str {
    if stage == Stage::Joined {
        return "scale-100 opacity-100";
    }
    "-me-6 scale-90 opacity-0"
}

fn team_size_of(stage: Stage) -> usize {
    if stage == Stage::Joined {
        return TEAM.len() + 1;
    }
    TEAM.len()
}

#[component]
fn TeamFaces(stage: RwSignal<Stage>) -> impl IntoView {
    let own_class = Signal::derive(move || cn(&[FACE, own_face_of(stage.get())]));
    let size = move || count_of(team_size_of(stage.get()), "person", Some("people"));
    let faces = TEAM
        .iter()
        .map(|name| view! { <Avatar seed=*name class=FACE /> });
    view! {
        <div class="flex flex-col items-center gap-3">
            <CompanyMark seed="Quillmoor" class="size-14 rounded-xl" />
            <div class="flex items-center gap-2.5">
                <div aria-hidden="true" class="flex -space-x-2">
                    {faces.collect_view()}
                    <Avatar seed="Ines Valcourt" class=own_class />
                </div>
                <span class="text-muted-foreground text-xs tabular-nums">{size}</span>
            </div>
        </div>
    }
}

#[component]
fn Facts() -> impl IntoView {
    view! {
        <dl class="bg-foreground/[0.03] flex flex-col rounded-lg py-1 text-[13px]">
            <div class=FACT>
                <UserShieldIcon class=FACT_ICON />
                <dt class="text-muted-foreground w-20 shrink-0">"Your role"</dt>
                <dd>"Member"</dd>
            </div>
            <div class=FACT>
                <EyeIcon class=FACT_ICON />
                <dt class="text-muted-foreground w-20 shrink-0">"You will see"</dt>
                <dd class="text-pretty">"Projects, comments and the names of the team"</dd>
            </div>
            <div class=FACT>
                <CalendarIcon class=FACT_ICON />
                <dt class="text-muted-foreground w-20 shrink-0">"Open until"</dt>
                <dd>"Friday 16 January"</dd>
            </div>
        </dl>
    }
}

#[component]
pub fn AuthKit27() -> impl IntoView {
    let stage = RwSignal::new(Stage::WrongAccount);
    let timeouts = use_timeouts();
    let step_key = Signal::derive(move || step_key_of(stage.get()));
    let shown_key = Memo::new(move |_| step_key_of(stage.get()));
    let is_wrong = move || stage.get() == Stage::WrongAccount;
    let is_joining = Signal::derive(move || stage.get() == Stage::Joining);
    let morph = Signal::derive(move || morph_of(stage.get()));
    let join = move |_: ev::MouseEvent| {
        stage.set(Stage::Joining);
        timeouts.schedule(move || stage.set(Stage::Joined), JOIN_MS);
    };
    let decline = move |_: ev::MouseEvent| stage.set(Stage::Declined);
    let get_ready = move |_: ev::MouseEvent| stage.set(Stage::Ready);
    let open = move |_: ev::MouseEvent| {
        toast::message("Quillmoor would open here", ToastOptions::new());
    };

    let joined_step = move || {
        view! {
            <div role="status" class="flex flex-col gap-1.5 text-center">
                <h2 class="text-lg font-semibold text-balance">"You are in"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Oskar has been told. Quillmoor is now in your organisation switcher."
                </p>
            </div>
            <Button size=ButtonSize::Lg class="w-full" on_click=open>
                "Open Quillmoor"
            </Button>
        }
        .into_any()
    };
    let declined_step = move || {
        view! {
            <div role="status" class="flex flex-col gap-1.5 text-center">
                <h2 class="text-lg font-semibold text-balance">"Invitation declined"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Nobody is notified. The link still works until Friday 16 January."
                </p>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                class="w-full"
                on_click=get_ready
            >
                "Look at the invitation again"
            </Button>
        }
        .into_any()
    };
    let answer = move || {
        view! {
            <div class=cn(&["flex flex-col gap-2", ENTER])>
                <MorphButton
                    state=morph
                    labels=join_labels()
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=join
                />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Lg
                    disabled=is_joining
                    on_click=decline
                >
                    "Decline"
                </Button>
            </div>
        }
    };
    let invitation_step = move || {
        view! {
            <div class="flex flex-col gap-1.5 text-center">
                <h2 class="text-lg font-semibold text-balance">"Join Quillmoor"</h2>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Oskar Vell invited "
                    <span class="text-foreground font-medium [overflow-wrap:anywhere]">{INVITED_EMAIL}</span>
                </p>
            </div>
            <Facts />
            <Show when=is_wrong fallback=answer>
                <div
                    role="alert"
                    class="bg-warning/10 flex flex-col gap-3 rounded-lg p-3 text-[13px]"
                >
                    <p class="text-warning-foreground flex items-start gap-2 text-pretty">
                        <TriangleAlertIcon class="mt-px size-4 shrink-0" />
                        <span>
                            "You are signed in as "
                            <span class="font-medium [overflow-wrap:anywhere]">{OTHER_EMAIL}</span>
                            ". This invitation is for your other address."
                        </span>
                    </p>
                    <Button on_click=get_ready>
                        <MailIcon />
                        "Switch to the invited account"
                    </Button>
                </div>
            </Show>
        }
        .into_any()
    };
    let step = move || match shown_key.get() {
        "joined" => joined_step(),
        "declined" => declined_step(),
        _ => invitation_step(),
    };

    view! {
        <AuthCard footer=|| "You can leave an organisation whenever you want, from its settings.">
            <TeamFaces stage=stage />
            <StepSwap step_key=step_key>{step}</StepSwap>
        </AuthCard>
    }
}
