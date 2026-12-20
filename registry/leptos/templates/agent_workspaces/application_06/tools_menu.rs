use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PlugIcon, WandIcon};
use ndekoui_leptos::position::Side;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuGroupLabel, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{SKILLS, SkillId, SkillOption, TOOLS, ToolId, ToolOption};

const COUNT: &str = "bg-primary/10 text-primary-ink inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] leading-none font-medium";

fn tool_item_of(
    tool: &'static ToolOption,
    tool_ids: Signal<Vec<ToolId>>,
    on_toggle_tool: Callback<ToolId>,
) -> impl IntoView + use<> {
    let id = tool.id;
    let is_checked = Signal::derive(move || tool_ids.with(|ids| ids.contains(&id)));
    let toggle = move |_: bool| on_toggle_tool.run(id);
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            <BrandTile brand=tool.brand size=BrandTileSize::Sm />
            {tool.name}
        </DropdownMenuCheckboxItem>
    }
}

fn skill_item_of(
    skill: &'static SkillOption,
    skill_ids: Signal<Vec<SkillId>>,
    on_toggle_skill: Callback<SkillId>,
) -> impl IntoView + use<> {
    let id = skill.id;
    let is_checked = Signal::derive(move || skill_ids.with(|ids| ids.contains(&id)));
    let toggle = move |_: bool| on_toggle_skill.run(id);
    view! {
        <DropdownMenuCheckboxItem
            checked=is_checked
            on_checked_change=toggle
            class="h-auto items-start py-1.5"
        >
            <WandIcon class="mt-0.5" />
            <span class="flex min-w-0 flex-col">
                <span>{skill.name}</span>
                <span class="text-muted-foreground text-xs">{skill.hint}</span>
            </span>
        </DropdownMenuCheckboxItem>
    }
}

fn tool_items(tool_ids: Signal<Vec<ToolId>>, on_toggle_tool: Callback<ToolId>) -> impl IntoView {
    let items = TOOLS
        .iter()
        .map(move |tool| tool_item_of(tool, tool_ids, on_toggle_tool));
    items.collect_view()
}

fn skill_items(
    skill_ids: Signal<Vec<SkillId>>,
    on_toggle_skill: Callback<SkillId>,
) -> impl IntoView {
    let items = SKILLS
        .iter()
        .map(move |skill| skill_item_of(skill, skill_ids, on_toggle_skill));
    items.collect_view()
}

/// The tools and skills a message may use. The menu belongs to a person:
/// the demonstration switches the tools on, and their chips arrive in the
/// composer.
#[component]
pub fn ToolsMenu(
    #[prop(into)] tool_ids: Signal<Vec<ToolId>>,
    #[prop(into)] skill_ids: Signal<Vec<SkillId>>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_toggle_tool: Callback<ToolId>,
    on_toggle_skill: Callback<SkillId>,
) -> impl IntoView {
    let count = Memo::new(move |_| {
        let tools = tool_ids.with(Vec::len);
        let skills = skill_ids.with(Vec::len);
        tools + skills
    });
    let has_count = move || count.get() > 0;
    let shown_count = Signal::derive(move || count.get() as f64);
    let label = move || format!("Tools and skills, {} on", count.get());
    let trigger_class = Signal::derive(move || {
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        let press = pressed_quiet_of(is_pressed.get());
        cn(&[&look, "text-muted-foreground gap-1.5 px-2", press])
    });

    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=label>
                <PlugIcon />
                <span class="sr-only @md:not-sr-only">"Tools"</span>
                <Show when=has_count>
                    <span class=COUNT>
                        <MotionNumber value=shown_count />
                    </span>
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-64">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Tools"</DropdownMenuGroupLabel>
                    {tool_items(tool_ids, on_toggle_tool)}
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Skills"</DropdownMenuGroupLabel>
                    {skill_items(skill_ids, on_toggle_skill)}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
