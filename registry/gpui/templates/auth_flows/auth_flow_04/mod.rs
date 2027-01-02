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

use gpui::Role;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{LogOutIcon, MenuIcon};
use ndekoui_gpui::prelude::*;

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

struct SignedOut {
    key: Key,
    console: Console,
}

component!(SignedOut);

impl SignedOut {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderOnce for SignedOut {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { console, .. } = self;

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .items_center()
                    .justify_center()
                    .px_4()
                    .py_8(),
            )
            .role(Role::Main)
            .data("auth-page", true)
            .child(
                AuthCard::new()
                    .child(
                        AuthHead::new()
                            .title("You are signed out")
                            .mark(AuthMark::new().child(LogOutIcon::new()).into_any_element())
                            .child("Your settings are saved."),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click(move |_| console.sign_in())
                            .child("Sign in again"),
                    ),
            )
    }
}

struct ConfirmDialog {
    key: Key,
    console: Console,
}

component!(ConfirmDialog);

impl ConfirmDialog {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderOnce for ConfirmDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { console, .. } = self;

        let is_asking = console.is_asking;
        let ask = console.ask.cloned();
        AlertDialog::new()
            .open(is_asking())
            .on_open_change(move |next: bool| is_asking.set(next))
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child(ask.title()))
                            .child(AlertDialogDescription::new().child(ask.line())),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Cancel"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| console.confirm())
                                    .child(ask.action()),
                            ),
                    ),
            )
    }
}

pub struct AuthFlow04 {
    key: Key,
}

component!(AuthFlow04);
ndekoui_gpui::default_new!(AuthFlow04);

#[allow(dead_code)]
impl AuthFlow04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthFlow04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let console = use_console(window, cx);
        let is_menu_open = console.is_menu_open;
        let section = console.section.cloned();
        let is_signed_in = console.is_signed_in.cloned();
        if !is_signed_in {
            return SignedOut::new(console).into_any_element();
        }
        let page = Drawing::new({
            let console = console.clone();
            let section = section.clone();
            move || match section {
                Section::Profile => ProfilePage::new(console).into_any_element(),
                Section::Security => SecurityPage::new(console).into_any_element(),
                Section::Sessions => SessionsPage::new(console).into_any_element(),
                Section::Members => MembersPage::new(console).into_any_element(),
                Section::Roles => RolesPage::new(console).into_any_element(),
                Section::Domains => DomainsPage::new(console).into_any_element(),
                Section::SingleSignOn => SsoPage::new(console).into_any_element(),
                Section::Keys => KeysPage::new(console).into_any_element(),
                Section::Audit => AuditPage::new(console).into_any_element(),
            }
        });
        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .max_lg(|look| look.flex_col()),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().sidebar)
                            .sticky()
                            .top_0()
                            .hidden()
                            .h(vh(100.0))
                            .w(rems(15.0))
                            .flex_shrink_0()
                            .overflow_y_scroll()
                            .p_3()
                            .lg(|look| look.block()),
                    )
                    .role(Role::Complementary)
                    .child(Navigation::new(console)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().sidebar)
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .lg(|look| look.hidden()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Open the settings menu")
                            .on_click({
                                let is_menu_open = is_menu_open.clone();
                                move |_| is_menu_open.set(true)
                            })
                            .child(MenuIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(ORGANISATION_NAME),
                    ),
            )
            .child(
                Sheet::new()
                    .open(is_menu_open())
                    .on_open_change(move |next: bool| is_menu_open.set(next))
                    .child(
                        SheetContent::new()
                            .look(
                                Look::new()
                                    .bg(theme().sidebar)
                                    .w_72()
                                    .gap_0()
                                    .overflow_y_scroll()
                                    .p_3(),
                            )
                            .side(SheetSide::Left)
                            .show_close_button(false)
                            .child(
                                SheetTitle::new()
                                    .look(Look::new().sr_only())
                                    .child("Settings menu"),
                            )
                            .child(Navigation::new(console)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .px_4()
                            .py_8()
                            .sm(|look| look.px_8()),
                    )
                    .role(Role::Main)
                    .child(
                        div()
                            .look(Look::new().relative().mx_auto().w_full().max_w(rems(42.0)))
                            .child(StepSwap::new().step_key(section.key()).content({
                                let console = console.clone();
                                move || {
                                    Roots::new()
                                        .child(
                                            StepTitle::new()
                                                .title(section.label())
                                                .takes_focus(*console.has_moved.peek())
                                                .child(line_of(section)),
                                        )
                                        .child(page.clone())
                                }
                            })),
                    ),
            )
            .child(ConfirmDialog::new(console))
            .into_any_element()
    }
}
