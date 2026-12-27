pub mod audit_page;
pub mod choice_select;
pub mod console;
pub mod data;
pub mod domains_page;
pub mod keys_page;
pub mod members_page;
pub mod navigation;
pub mod panel;
pub mod parts;
pub mod password_field;
pub mod profile_page;
pub mod roles_page;
pub mod rules;
pub mod security_page;
pub mod sessions_page;
pub mod sso_page;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LogOutIcon, MenuIcon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::audit_page::AuditPage;
use self::console::{Console, use_console};
use self::data::{ORGANISATION_NAME, Section};
use self::domains_page::DomainsPage;
use self::keys_page::KeysPage;
use self::members_page::MembersPage;
use self::navigation::Navigation;
use self::parts::StepTitle;
use self::profile_page::ProfilePage;
use self::roles_page::RolesPage;
use self::security_page::SecurityPage;
use self::sessions_page::SessionsPage;
use self::sso_page::SsoPage;

fn line_of(section: Section) -> &'static str {
    match section {
        Section::Profile => "How others see you in Mossbridge.",
        Section::Security => "How you prove it is you.",
        Section::Sessions => "Every device signed in to your account.",
        Section::Members => "Who belongs to the organisation, and what they are.",
        Section::Roles => "What each role can do.",
        Section::Domains => "Prove which web addresses are yours.",
        Section::SingleSignOn => "Let people sign in with your own provider.",
        Section::Keys => "Keys let your tools talk to Mossbridge.",
        Section::Audit => "Everything that changed, newest first.",
    }
}

#[component]
fn SignedOut(console: Console) -> impl IntoView {
    view! {
        <main
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full items-center justify-center px-4 py-8"
        >
            <AuthCard>
                <AuthHead
                    title="You are signed out"
                    mark=move || {
                        view! {
                            <AuthMark>
                                <LogOutIcon />
                            </AuthMark>
                        }
                    }
                >
                    "Your settings are saved."
                </AuthHead>
                <Button
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=move |_: ev::MouseEvent| console.sign_in()
                >
                    "Sign in again"
                </Button>
            </AuthCard>
        </main>
    }
}

#[component]
fn ConfirmDialog(console: Console) -> impl IntoView {
    let is_asking = console.is_asking;
    let ask = console.ask;
    view! {
        <AlertDialog open=is_asking on_open_change=move |next: bool| is_asking.set(next)>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{move || ask.get().title()}</AlertDialogTitle>
                    <AlertDialogDescription>{move || ask.get().line()}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        on_click=move |_: ev::MouseEvent| console.confirm()
                    >
                        {move || ask.get().action()}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

fn page_of(console: Console, section: Section) -> AnyView {
    match section {
        Section::Profile => view! { <ProfilePage console=console /> }.into_any(),
        Section::Security => view! { <SecurityPage console=console /> }.into_any(),
        Section::Sessions => view! { <SessionsPage console=console /> }.into_any(),
        Section::Members => view! { <MembersPage console=console /> }.into_any(),
        Section::Roles => view! { <RolesPage console=console /> }.into_any(),
        Section::Domains => view! { <DomainsPage console=console /> }.into_any(),
        Section::SingleSignOn => view! { <SsoPage console=console /> }.into_any(),
        Section::Keys => view! { <KeysPage console=console /> }.into_any(),
        Section::Audit => view! { <AuditPage console=console /> }.into_any(),
    }
}

#[component]
fn SignedIn(console: Console) -> impl IntoView {
    let is_menu_open = console.is_menu_open;
    let step_key = Signal::derive(move || console.section.get().key());
    let shown_section = move || {
        let section = console.section.get();
        let takes_focus = console.has_moved.get_untracked();
        view! {
            <StepTitle title=section.label() takes_focus=takes_focus>
                {line_of(section)}
            </StepTitle>
            {page_of(console, section)}
        }
    };
    view! {
        <div
            data-auth-page="true"
            class="bg-background text-foreground flex min-h-dvh w-full max-lg:flex-col"
        >
            <aside class="bg-sidebar sticky top-0 hidden h-dvh w-60 shrink-0 overflow-y-auto p-3 lg:block">
                <Navigation console=console />
            </aside>
            <header class="bg-sidebar flex items-center gap-2 px-3 py-2 lg:hidden">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Open the settings menu"
                    on_click=move |_: ev::MouseEvent| is_menu_open.set(true)
                >
                    <MenuIcon />
                </Button>
                <p class="truncate text-sm font-semibold">{ORGANISATION_NAME}</p>
            </header>
            <Sheet open=is_menu_open on_open_change=move |next: bool| is_menu_open.set(next)>
                <SheetContent
                    side=SheetSide::Left
                    show_close_button=false
                    class="bg-sidebar w-72 gap-0 overflow-y-auto p-3"
                >
                    <SheetTitle class="sr-only">"Settings menu"</SheetTitle>
                    <Navigation console=console />
                </SheetContent>
            </Sheet>
            <main class="min-w-0 flex-1 px-4 py-8 sm:px-8">
                <div class="relative mx-auto w-full max-w-2xl">
                    <StepSwap step_key=step_key>{shown_section}</StepSwap>
                </div>
            </main>
            <ConfirmDialog console=console />
        </div>
    }
}

#[component]
pub fn AuthFlow04() -> impl IntoView {
    let console = use_console();
    move || {
        if console.is_signed_in.get() {
            return view! { <SignedIn console=console /> }.into_any();
        }
        view! { <SignedOut console=console /> }.into_any()
    }
}
