use dioxus::prelude::*;
use ndekoui_dioxus::icons::{GithubIcon, LinkedinBrandIcon, MapPinIcon, TwitterXIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Member, SocialKind};
use super::member_bio::MemberBio;

fn social_icon_of(kind: SocialKind) -> Element {
    match kind {
        SocialKind::Linkedin => rsx! {
            LinkedinBrandIcon {}
        },
        SocialKind::X => rsx! {
            TwitterXIcon {}
        },
        SocialKind::Github => rsx! {
            GithubIcon {}
        },
    }
}

fn social_name_of(kind: SocialKind) -> &'static str {
    match kind {
        SocialKind::Linkedin => "LinkedIn",
        SocialKind::X => "X",
        SocialKind::Github => "GitHub",
    }
}

fn social_label_of(name: &str, kind: SocialKind) -> String {
    let site = social_name_of(kind);
    format!("{name} on {site}")
}

/// One teammate: who they are, where they work from, a bio that opens in
/// place and where to find them.
#[component]
pub fn MemberCard(
    member: &'static Member,
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let member_id = member.id;
    rsx! {
        article { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex h-full flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-start gap-3",
                Avatar { seed: member.name, class: "size-12" }
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h3 { class: "truncate text-sm font-medium", "{member.name}" }
                    p { class: "text-muted-foreground truncate text-[13px]", "{member.role}" }
                    p { class: "text-muted-foreground flex min-w-0 items-center gap-1 text-xs",
                        MapPinIcon { class: "size-3.5 shrink-0" }
                        span { class: "truncate", "{member.location}" }
                    }
                }
            }
            MemberBio {
                name: member.name,
                bio: member.bio,
                is_open,
                is_pressed,
                on_toggle: move |()| on_toggle.call(member_id),
            }
            ul { class: "-mx-1.5 mt-auto flex items-center gap-0.5",
                for social in member.socials.iter() {
                    li { key: "{social_name_of(social.kind)}",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: social_label_of(member.name, social.kind),
                            href: social.href,
                            class: "text-muted-foreground",
                            {social_icon_of(social.kind)}
                        }
                    }
                }
            }
        }
    }
}
