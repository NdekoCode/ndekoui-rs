pub mod command_row;
pub mod data;

use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, CodeIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::command_row::CommandRow;
use self::data::{
    CARD, CardLink, DEFAULT_MANAGER, INSTALL_COMMANDS, InstallCommand, PackageManagerId,
};

fn is_package_manager_id(value: PackageManagerId) -> bool {
    INSTALL_COMMANDS.iter().any(|entry| entry.id == value)
}

fn command_of(id: PackageManagerId) -> &'static str {
    let found = INSTALL_COMMANDS.iter().find(|entry| entry.id == id);
    let fallback = &INSTALL_COMMANDS[0];
    let entry = found.unwrap_or(fallback);
    entry.command
}

fn package_manager_id_from_text(text: &str) -> Option<PackageManagerId> {
    match text {
        "npm" => Some(PackageManagerId::Npm),
        "pnpm" => Some(PackageManagerId::Pnpm),
        "yarn" => Some(PackageManagerId::Yarn),
        "bun" => Some(PackageManagerId::Bun),
        _ => None,
    }
}

fn package_manager_id_text(package_manager_id: PackageManagerId) -> &'static str {
    match package_manager_id {
        PackageManagerId::Npm => "npm",
        PackageManagerId::Pnpm => "pnpm",
        PackageManagerId::Yarn => "yarn",
        PackageManagerId::Bun => "bun",
    }
}

fn entry_of(entry: &'static InstallCommand) -> impl IntoView + use<> {
    let value = package_manager_id_text(entry.id);
    let text = entry.label;
    view! { <TabsTab value=value>{text}</TabsTab> }
}

fn link_of(link: &'static CardLink) -> impl IntoView + use<> {
    let href = link.href;
    let text = link.label;
    view! {
        <Button variant=ButtonVariant::Link class="h-auto px-0" href=href>
            {text}
            <ArrowRightIcon class="size-3.5" />
        </Button>
    }
}

/// A card with a package manager switch, the matching install command and a
/// copy button whose icon swaps to a check.
#[component]
pub fn Ctas02() -> impl IntoView {
    let manager: RwSignal<PackageManagerId> = RwSignal::new(DEFAULT_MANAGER);
    let command = move || command_of(manager.get());
    let install_commands = move || {
        let install_commands = INSTALL_COMMANDS.iter().map(entry_of);
        install_commands.collect_view()
    };
    let links = CARD.links.iter().map(link_of);
    let links = links.collect_view();
    let value = Signal::derive(move || package_manager_id_text(manager.get()).to_string());
    let command_2 = Signal::derive(command);
    let change_manager = move |value: String| {
        if let Some(value) = package_manager_id_from_text(&value)
            && is_package_manager_id(value)
        {
            manager.set(value);
        }
    };
    view! {
        <section class="px-4 py-12 sm:px-6 sm:py-16 lg:px-8">
            <div
                class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] mx-auto grid max-w-4xl gap-8 rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-8 md:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] md:items-center md:gap-10"
            >
                <div class="flex flex-col items-start gap-4">
                    <span
                        class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg"
                    >
                        <CodeIcon />
                    </span>
                    <div class="flex flex-col gap-2">
                        <p class="text-primary-ink text-xs font-medium">{CARD.eyebrow}</p>
                        <h2 class="text-xl font-semibold text-balance">{CARD.title}</h2>
                        <p class="text-muted-foreground text-sm text-pretty">{CARD.description}</p>
                    </div>
                </div>
                <div class="flex min-w-0 flex-col gap-3">
                    <Tabs value=value on_value_change=change_manager>
                        <TabsList
                            variant=TabsListVariant::Segmented
                            attr:aria-label="Package manager"
                        >
                            {install_commands}
                        </TabsList>
                    </Tabs>
                    <CommandRow command=command_2 />
                    <div class="flex flex-wrap gap-x-5 gap-y-1">{links}</div>
                </div>
            </div>
        </section>
    }
}
