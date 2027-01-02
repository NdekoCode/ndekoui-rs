use ndekoui_gpui::icons::{ChevronsUpDownIcon, CreditCardIcon, UserRoundPlusIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look, notice,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoleName {
    Owner,
    Editor,
    Viewer,
}

impl RoleName {
    fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Editor => "Editor",
            Self::Viewer => "Viewer",
        }
    }

    fn can_invite(self) -> bool {
        self != Self::Viewer
    }

    fn can_pay(self) -> bool {
        self == Self::Owner
    }
}

#[derive(Clone)]
struct Organisation {
    name: &'static str,
    role: RoleName,
}

static ORGANISATIONS: [Organisation; 3] = [
    Organisation {
        name: "Halden",
        role: RoleName::Owner,
    },
    Organisation {
        name: "Harbor Freight Co",
        role: RoleName::Editor,
    },
    Organisation {
        name: "Kestrel Studio",
        role: RoleName::Viewer,
    },
];

fn reason_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .text_xs()
        .line_height(rems(1.0))
}

fn organisation_of(name: &str) -> &'static Organisation {
    let found = ORGANISATIONS
        .iter()
        .find(|organisation| organisation.name == name);
    found.unwrap_or(&ORGANISATIONS[0])
}

fn hint_of(organisation: &Organisation) -> String {
    let role = organisation.role.label();
    format!("{role} at {}", organisation.name)
}

pub struct UserMenu08 {
    key: Key,
}

component!(UserMenu08);
ndekoui_gpui::default_new!(UserMenu08);

#[allow(dead_code)]
impl UserMenu08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || ORGANISATIONS[0].name.to_string());
        let organisation = organisation_of(&chosen());
        let role = organisation.role;
        let can_invite = role.can_invite();
        let can_pay = role.can_pay();
        FaceStage::new()
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(face_trigger_look())
                            .child(Face::new().name("Naomi Adler").hint(hint_of(organisation)))
                            .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(17.0)))
                            .child(DropdownMenuLabel::new().child("Work as"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(chosen())
                                    .on_value_change(move |next: String| chosen.set(next))
                                    .children(ORGANISATIONS.iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.name)
                                            .value(option.name)
                                            .child(
                                                CompanyMark::new()
                                                    .seed(option.name)
                                                    .size(CompanyMarkSize::Sm),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(option.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(option.role.label()),
                                            )
                                    })),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(notice("The list of members would open here"))
                                    .child(UsersIcon::new())
                                    .child("Members"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .disabled(!can_invite)
                                    .on_click(notice("The invitation form would open here"))
                                    .child(UserRoundPlusIcon::new())
                                    .child("Invite")
                                    .when(!can_invite, |parent| {
                                        parent
                                            .child(div().look(reason_look()).child("Editors only"))
                                    }),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .disabled(!can_pay)
                                    .on_click(notice("Billing would open here"))
                                    .child(CreditCardIcon::new())
                                    .child("Billing")
                                    .when(!can_pay, |parent| {
                                        parent.child(div().look(reason_look()).child("Owner only"))
                                    }),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(hint_of(organisation)))
    }
}
