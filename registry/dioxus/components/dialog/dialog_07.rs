use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    DescriptionElement, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

/// A part of the terms, with an optional list under its text.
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

const SCROLL_BODY: &str = "min-h-0 flex-1 overflow-y-auto px-6 pt-5 pb-5 outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25 focus-visible:ring-inset [mask-image:linear-gradient(to_bottom,transparent,black_1.25rem,black_calc(100%_-_1.25rem),transparent)]";

const HINT: &str = "text-muted-foreground grow text-xs max-sm:text-center";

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

/// The hint has no look of its own: it only leaves, to `exit`.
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

/// Terms in a scrolling body: Accept stays off until the reader has
/// scrolled to the end.
#[component]
pub fn Dialog07() -> Element {
    let mut has_read_to_end = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let hint_motion = hint_motion_of(should_reduce_motion());
    let hint = use_presence(!has_read_to_end(), hint_motion);
    let mark_read_at_end = move |event: ScrollEvent| {
        if is_scrolled_to_end(&event) {
            has_read_to_end.set(true);
        }
    };
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let cancel_class = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
    let accept_class = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    rsx! {
        Dialog {
            DialogTrigger { class: trigger_class, "Review terms" }
            DialogContent {
                animate_size: false,
                class: "h-[min(640px,80dvh)] overflow-hidden p-0",
                content_class: "h-full gap-0",
                DialogHeader { class: "px-6 pt-6 pr-12",
                    DialogTitle { "Terms of service" }
                }
                div {
                    tabindex: "0",
                    onscroll: mark_read_at_end,
                    class: SCROLL_BODY,
                    DialogDescription {
                        element: DescriptionElement::Div,
                        class: "flex flex-col gap-4 leading-relaxed",
                        for terms in TERMS_SECTIONS.iter() {
                            section {
                                key: "{terms.title}",
                                class: "flex flex-col gap-1",
                                h3 { class: "text-foreground font-medium", "{terms.title}" }
                                p { "{terms.text}" }
                                if !terms.items.is_empty() {
                                    ul { class: "list-disc ps-5",
                                        for item in terms.items.iter() {
                                            li { key: "{item}", "{item}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                DialogFooter { class: "px-6 pt-4 pb-6 sm:items-center",
                    if hint.is_mounted() {
                        span {
                            class: HINT,
                            style: hint.style(),
                            "data-ndekoui-presence": hint.mark(),
                            onmounted: move |event| hint.on_mounted(event),
                            "Scroll to the end to accept."
                        }
                    }
                    DialogClose { class: cancel_class, "Cancel" }
                    DialogClose { class: accept_class, disabled: !has_read_to_end(), "Accept terms" }
                }
            }
        }
    }
}
