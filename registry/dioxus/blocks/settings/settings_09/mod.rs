pub mod danger;
pub mod domains;
pub mod identity;
pub mod model;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::TriangleAlertIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::danger::DangerZone;
use self::domains::Domains;
use self::identity::IdentityForm;
use self::model::Organization;

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[component]
fn DeletionNotice(organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    rsx! {
        div { role: "status", class: "bg-destructive/10 text-destructive-ink flex flex-wrap items-center gap-3 rounded-xl px-4 py-3 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            TriangleAlertIcon { class: "size-4 shrink-0" }
            p { class: "min-w-0 flex-1 text-[13px] font-medium", "This organization is deleted in 14 days." }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                class: "text-foreground",
                onclick: move |_| organization.write().keep(),
                "Keep it"
            }
        }
    }
}

#[component]
pub fn Settings09() -> Element {
    let organization = use_signal(Organization::new);
    let is_deleting = organization.read().is_deleting;
    let message = organization.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full px-4 py-8",
            div { class: "mx-auto flex max-w-2xl flex-col gap-5",
                header {
                    h1 { class: "text-xl font-semibold", "Organization" }
                    p { class: "text-muted-foreground text-[13px]", "Its name, who walks in, and who holds the keys." }
                }
                if is_deleting {
                    DeletionNotice { organization }
                }
                IdentityForm { organization }
                Domains { organization }
                DangerZone { organization }
            }
            LiveRegion { message }
        }
    }
}
