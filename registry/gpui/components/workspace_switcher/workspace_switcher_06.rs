use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{CheckIcon, ChevronsUpDownIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    WorkspaceFace, count_text, switch_chevron_look, switch_trigger_look,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Invitation {
    name: &'static str,
    host: &'static str,
}

const INVITATIONS: [Invitation; 2] = [
    Invitation {
        name: "Lumen Books",
        host: "Rosa Lind",
    },
    Invitation {
        name: "Northlight Dental",
        host: "Mika Sorel",
    },
];

const OWN: [&str; 2] = ["Halden", "Kestrel Studio"];

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn heading_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_2()
        .pt_2()
        .pb_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

fn invitation_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2p5()
        .px_2()
        .py_1p5()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.opacity(0.0))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring(px(2.0), theme().card)
        .absolute()
        .top_1p5()
        .left_8()
        .size_2p5()
        .rounded_full()
}

fn hint_of(waiting: u32) -> String {
    if waiting == 0 {
        return "No invitation waiting".to_string();
    }
    count_text(waiting, "invitation", "invitations")
}

struct InvitationRow {
    key: Key,
    invitation: Invitation,
    on_accept: EventHandler<Invitation>,
    on_decline: EventHandler<Invitation>,
}

component!(InvitationRow);

impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: Invitation) -> Self {
        Self {
            key: Key::here(),
            invitation,
            on_accept: Callback::new(|_| {}),
            on_decline: Callback::new(|_| {}),
        }
    }

    pub fn on_accept(mut self, on_accept: impl Fn(Invitation) + 'static) -> Self {
        self.on_accept = Callback::new(on_accept);
        self
    }

    pub fn on_decline(mut self, on_decline: impl Fn(Invitation) + 'static) -> Self {
        self.on_decline = Callback::new(on_decline);
        self
    }
}

impl RenderOnce for InvitationRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            invitation,
            on_accept,
            on_decline,
            ..
        } = self;

        div()
            .look(invitation_look())
            .child(
                CompanyMark::new()
                    .look(Look::new().size_7().rounded(theme().radius_md))
                    .seed(invitation.name),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(invitation.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("From {}", invitation.host)),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .aria_label(format!("Decline {}", invitation.name))
                    .on_click({
                        let invitation = invitation.clone();
                        move |_| on_decline.call(invitation)
                    })
                    .child("Decline"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_label(format!("Join {}", invitation.name))
                    .on_click(move |_| on_accept.call(invitation))
                    .child("Join"),
            )
    }
}

pub struct WorkspaceSwitcher06 {
    key: Key,
}

component!(WorkspaceSwitcher06);
ndekoui_gpui::default_new!(WorkspaceSwitcher06);

#[allow(dead_code)]
impl WorkspaceSwitcher06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = use_signal(window, cx, || OWN.to_vec());
        let waiting = use_signal(window, cx, || INVITATIONS.to_vec());
        let chosen = use_signal(window, cx, || OWN[0]);
        let is_open = use_signal(window, cx, || false);
        let hint = hint_of(waiting.read().len() as u32);
        let has_waiting = !waiting.read().is_empty();
        let accept = {
            let own = own.clone();
            let waiting = waiting.clone();
            move |invitation: Invitation| {
                waiting.write().retain(|other| *other != invitation);
                own.write().push(invitation.name);
                toast::success("You joined the workspace", ToastOptions::new());
            }
        };
        let decline = {
            let waiting = waiting.clone();
            move |invitation: Invitation| {
                waiting.write().retain(|other| *other != invitation);
                let undo = ToastAction::new("Undo", {
                    let waiting = waiting.clone();
                    move |_: &ClickEvent| {
                        let waiting = waiting;
                        waiting.write().push(invitation);
                    }
                });
                toast::message("Invitation declined", ToastOptions::new().action(undo));
            }
        };
        div()
            .look(Look::new().relative().w_full().max_w_72())
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(switch_trigger_look())
                            .child(WorkspaceFace::new().name(chosen()).hint(hint.clone()))
                            .child(ChevronsUpDownIcon::new().look(switch_chevron_look()))
                            .when(has_waiting, |parent| {
                                parent.child(div().look(dot_look()).data("aria-hidden", true))
                            }),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w_80().max_w(vw(100.0) + px(-32.0)).p_1())
                            .align(Align::Start)
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::Group)
                                    .aria_label("Your workspaces")
                                    .children(own().into_iter().map(|name| {
                                        html::button()
                                            .key(name)
                                            .look(row_look())
                                            .aria_pressed(chosen() == name)
                                            .on_click({
                                                let chosen = chosen.clone();
                                                let is_open = is_open.clone();
                                                let name = name;
                                                move |_| {
                                                    chosen.set(name);
                                                    is_open.set(false);
                                                }
                                            })
                                            .child(
                                                CompanyMark::new()
                                                    .look(
                                                        Look::new()
                                                            .size_5()
                                                            .rounded(theme().radius_sm),
                                                    )
                                                    .seed(name),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(name),
                                            )
                                            .when(chosen() == name, |parent| {
                                                parent.child(CheckIcon::new())
                                            })
                                    })),
                            )
                            .when(has_waiting, |parent| {
                                parent
                                    .child(div().look(heading_look()).child("Invitations"))
                                    .child(div().look(Look::new()).role(Role::List).children(
                                        waiting().into_iter().map(|invitation| {
                                            InvitationRow::new(invitation)
                                                .key(invitation.name)
                                                .on_accept(accept)
                                                .on_decline(decline)
                                        }),
                                    ))
                            }),
                    ),
            )
            .child(LiveRegion::new().message(hint))
    }
}
