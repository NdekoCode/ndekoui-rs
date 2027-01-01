use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::html::ScrollEvent;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    DescriptionElement, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

struct TermsSection {
    title: &'static str,
    text: &'static str,
    items: &'static [&'static str],
}

const TERMS_SECTIONS: [TermsSection; 9] = [
    TermsSection {
        title: "Acceptance of terms",
        text: "By creating an account or using the service, you agree to these terms. If you use it for a company, you confirm that you can accept them on its behalf.",
        items: &[],
    },
    TermsSection {
        title: "Your account",
        text: "Keep your password private and tell us right away if you think someone else used your account. You are responsible for what happens under it.",
        items: &[],
    },
    TermsSection {
        title: "Your content",
        text: "You own what you upload. You give us the permission we need to store, display and back it up so the service works.",
        items: &[],
    },
    TermsSection {
        title: "Acceptable use",
        text: "Do not use the service to:",
        items: &[
            "break the law or the rights of others",
            "send spam or malware",
            "probe or overload our systems",
            "resell access without an agreement with us",
        ],
    },
    TermsSection {
        title: "Payments",
        text: "Paid plans renew automatically until you cancel. Prices can change with 30 days of notice by email.",
        items: &[],
    },
    TermsSection {
        title: "Limitation of liability",
        text: "The service is provided as is. We are not liable for indirect losses, and our total liability is limited to what you paid in the last 12 months.",
        items: &[],
    },
    TermsSection {
        title: "Changes to these terms",
        text: "We email you before a material change takes effect. Using the service after that date means you accept the new terms.",
        items: &[],
    },
    TermsSection {
        title: "Ending the agreement",
        text: "You can close your account at any time. We may suspend an account that breaks these terms, and we tell you why.",
        items: &[],
    },
    TermsSection {
        title: "Governing law",
        text: "These terms are governed by the laws of the country where the company is registered, without regard to conflict of law rules.",
        items: &[],
    },
];

const END_TOLERANCE_PX: f64 = 4.0;

const HINT_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

fn bulleted_look() -> Look {
    Look::new().relative().before(|look| {
        look.absolute()
            .top(rems(0.45))
            .left(rems(-0.8))
            .size(px(5.0))
            .rounded_full()
            .bg(theme().muted_foreground)
    })
}

fn scroll_body_look() -> Look {
    Look::new()
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .px_6()
        .pt_5()
        .pb_5()
        .mask_fade(Edge::Top, px(0.0), rems(1.25))
        .mask_fade(Edge::Bottom, px(0.0), rems(1.25))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex_grow_1()
        .text_xs()
        .line_height(rems(1.0))
        .max_sm(|look| look.text_center())
}

fn is_scrolled_to_end(event: &ScrollEvent) -> bool {
    let scroll_top = event.scroll_top();
    let client_height = f64::from(event.client_height());
    let scroll_height = f64::from(event.scroll_height());
    let visible_bottom = scroll_top + client_height;
    let content_end = scroll_height - END_TOLERANCE_PX;
    visible_bottom >= content_end
}

fn hint_exit_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return Target {
            opacity: Some(0.0),
            ..Target::NONE
        };
    }
    Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    }
}

fn hint_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let exit = hint_exit_of(should_reduce_motion);
    PresenceMotion {
        initial: Target::NONE,
        animate: Target::NONE,
        exit,
        transition: HINT_TRANSITION,
        delay: 0.0,
        exit_transition: HINT_TRANSITION,
        exit_delay: 0.0,
    }
}

pub struct Dialog07 {
    key: Key,
}

component!(Dialog07);
ndekoui_gpui::default_new!(Dialog07);

#[allow(dead_code)]
impl Dialog07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_read_to_end = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let hint_motion = hint_motion_of(should_reduce_motion());
        let hint = use_presence(window, cx, !has_read_to_end(), hint_motion);
        let mark_read_at_end = {
            let has_read_to_end = has_read_to_end.clone();
            move |event: ScrollEvent| {
                if is_scrolled_to_end(&event) {
                    has_read_to_end.set(true);
                }
            }
        };
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let cancel_look = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
        let accept_look = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        Dialog::new()
            .child(
                DialogTrigger::new()
                    .look(trigger_look)
                    .child("Review terms"),
            )
            .child(
                DialogContent::new()
                    .look(
                        Look::new()
                            .h(px(640.0).min(vh(80.0)))
                            .overflow_hidden()
                            .p_0(),
                    )
                    .animate_size(false)
                    .content_look(Look::new().h_full().gap_0())
                    .child(
                        DialogHeader::new()
                            .look(Look::new().px_6().pt_6().pr_12())
                            .child(DialogTitle::new().child("Terms of service")),
                    )
                    .child(
                        html::tag()
                            .look(scroll_body_look())
                            .tabindex(0)
                            .on_scroll(mark_read_at_end)
                            .child(
                                DialogDescription::new()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .line_height(relative(1.625)),
                                    )
                                    .element(DescriptionElement::Div)
                                    .children(TERMS_SECTIONS.iter().map(|terms| {
                                        div()
                                            .id(terms.title)
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(terms.title),
                                            )
                                            .child(div().child(terms.text))
                                            .when(!terms.items.is_empty(), |parent| {
                                                parent.child(
                                                    div()
                                                        .look(Look::new().pl_5())
                                                        .role(Role::List)
                                                        .children(terms.items.iter().map(|item| {
                                                            div()
                                                                .id(*item)
                                                                .look(bulleted_look())
                                                                .child(*item)
                                                        })),
                                                )
                                            })
                                    })),
                            ),
                    )
                    .child(
                        DialogFooter::new()
                            .look(
                                Look::new()
                                    .px_6()
                                    .pt_4()
                                    .pb_6()
                                    .sm(|look| look.items_center()),
                            )
                            .when(hint.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([hint_look(), hint.look()]))
                                        .child("Scroll to the end to accept.")
                                        .carried(hint),
                                )
                            })
                            .child(DialogClose::new().look(cancel_look).child("Cancel"))
                            .child(
                                DialogClose::new()
                                    .look(accept_look)
                                    .disabled(!has_read_to_end())
                                    .child("Accept terms"),
                            ),
                    ),
            )
    }
}
