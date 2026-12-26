pub mod code_field;
pub mod code_sheet;
pub mod data;
pub mod parts;
pub mod setup_dialog;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FireIcon, Icon, KeyIcon, LockIcon, MailIcon, ShieldCheckIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::switch::Switch;

use self::data::{PERSON, PERSON_EMAIL, PRODUCT_NAME, RECOVERY_CODES, Stage};
use self::parts::{BrandLine, glyph};
use self::setup_dialog::SetupDialog;

fn state_badge_of(is_on: bool) -> BadgeVariant {
    if is_on {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn state_label_of(is_on: bool) -> &'static str {
    if is_on {
        return "On";
    }
    "Off"
}

fn state_line_of(is_on: bool) -> &'static str {
    if is_on {
        return "We ask for a code from your app each time you sign in somewhere new.";
    }
    "Only your password protects this account. Add a code from your phone."
}

#[component]
fn SecurityRow(
    icon: Icon,
    title: &'static str,
    #[prop(into)] line: Signal<String>,
    #[prop(into, optional)] badge: Option<ViewFn>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-x-4 gap-y-3 py-4">
            <span
                aria-hidden="true"
                class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg"
            >
                {glyph(icon, "size-4")}
            </span>
            <div class="min-w-0 flex-1 basis-56">
                <div class="flex items-center gap-2">
                    <p class="text-[13px] font-medium">{title}</p>
                    {badge.map(|badge| badge.run())}
                </div>
                <p class="text-muted-foreground text-xs text-pretty">{move || line.get()}</p>
            </div>
            {children.map(|children| children())}
        </div>
    }
}

#[component]
pub fn Auth14() -> impl IntoView {
    let is_on = RwSignal::new(false);
    let is_dialog_open = RwSignal::new(false);
    let stage = RwSignal::new(Stage::Scan);
    let is_turning_off = RwSignal::new(false);
    let has_alerts = RwSignal::new(true);

    let open_at = move |next: Stage| {
        stage.set(next);
        is_dialog_open.set(true);
    };

    let turn_off = move |_: ev::MouseEvent| {
        is_on.set(false);
        is_turning_off.set(false);
        toast::message("Two-step sign-in is off", ToastOptions::new());
    };

    let code_count = RECOVERY_CODES.len();
    let state_line = Signal::derive(move || state_line_of(is_on.get()).to_string());
    let state_key = Signal::derive(move || is_on.get().to_string());
    let state_badge = move || {
        view! {
            <Swap swap_key=state_key>
                {move || {
                    let on = is_on.get();
                    view! { <Badge variant=state_badge_of(on)>{state_label_of(on)}</Badge> }
                }}
            </Swap>
        }
    };
    let state_action = move || {
        if is_on.get() {
            return view! {
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_: ev::MouseEvent| is_turning_off.set(true)
                >
                    "Turn off"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button on_click=move |_: ev::MouseEvent| open_at(Stage::Scan)>"Set up"</Button>
        }
        .into_any()
    };

    view! {
        <div class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-8 px-4 py-6 sm:px-8">
            <header class="mx-auto flex w-full max-w-2xl items-center justify-between gap-4">
                <BrandLine name=PRODUCT_NAME>
                    <FireIcon class="size-4" />
                </BrandLine>
                <div class="flex min-w-0 items-center gap-2.5">
                    <div class="min-w-0 text-right max-sm:hidden">
                        <p class="truncate text-[13px] font-medium">{PERSON}</p>
                        <p class="text-muted-foreground truncate text-xs">{PERSON_EMAIL}</p>
                    </div>
                    <Avatar seed=PERSON />
                </div>
            </header>
            <main class="mx-auto flex w-full max-w-2xl flex-col gap-6">
                <div class="flex flex-col gap-1.5">
                    <h1 class="text-2xl font-semibold sm:text-3xl">"Sign-in and security"</h1>
                    <p class="text-muted-foreground text-[13px]">"How you prove it is you."</p>
                </div>
                <section class="bg-card hairline-ring ring-border hairline-divide-y divide-border rounded-xl px-5">
                    <SecurityRow icon=LockIcon title="Password" line="Last changed on 4 March" />
                    <div>
                        <SecurityRow
                            icon=ShieldCheckIcon
                            title="Two-step sign-in"
                            line=state_line
                            badge=state_badge
                        >
                            {state_action}
                        </SecurityRow>
                        <Fold open=is_on>
                            <div class="bg-foreground/[0.035] mb-4 flex flex-wrap items-center gap-3 rounded-lg p-3">
                                <KeyIcon class="text-muted-foreground size-4" />
                                <p class="flex-1 text-[13px]">
                                    {format!("{code_count} recovery codes left")}
                                </p>
                                <Button
                                    variant=ButtonVariant::Outline
                                    on_click=move |_: ev::MouseEvent| open_at(Stage::Codes)
                                >
                                    "Show codes"
                                </Button>
                            </div>
                        </Fold>
                    </div>
                    <SecurityRow
                        icon=MailIcon
                        title="Sign-in emails"
                        line="We write to you when a new device signs in."
                    >
                        <Switch
                            attr:aria-label="Sign-in emails"
                            checked=has_alerts
                            on_checked_change=move |next: bool| has_alerts.set(next)
                        />
                    </SecurityRow>
                </section>
            </main>
            <SetupDialog
                is_open=is_dialog_open
                stage=stage
                on_confirmed=move |_: ()| is_on.set(true)
            />
            <AlertDialog
                open=is_turning_off
                on_open_change=move |next: bool| is_turning_off.set(next)
            >
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Turn off two-step sign-in?"</AlertDialogTitle>
                        <AlertDialogDescription>
                            "Your password alone will open this account, and your recovery codes stop working."
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Keep it on"</AlertDialogCancel>
                        <AlertDialogAction variant=ButtonVariant::Destructive on_click=turn_off>
                            "Turn off"
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    }
}
