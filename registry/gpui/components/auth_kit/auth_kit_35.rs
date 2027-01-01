use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{
    CircleCheckIcon, CreditCardIcon, FolderIcon, Icon, KeyIcon, TriangleAlertIcon, UsersIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, RowText, enter_look, glyph, icon_tile_look, panel_foot_look,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const DELETE_MS: u64 = 1200;

const PHRASE: &str = "delete my account";

const HEIRS: [&str; 3] = ["Oskar Lindqvist-Moreau", "Priya Sandhill", "Tomas Reyle"];

#[derive(Clone, Copy)]
struct Loss {
    icon: Icon,
    title: &'static str,
    line: &'static str,
}

const LOSSES: [Loss; 3] = [
    Loss {
        icon: FolderIcon,
        title: "12 private projects",
        line: "Shared projects stay with their organisation",
    },
    Loss {
        icon: KeyIcon,
        title: "3 passkeys and 2 API keys",
        line: "Anything that uses these keys stops working",
    },
    Loss {
        icon: CreditCardIcon,
        title: "Your personal plan",
        line: "It ends today and nothing more is charged",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Deleting,
    Scheduled,
}

fn is_confirmed(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case(PHRASE)
}

fn heir_items() -> Vec<ItemLabel> {
    HEIRS
        .iter()
        .map(|name| ItemLabel::new(*name, *name))
        .collect()
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Deleting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn delete_labels() -> MorphLabels {
    MorphLabels::new("Delete account", "Deleting", "Deleted")
}

fn hint_of(heir: Option<&str>, is_typed: bool) -> &'static str {
    if heir.is_none() {
        return "Hand over Fernhollow first";
    }
    if !is_typed {
        return "Type the phrase to go on";
    }
    "You can change your mind for 14 days"
}

struct OwnershipBlock {
    key: Key,
    heir: Option<String>,
    on_transfer: EventHandler<String>,
}

component!(OwnershipBlock);

impl OwnershipBlock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            heir: None,
            on_transfer: Callback::new(|_| {}),
        }
    }

    pub fn heir(mut self, heir: impl Into<String>) -> Self {
        self.heir = Some(heir.into());
        self
    }

    pub fn on_transfer(mut self, on_transfer: impl Fn(String) + 'static) -> Self {
        self.on_transfer = Callback::new(on_transfer);
        self
    }
}

impl RenderOnce for OwnershipBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            heir, on_transfer, ..
        } = self;

        let picked = use_signal(window, cx, || None::<String>);
        let has_picked = picked.read().is_some();
        let transfer = {
            let picked = picked.clone();
            move |_: ClickEvent| {
                let chosen = picked.peek().clone();
                if let Some(name) = chosen {
                    on_transfer.call(name);
                }
            }
        };
        if let Some(name) = heir {
            return div()
                .look(cn([
                    Look::new()
                        .bg(theme().success.opacity(0.1))
                        .text_color(theme().success_foreground)
                        .mx_4()
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded(theme().radius_lg)
                        .p_3()
                        .sm(|look| look.mx_5()),
                    enter_look(),
                ]))
                .role(Role::Status)
                .child(CircleCheckIcon::new().look(Look::new().size_4().flex_shrink_0()))
                .child(format!("{name} now owns Fernhollow"))
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.1))
                    .mx_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .sm(|look| look.mx_5()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().warning_foreground)
                            .flex()
                            .items_start()
                            .gap_2(),
                    )
                    .child(
                        TriangleAlertIcon::new()
                            .look(Look::new().mt_px().size_4().flex_shrink_0()),
                    )
                    .child(
                        "You are the only owner of Fernhollow. Choose who takes over its 14 members.",
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().flex_basis(rems(12.0)))
                            .child(
                                Select::new()
                                    .items(heir_items())
                                    .value(picked())
                                    .on_value_change(move |name: Option<String>| {
                                        picked.set(name)
                                    })
                                    .child(
                                        SelectTrigger::new()
                                            .look(
                                                Look::new()
                                                    .w_full()
                                                    .when_data(
                                                        "placeholder",
                                                        |look| look.text_color(theme().muted_foreground),
                                                    ),
                                            )
                                            .aria_label("New owner")
                                            .child(SelectValue::new().placeholder("New owner")),
                                    )
                                    .child(
                                        SelectContent::new()
                                            .children(
                                                HEIRS
                                                    .into_iter()
                                                    .map(|name| {
                                                        SelectItem::new().key(name).value(name).child(name)
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Secondary)
                            .disabled(!has_picked)
                            .on_click(transfer)
                            .child("Hand over"),
                    ),
            )
            .into_any_element()
    }
}

