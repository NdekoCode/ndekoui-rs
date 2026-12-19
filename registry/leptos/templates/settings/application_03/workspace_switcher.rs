use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon};

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Workspace;

const TRIGGER: &str = "flex h-9 min-w-0 flex-1 items-center gap-2 rounded-md px-1.5 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn member_count_label_of(count: u32) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

/// The workspace at the top of the sidebar, opening its menu. The settings know one workspace,
/// so the list holds it alone and picking it keeps it.
#[component]
pub fn WorkspaceSwitcher(
    #[prop(into)] current: Signal<Workspace>,
    on_open_settings: Callback<()>,
) -> impl IntoView {
    // Only the name changes: the id and the member count stay as the workspace was made.
    let id = current.with_untracked(|workspace| workspace.id);
    let member_count = current.with_untracked(|workspace| workspace.member_count);
    let member_count_label = move || member_count_label_of(member_count);
    let trigger_label = move || current.with(|workspace| format!("Workspace: {}", workspace.name));
    let current_name = move || current.with(|workspace| workspace.name.clone());
    let open_settings = move |_: MouseEvent| on_open_settings.run(());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=TRIGGER attr:aria-label=trigger_label>
                <CompanyMark seed=id class="size-6 rounded-md" />
                <span class="min-w-0 flex-1 truncate text-[13px] font-semibold">{current_name}</span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-64">
                <DropdownMenuLabel>"Workspaces"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=id>
                    <DropdownMenuRadioItem value=id close_on_click=true class="h-9">
                        <CompanyMark seed=id />
                        <span class="min-w-0 flex-1 truncate">{current_name}</span>
                        <Kbd attr:aria-hidden="true">{member_count}</Kbd>
                        <span class="sr-only">{member_count_label}</span>
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem on_click=open_settings>
                    <SettingsIcon />
                    "Settings"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <PlusIcon />
                    "Add workspace"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
