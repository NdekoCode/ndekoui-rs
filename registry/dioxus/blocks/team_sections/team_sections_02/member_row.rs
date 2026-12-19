use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronDownIcon, GithubIcon, LinkedinBrandIcon, MapPinIcon, TwitterXIcon,
};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::data::{Member, SocialKind};

const ROW: &str = "hairline-ring rounded-xl transition-[background-color,box-shadow] duration-200 ease-(--ease-out-strong)";

const TRIGGER: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-xl px-3 py-2.5 text-start transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-[rotate] duration-200 ease-(--ease-out-strong)";

fn surface_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-card ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.04]";
    }
    "ring-transparent"
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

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

/// One teammate as a row that opens in place onto their bio, where they
/// work from and where to find them.
#[component]
pub fn MemberRow(
    member: &'static Member,
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let bio_id = use_id();
    let member_id = member.id;
    let row_class = cn(&[ROW, surface_of(is_open)]);
    let trigger_class = cn(&[TRIGGER, pressed_quiet_of(is_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    rsx! {
        li { class: row_class,
            button {
                r#type: "button",
                aria_expanded: "{is_open}",
                aria_controls: "{bio_id}",
                onclick: move |_| on_toggle.call(member_id),
                class: trigger_class,
                Avatar { seed: member.name, class: "size-9" }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-sm font-medium", "{member.name}" }
                    span { class: "text-muted-foreground truncate text-[13px]", "{member.role}" }
                }
                span { class: "text-muted-foreground hidden shrink-0 items-center gap-1 text-xs @xl:flex",
                    MapPinIcon { class: "size-3.5" }
                    "{member.location}"
                }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: "{bio_id}",
                div { class: "flex flex-col items-start gap-3 ps-[3.75rem] pe-4 pt-0.5 pb-4",
                    p { class: "text-muted-foreground text-[13px] leading-5 text-pretty",
                        "{member.bio}"
                    }
                    p { class: "text-muted-foreground flex items-center gap-1 text-xs @xl:hidden",
                        MapPinIcon { class: "size-3.5" }
                        "{member.location}"
                    }
                    ul { class: "-mx-1.5 flex items-center gap-0.5",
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
    }
}
