pub mod choice_menu;
pub mod invite;
pub mod member_list;
pub mod model;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::live_region::LiveRegion;

use self::invite::{InvitationRow, InviteForm};
use self::member_list::{MemberList, RemoveDialog};
use self::model::Team;

const CARD: &str = "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[component]
pub fn Settings10() -> Element {
    let team = use_signal(Team::new);
    let invitations = team.read().invitations.clone();
    let has_invitations = !invitations.is_empty();
    let seats = team.read().seats_text();
    let message = team.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full px-4 py-8",
            div { class: "mx-auto flex max-w-3xl flex-col gap-5",
                header { class: "flex flex-wrap items-end justify-between gap-2",
                    div {
                        h1 { class: "text-xl font-semibold", "Members" }
                        p { class: "text-muted-foreground text-[13px]", "Who works here and what each person can change." }
                    }
                    p { class: "text-muted-foreground text-xs tabular-nums", "{seats}" }
                }
                section { "aria-label": "Invitations", class: CARD,
                    InviteForm { team }
                    if has_invitations {
                        div {
                            h2 { class: "text-sm font-medium", "Waiting for an answer" }
                            ul { class: "flex flex-col",
                                for invitation in invitations {
                                    InvitationRow { key: "{invitation.email}", invitation, team }
                                }
                            }
                        }
                    }
                }
                section { "aria-label": "Members", class: cn(&[CARD, "min-w-0"]),
                    MemberList { team }
                }
            }
            RemoveDialog { team }
            LiveRegion { message }
        }
    }
}
