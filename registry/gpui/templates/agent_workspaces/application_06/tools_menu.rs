use ndekoui_gpui::icons::{PlugIcon, WandIcon};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuGroupLabel, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{SKILLS, SkillId, TOOLS, ToolId};

fn count_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
}

pub struct ToolsMenu {
    key: Key,
    tool_ids: Vec<ToolId>,
    skill_ids: Vec<SkillId>,
    is_pressed: bool,
    on_toggle_tool: EventHandler<ToolId>,
    on_toggle_skill: EventHandler<SkillId>,
}

component!(ToolsMenu);

#[allow(dead_code)]
impl ToolsMenu {
    #[track_caller]
    pub fn new(tool_ids: Vec<ToolId>, skill_ids: Vec<SkillId>) -> Self {
        Self {
            key: Key::here(),
            tool_ids,
            skill_ids,
            is_pressed: false,
            on_toggle_tool: Callback::new(|_| {}),
            on_toggle_skill: Callback::new(|_| {}),
        }
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle_tool(mut self, on_toggle_tool: impl Fn(ToolId) + 'static) -> Self {
        self.on_toggle_tool = Callback::new(on_toggle_tool);
        self
    }

    pub fn on_toggle_skill(mut self, on_toggle_skill: impl Fn(SkillId) + 'static) -> Self {
        self.on_toggle_skill = Callback::new(on_toggle_skill);
        self
    }
}

impl RenderOnce for ToolsMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool_ids,
            skill_ids,
            is_pressed,
            on_toggle_tool,
            on_toggle_skill,
            ..
        } = self;

        let count = tool_ids.len() + skill_ids.len();
        let has_count = count > 0;
        let shown_count = count as f64;
        let label = format!("Tools and skills, {count} on");
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        let press = pressed_quiet_of(is_pressed);
        let trigger_look = cn([
            look,
            Look::new()
                .text_color(theme().muted_foreground)
                .gap_1p5()
                .px_2(),
            press,
        ]);

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label(label)
                    .child(PlugIcon::new())
                    .child(
                        div()
                            .look(Look::new().sr_only().at_container(px(448.0), |look| {
                                look.relative()
                                    .w_auto()
                                    .h_auto()
                                    .overflow_visible()
                                    .visible()
                            }))
                            .child("Tools"),
                    )
                    .when(has_count, |parent| {
                        parent.child(
                            div()
                                .look(count_look())
                                .child(MotionNumber::new().value(shown_count)),
                        )
                    }),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_64())
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Tools"))
                            .children(TOOLS.iter().map(|tool| {
                                DropdownMenuCheckboxItem::new()
                                    .key(tool.name)
                                    .checked(tool_ids.contains(&tool.id))
                                    .on_checked_change({
                                        let on_toggle_tool = on_toggle_tool.clone();
                                        let tool = tool.clone();
                                        move |_: bool| on_toggle_tool.call(tool.id)
                                    })
                                    .child(
                                        BrandTile::new().brand(tool.brand).size(BrandTileSize::Sm),
                                    )
                                    .child(tool.name)
                            })),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Skills"))
                            .children(SKILLS.iter().map(|skill| {
                                DropdownMenuCheckboxItem::new()
                                    .key(skill.name)
                                    .look(Look::new().h_auto().items_start().py_1p5())
                                    .checked(skill_ids.contains(&skill.id))
                                    .on_checked_change({
                                        let on_toggle_skill = on_toggle_skill.clone();
                                        let skill = skill.clone();
                                        move |_: bool| on_toggle_skill.call(skill.id)
                                    })
                                    .child(WandIcon::new().look(Look::new().mt_0p5()))
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(div().child(skill.name))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(skill.hint),
                                            ),
                                    )
                            })),
                    ),
            )
    }
}
