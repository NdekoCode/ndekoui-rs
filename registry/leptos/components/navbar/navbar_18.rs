use leptos::prelude::*;
use ndekoui_leptos::icons::{SparklesIcon, UploadIcon};

use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::app_toggle::AppToggle;
use super::parts::team_switcher::TeamSwitcher;

const TEAMS: [&str; 3] = ["Acme Inc.", "Lumen Labs", "Junon"];

/// A team switcher, a sitemap and wireframe toggle, export and upgrade.
#[component]
pub fn Navbar18() -> impl IntoView {
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <div class="flex flex-1 items-center gap-2">
                    <TeamSwitcher teams=&TEAMS default_team=TEAMS[0] />
                </div>
                <div class="max-sm:hidden">
                    <AppToggle />
                </div>
                <div class="flex flex-1 items-center justify-end gap-2">
                    <Button variant=ButtonVariant::Ghost class="max-sm:aspect-square max-sm:px-0">
                        <UploadIcon class="opacity-60" />
                        <span class="max-sm:sr-only">"Export"</span>
                    </Button>
                    <Button class="max-sm:aspect-square max-sm:px-0">
                        <SparklesIcon class="opacity-60" />
                        <span class="max-sm:sr-only">"Upgrade"</span>
                    </Button>
                </div>
            </div>
        </header>
    }
}
