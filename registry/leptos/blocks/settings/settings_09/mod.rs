pub mod danger;
pub mod domains;
pub mod identity;
pub mod model;

use leptos::prelude::*;
use ndekoui_leptos::icons::TriangleAlertIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::danger::DangerZone;
use self::domains::Domains;
use self::identity::IdentityForm;
use self::model::Organization;

pub const CARD: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[component]
fn DeletionNotice(organization: RwSignal<Organization>) -> impl IntoView {
    view! {
        <div
            role="status"
            class="bg-destructive/10 text-destructive-ink flex flex-wrap items-center gap-3 rounded-xl px-4 py-3 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none"
        >
            <TriangleAlertIcon class="size-4 shrink-0" />
            <p class="min-w-0 flex-1 text-[13px] font-medium">
                "This organization is deleted in 14 days."
            </p>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="text-foreground"
                on_click=move |_| organization.update(Organization::keep)
            >
                "Keep it"
            </Button>
        </div>
    }
}

#[component]
pub fn Settings09() -> impl IntoView {
    let organization = RwSignal::new(Organization::new());
    let is_deleting = Memo::new(move |_| organization.with(|it| it.is_deleting));
    let message = Signal::derive(move || organization.with(|it| it.spoken.clone()));
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full px-4 py-8">
            <div class="mx-auto flex max-w-2xl flex-col gap-5">
                <header>
                    <h1 class="text-xl font-semibold">"Organization"</h1>
                    <p class="text-muted-foreground text-[13px]">
                        "Its name, who walks in, and who holds the keys."
                    </p>
                </header>
                <Show when=move || is_deleting.get()>
                    <DeletionNotice organization=organization />
                </Show>
                <IdentityForm organization=organization />
                <Domains organization=organization />
                <DangerZone organization=organization />
            </div>
            <LiveRegion message=message />
        </div>
    }
}
