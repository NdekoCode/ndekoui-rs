use gpui::Role;
use ndekoui_gpui::icons::Icon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

pub fn row_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(3.5))
        .items_center()
        .gap_3()
        .px_4()
        .py_2p5()
        .sm(|look| look.px_5())
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

pub fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .svg_look(|look| look.size_4())
}

pub fn panel_foot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .text_color(theme().muted_foreground)
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_4()
        .gap_y_2()
        .px_4()
        .py_3()
        .text_xs()
        .line_height(rems(1.0))
        .sm(|look| look.px_5())
}

pub const NOTE: &str =
    "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs text-pretty";

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .text_size(px(13.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn role_trigger_look() -> Look {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrgRole {
    Owner,
    Admin,
    Member,
    Viewer,
}

pub const ASSIGNABLE_ROLES: [OrgRole; 3] = [OrgRole::Admin, OrgRole::Member, OrgRole::Viewer];

impl OrgRole {
    pub fn value(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Member => "member",
            Self::Viewer => "viewer",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Admin => "Admin",
            Self::Member => "Member",
            Self::Viewer => "Viewer",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            Self::Owner => "Everything, billing and deletion included",
            Self::Admin => "Manages people and settings",
            Self::Member => "Creates and edits projects",
            Self::Viewer => "Reads and comments",
        }
    }
}

fn role_items() -> Vec<ItemLabel> {
    ASSIGNABLE_ROLES
        .iter()
        .map(|role| ItemLabel::new(role.value(), role.label()))
        .collect()
}

fn role_from(value: Option<String>) -> Option<OrgRole> {
    let picked = value?;
    let mut roles = ASSIGNABLE_ROLES.iter();
    let found = roles.find(|role| role.value() == picked);
    found.copied()
}

pub fn is_email(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_local = !local.is_empty();
    let has_one_at = !domain.contains('@');
    let has_dot = domain.contains('.');
    let has_clean_edges = !domain.starts_with('.') && !domain.ends_with('.');
    let is_domain = has_one_at && has_dot && has_clean_edges;
    has_local && is_domain
}

pub fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter an email".to_string());
    }
    if !is_email(trimmed) {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

pub fn slug_of(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    let words = lower.split(|character: char| !character.is_ascii_alphanumeric());
    let filled: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    filled.join("-")
}

pub fn glyph(icon: Icon, look: Look) -> AnyElement {
    icon.draw().look(look).into_any_element()
}

pub struct AccountPanel {
    key: Key,
    title: String,
    line: String,
    action: Option<AnyElement>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(AccountPanel);
ndekoui_gpui::default_new!(AccountPanel);

#[allow(dead_code)]
impl AccountPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            line: String::new(),
            action: None,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for AccountPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AccountPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            action,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([panel_look(), caller_looks]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(title.clone())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .justify_between()
                            .gap_x_4()
                            .gap_y_3()
                            .px_4()
                            .pt_4()
                            .pb_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(14.0))
                                    .flex_col()
                                    .gap_0p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(line),
                            ),
                    )
                    .children(action),
            )
            .children(children)
    }
}

pub struct RowText {
    key: Key,
    title: String,
    line: String,
}

component!(RowText);
ndekoui_gpui::default_new!(RowText);

#[allow(dead_code)]
impl RowText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            line: String::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }
}

impl RenderOnce for RowText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { title, line, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_size(px(13.0))
                            .line_height(relative(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(relative(1.375)),
                    )
                    .child(line),
            )
    }
}

pub struct RoleSelect {
    key: Key,
    value: OrgRole,
    on_value_change: EventHandler<OrgRole>,
    label: String,
    disabled: bool,
}

component!(RoleSelect);

#[allow(dead_code)]
impl RoleSelect {
    #[track_caller]
    pub fn new(value: OrgRole) -> Self {
        Self {
            key: Key::here(),
            value,
            on_value_change: Callback::new(|_| {}),
            label: String::new(),
            disabled: false,
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(OrgRole) + 'static) -> Self {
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
}

impl RenderOnce for RoleSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            label,
            disabled,
            ..
        } = self;

        let picked = Some(value.value().to_string());
        let change_value = move |next_value: Option<String>| {
            let role = role_from(next_value);
            if let Some(role) = role {
                on_value_change.call(role);
            }
        };
        Select::new()
            .items(role_items())
            .value(picked)
            .disabled(disabled)
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(role_trigger_look())
                    .size(ControlSize::Sm)
                    .aria_label(label)
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .align(Align::End)
                    .children(ASSIGNABLE_ROLES.into_iter().map(|role| {
                        SelectItem::new()
                            .key(role.value())
                            .look(Look::new().h_auto().py_1p5())
                            .value(role.value())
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
                                            .child(role.label()),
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
                                            .child(role.line()),
                                    ),
                            )
                    })),
            )
    }
}
