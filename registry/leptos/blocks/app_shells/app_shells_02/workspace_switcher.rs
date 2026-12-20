use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon};

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::Workspace;

const TRIGGER: &str = "flex h-9 min-w-0 flex-1 items-center gap-2 rounded-md px-1 text-left outline-none transition-colors duration-150 hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn member_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

fn workspace_item_of(workspace: &'static Workspace) -> impl IntoView + use<> {
    let member_count_label = member_count_label_of(workspace.member_count);
    view! {
        <DropdownMenuRadioItem value=workspace.id close_on_click=true class="h-9">
            <CompanyMark seed=workspace.name />
            <span class="min-w-0 flex-1 truncate">{workspace.name}</span>
            <Kbd attr:aria-hidden="true">{workspace.member_count}</Kbd>
            <span class="sr-only">{member_count_label}</span>
        </DropdownMenuRadioItem>
    }
}

/// The workspace at the top of the sidebar, opening a menu to switch to another one. On the
/// rail only its mark shows.
#[component]
pub fn WorkspaceSwitcher(
    workspaces: &'static [Workspace],
    #[prop(into)] current: Signal<&'static Workspace>,
    #[prop(into)] is_collapsed: Signal<bool>,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let trigger_label = move || format!("Workspace: {}", current.get().name);
    let mark_seed = Signal::derive(move || current.get().name.to_string());
    let current_name = move || current.get().name;
    let is_expanded = move || !is_collapsed.get();
    let current_value = Signal::derive(move || current.get().id.to_string());
    let select_workspace = move |value: String| {
        let found = workspaces.iter().find(|workspace| workspace.id == value);
        if let Some(workspace) = found {
            on_select.run(workspace.id);
        }
    };
    // Built inside the radio group, so the items see its context.
    let items = move || {
        let items = workspaces.iter().map(workspace_item_of);
        items.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=TRIGGER attr:aria-label=trigger_label>
                <CompanyMark seed=mark_seed class="size-6 rounded-md" />
                <Show when=is_expanded>
                    <span class="min-w-0 flex-1 truncate text-[13px] font-semibold">
                        {current_name}
                    </span>
                    <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-64">
                <DropdownMenuLabel>"Workspaces"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=current_value on_value_change=select_workspace>
                    {items}
                </DropdownMenuRadioGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem>
                    <SettingsIcon />
                    "Workspace settings"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <PlusIcon />
                    "Add workspace"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
