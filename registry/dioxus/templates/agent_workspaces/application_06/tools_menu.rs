use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PlugIcon, WandIcon};
use ndekoui_dioxus::position::Side;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuGroupLabel, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{SKILLS, SkillId, TOOLS, ToolId};

const COUNT: &str = "bg-primary/10 text-primary-ink inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] leading-none font-medium";

/// The tools and skills a message may use. The menu belongs to a person:
/// the demonstration switches the tools on, and their chips arrive in the
/// composer.
#[component]
pub fn ToolsMenu(
    tool_ids: Vec<ToolId>,
    skill_ids: Vec<SkillId>,
    is_pressed: bool,
    on_toggle_tool: EventHandler<ToolId>,
    on_toggle_skill: EventHandler<SkillId>,
) -> Element {
    let count = tool_ids.len() + skill_ids.len();
    let has_count = count > 0;
    let shown_count = count as f64;
    let label = format!("Tools and skills, {count} on");
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let press = pressed_quiet_of(is_pressed);
    let trigger_class = cn(&[&look, "text-muted-foreground gap-1.5 px-2", press]);

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: label,
                PlugIcon {}
                span { class: "sr-only @md:not-sr-only", "Tools" }
                if has_count {
                    span { class: COUNT,
                        MotionNumber { value: shown_count }
                    }
                }
            }
            DropdownMenuContent { side: Side::Top, class: "w-64",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Tools" }
                    for tool in TOOLS.iter() {
                        DropdownMenuCheckboxItem {
                            key: "{tool.name}",
                            checked: tool_ids.contains(&tool.id),
                            on_checked_change: move |_: bool| on_toggle_tool.call(tool.id),
                            BrandTile { brand: tool.brand, size: BrandTileSize::Sm }
                            "{tool.name}"
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Skills" }
                    for skill in SKILLS.iter() {
                        DropdownMenuCheckboxItem {
                            key: "{skill.name}",
                            checked: skill_ids.contains(&skill.id),
                            on_checked_change: move |_: bool| on_toggle_skill.call(skill.id),
                            class: "h-auto items-start py-1.5",
                            WandIcon { class: "mt-0.5" }
                            span { class: "flex min-w-0 flex-col",
                                span { "{skill.name}" }
                                span { class: "text-muted-foreground text-xs", "{skill.hint}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
