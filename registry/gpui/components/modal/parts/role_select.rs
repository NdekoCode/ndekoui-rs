use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{EyeIcon, PencilIcon, ShieldCheckIcon, UserIcon, UserPenIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleGlyph {
    User,
    UserPen,
    ShieldCheck,
    Eye,
    Pencil,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleOption {
    pub value: &'static str,
    pub label: &'static str,
    pub line: &'static str,
    pub color: &'static str,
    pub glyph: RoleGlyph,
}

pub const TEAM_ROLES: [RoleOption; 3] = [
    RoleOption {
        value: "member",
        label: "Member",
        line: "Tracks time and works on tasks",
        color: "var(--info)",
        glyph: RoleGlyph::User,
    },
    RoleOption {
        value: "manager",
        label: "Manager",
        line: "Manages the team, its members and its tasks",
        color: "var(--success)",
        glyph: RoleGlyph::UserPen,
    },
    RoleOption {
        value: "admin",
        label: "Admin",
        line: "Manages the workspace and its settings",
        color: "var(--warning)",
        glyph: RoleGlyph::ShieldCheck,
    },
];

pub const ACCESS_LEVELS: [RoleOption; 3] = [
    RoleOption {
        value: "view",
        label: "Can view",
        line: "Reads tasks, files and comments",
        color: "var(--muted-foreground)",
        glyph: RoleGlyph::Eye,
    },
    RoleOption {
        value: "edit",
        label: "Can edit",
        line: "Also creates and changes tasks",
        color: "var(--info)",
        glyph: RoleGlyph::Pencil,
    },
    RoleOption {
        value: "manage",
        label: "Can manage",
        line: "Also shares the project and changes its settings",
        color: "var(--primary)",
        glyph: RoleGlyph::ShieldCheck,
    },
];

fn trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .w_auto()
        .min_w_0()
        .flex_shrink_0()
        .gap_1()
        .border_color(transparent_black())
        .bg(transparent_black())
        .px_2()
        .shadow_none()
        .ring_width(px(0.0))
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
        .dark(|look| look.bg(transparent_black()))
}

fn glyph_look() -> Look {
    Look::new().size_3p5()
}

fn item_label_of(option: &RoleOption) -> ItemLabel {
    ItemLabel::new(option.value, option.label)
}

fn item_labels_of(options: &[RoleOption]) -> Vec<ItemLabel> {
    let labels = options.iter().map(item_label_of);
    labels.collect()
}

fn option_of(options: &[RoleOption], next_value: Option<String>) -> Option<RoleOption> {
    let picked = next_value?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == picked);
    found.copied()
}

fn glyph_of(glyph: RoleGlyph) -> AnyElement {
    match glyph {
        RoleGlyph::User => UserIcon::new().look(glyph_look()).into_any_element(),
        RoleGlyph::UserPen => UserPenIcon::new().look(glyph_look()).into_any_element(),
        RoleGlyph::ShieldCheck => ShieldCheckIcon::new().look(glyph_look()).into_any_element(),
        RoleGlyph::Eye => EyeIcon::new().look(glyph_look()).into_any_element(),
        RoleGlyph::Pencil => PencilIcon::new().look(glyph_look()).into_any_element(),
    }
}

pub struct RoleSelect {
    key: Key,
    value: &'static str,
    options: Vec<RoleOption>,
    on_value_change: EventHandler<&'static str>,
    label: String,
    disabled: bool,
    look: Option<Look>,
}

component!(RoleSelect);

#[allow(dead_code)]
impl RoleSelect {
    #[track_caller]
    pub fn new(options: impl Into<Vec<RoleOption>>) -> Self {
        Self {
            key: Key::here(),
            value: "",
            options: options.into(),
            on_value_change: Callback::new(|_| {}),
            label: String::new(),
            disabled: false,
            look: None,
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for RoleSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            options,
            on_value_change,
            label,
            disabled,
            look,
            ..
        } = self;

        let items = item_labels_of(&options);
        let picked = Some(value.to_string());
        let choices = options.clone();
        let change_value = move |next_value: Option<String>| {
            let option = option_of(&choices, next_value);
            if let Some(option) = option {
                on_value_change.call(option.value);
            }
        };
        let caller_looks = look.unwrap_or_default();
        let own_trigger_look = cn([trigger_look(), caller_looks]);
        Select::new()
            .items(items)
            .value(picked)
            .disabled(disabled)
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(own_trigger_look)
                    .size(ControlSize::Sm)
                    .aria_label(label)
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .look(Look::new().w_72())
                    .align(Align::End)
                    .children(options.into_iter().map(|option| {
                        SelectItem::new()
                            .key(option.value)
                            .look(Look::new().h_auto().py_1p5())
                            .value(option.value)
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().var("chip", css_color(option.color)),
                                        Look::new()
                                            .using(|look, vars| {
                                                look.chip_3d(vars.color_or("chip", vars.current()))
                                            })
                                            .flex()
                                            .size_7()
                                            .flex_shrink_0()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_md),
                                    ]))
                                    .child(glyph_of(option.glyph)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(option.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(relative(1.375)),
                                            )
                                            .child(option.line),
                                    ),
                            )
                    })),
            )
    }
}