pub struct AuthKit35 {
    key: Key,
}

component!(AuthKit35);
ndekoui_gpui::default_new!(AuthKit35);

#[allow(dead_code)]
impl AuthKit35 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit35 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let heir = use_signal(window, cx, || None::<String>);
        let typed = use_signal(window, cx, String::new);
        let phase = use_signal(window, cx, || Phase::Editing);
        let timeouts = use_timeouts(window, cx);
        let is_typed = is_confirmed(&typed.read());
        let hint = hint_of(heir().as_deref(), is_typed);
        let is_blocked = heir.read().is_none() || !is_typed;
        let delete = {
            let phase = phase.clone();
            move |_: ClickEvent| {
                phase.set(Phase::Deleting);
                timeouts.schedule(
                    {
                        let phase = phase.clone();
                        move || phase.set(Phase::Scheduled)
                    },
                    DELETE_MS,
                );
            }
        };
        let keep = {
            let phase = phase.clone();
            let typed = typed.clone();
            move |_: ClickEvent| {
                typed.set(String::new());
                phase.set(Phase::Editing);
                toast::success("Your account stays", ToastOptions::new());
            }
        };

        if phase() == Phase::Scheduled {
            return AccountPanel::new()
                .look(Look::new().max_w(rems(36.0)))
                .title("Your account will be deleted on 6 January")
                .line(
                    "Until then nothing is lost. After that, nobody can bring it back.",
                )
                .child(
                    div()
                        .look(
                            cn([
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .px_4()
                                    .pt_2()
                                    .pb_5()
                                    .sm(|look| look.px_5()),
                                enter_look(),
                            ]),
                        )
                        .role(Role::Status)
                        .child(
                            div()
                                .look(
                                    Look::new().text_color(theme().muted_foreground).max_w_72(),
                                )
                                .child(
                                    "We sent a reminder to ines@fernhollow.example with a link to stop this.",
                                ),
                        )
                        .child(Button::new().on_click(keep).child("Keep my account")),
                )
                .into_any_element();
        }

        AccountPanel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Delete your account")
            .line("You have 14 days to change your mind, then this is lost")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_4()
                            .pt_1()
                            .pb_5()
                            .sm(|look| look.px_5()),
                    )
                    .role(Role::List)
                    .children(LOSSES.into_iter().map(|loss| {
                        div()
                            .id(loss.title)
                            .look(Look::new().flex().items_center().gap_3())
                            .child(
                                div()
                                    .look(icon_tile_look())
                                    .child(glyph(loss.icon, Look::new().size_4())),
                            )
                            .child(RowText::new().title(loss.title).line(loss.line))
                    })),
            )
            .child(
                OwnershipBlock::new()
                    .when_some(heir(), |parent, heir| parent.heir(heir))
                    .on_transfer({
                        let heir = heir.clone();
                        move |name: String| heir.set(Some(name))
                    }),
            )
            .child(
                div()
                    .look(Look::new().px_4().py_5().sm(|look| look.px_5()))
                    .child(
                        Field::new()
                            .look(Look::new().gap_1p5())
                            .child(
                                FieldLabel::new().child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Type ")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(PHRASE),
                                        )
                                        .child(" to confirm"),
                                ),
                            )
                            .child(
                                Input::new()
                                    .value(typed())
                                    .on_value_change(move |value: String| typed.set(value)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(panel_foot_look())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .when(heir.read().is_none(), |parent| {
                                parent.child(UsersIcon::new().look(Look::new().size_3p5()))
                            })
                            .child(hint),
                    )
                    .child(
                        MorphButton::new()
                            .state(morph_of(phase()))
                            .labels(delete_labels())
                            .variant(ButtonVariant::Destructive)
                            .disabled(is_blocked)
                            .on_click(delete),
                    ),
            )
            .into_any_element()
    }
}
