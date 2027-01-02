use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ChevronDownIcon, UserMinusIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::morph_label::MorphLabel;
use super::people::{ROLE_ORDER, RoleName, role_meta_of, role_of_value, role_value_of};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RoleTrigger {
    #[default]
    Chip,
    Text,
}

fn chip_trigger_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .h_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn text_trigger_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .whitespace_nowrap()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn trigger_look_of(trigger: RoleTrigger) -> Look {
    if trigger == RoleTrigger::Chip {
        return chip_trigger_look();
    }
    text_trigger_look()
}

fn trigger_style_of(trigger: RoleTrigger, role: RoleName) -> Option<Look> {
    if trigger != RoleTrigger::Chip {
        return None;
    }
    let color = role_meta_of(role).color;
    Some(Look::new().var("chip", css_color(color)))
}

fn is_locked_option(option: RoleName, is_last_manager: bool) -> bool {
    let leaves_manager_role = option != RoleName::Manager;
    is_last_manager && leaves_manager_role
}

pub struct RoleMenu {
    key: Key,
    role: RoleName,
    member_name: &'static str,
    on_change: EventHandler<RoleName>,
    is_last_manager: bool,
    on_remove: Option<EventHandler<()>>,
    trigger: RoleTrigger,
}

component!(RoleMenu);

#[allow(dead_code)]
impl RoleMenu {
    #[track_caller]
    pub fn new(role: RoleName) -> Self {
        Self {
            key: Key::here(),
            role,
            member_name: "",
            on_change: Callback::new(|_| {}),
            is_last_manager: false,
            on_remove: None,
            trigger: Default::default(),
        }
    }

    pub fn member_name(mut self, member_name: &'static str) -> Self {
        self.member_name = member_name;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(RoleName) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn is_last_manager(mut self, is_last_manager: bool) -> Self {
        self.is_last_manager = is_last_manager;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Some(Callback::new(on_remove));
        self
    }

    pub fn trigger(mut self, trigger: RoleTrigger) -> Self {
        self.trigger = trigger;
        self
    }
}

impl RenderOnce for RoleMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            role,
            member_name,
            on_change,
            is_last_manager,
            on_remove,
            trigger,
            ..
        } = self;

        let meta = role_meta_of(role);
        let trigger_label = format!("Role of {member_name}: {}. Change role", meta.label);
        let trigger_style = trigger_style_of(trigger, role);
        let role_value = role_value_of(role);
        let change_role = move |value: String| {
            let Some(picked) = role_of_value(&value) else {
                return;
            };
            on_change.call(picked);
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(
                        cn([trigger_style.unwrap_or_default(), trigger_look_of(trigger)]),
                    )
                    .aria_label(trigger_label)
                    .child(
                        MorphLabel::new().value(role_value).content(move || meta.label),
                    )
                    .child(
                        ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.7)),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_72())
                    .align(Align::End)
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuGroupLabel::new()
                                    .child(format!("Role of {member_name}")),
                            )
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(role_value)
                                    .on_value_change(change_role)
                                    .children(
                                        ROLE_ORDER
                                            .into_iter()
                                            .map(|option| {
                                                DropdownMenuRadioItem::new()
                                                    .key(role_value_of(option))
                                                    .look(Look::new().h_auto().items_start().py_2())
                                                    .value(role_value_of(option))
                                                    .disabled(is_locked_option(option, is_last_manager))
                                                    .close_on_click(true)
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_0p5())
                                                            .child(div().child(role_meta_of(option).label))
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0)),
                                                                    )
                                                                    .child(role_meta_of(option).description),
                                                            ),
                                                    )
                                            }),
                                    ),
                            ),
                    )
                    .when(
                        is_last_manager,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_2()
                                                .pt_1()
                                                .pb_1p5()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            "A team keeps at least one manager. Make someone else a manager first",
                                        ),
                                )
                        },
                    )
                    .when_some(
                        on_remove,
                        |parent, remove| {
                            parent
                                .child(DropdownMenuSeparator::new())
                                .child(
                                    DropdownMenuItem::new()
                                        .variant(DropdownMenuItemVariant::Destructive)
                                        .on_click(move |_| remove.call(()))
                                        .child(UserMinusIcon::new())
                                        .child("Remove from team"),
                                )
                        },
                    ),
            )
    }
}
