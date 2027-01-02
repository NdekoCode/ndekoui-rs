use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{GlobeIcon, LayersIcon, LinkIcon, LockIcon, UsersIcon};
use ndekoui_gpui::motion::{TravelGroup, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::parts::copy_button::CopyButton;
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, TravelMark, morph_of};
use super::parts::people::{PEOPLE, Person, WORKSPACE_NAME};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::role_select::{ACCESS_LEVELS, RoleOption, RoleSelect};
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum GeneralAccess {
    Invited,
    Workspace,
    Link,
}

impl GeneralAccess {
    fn value(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Workspace => "workspace",
            Self::Link => "link",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccessGlyph {
    Lock,
    Users,
    Globe,
}

#[derive(Clone, Debug, PartialEq)]
struct AccessOption {
    value: GeneralAccess,
    label: String,
    line: String,
    glyph: AccessGlyph,
}

const PROJECT_NAME: &str = "Atlas redesign";

const PROJECT_LINK: &str = "lattice.example/p/atlas-redesign";

const WORKSPACE_SIZE: usize = 42;

const INVITED_COUNT: usize = 6;

const SHOWN_AVATARS: usize = 4;

fn glyph_look() -> Look {
    Look::new().size_4()
}

fn invited_people() -> &'static [Person] {
    &PEOPLE[..INVITED_COUNT]
}

fn access_options() -> Vec<AccessOption> {
    let invited_count = invited_people().len();
    vec![
        AccessOption {
            value: GeneralAccess::Invited,
            label: "Only people invited".to_string(),
            line: format!("{invited_count} people can open it"),
            glyph: AccessGlyph::Lock,
        },
        AccessOption {
            value: GeneralAccess::Workspace,
            label: format!("Everyone in {WORKSPACE_NAME}"),
            line: format!("{WORKSPACE_SIZE} people in the workspace can open it"),
            glyph: AccessGlyph::Users,
        },
        AccessOption {
            value: GeneralAccess::Link,
            label: "Anyone with the link".to_string(),
            line: "Opens without signing in, so share it with care".to_string(),
            glyph: AccessGlyph::Globe,
        },
    ]
}

fn general_access_of(value: &str) -> Option<GeneralAccess> {
    match value {
        "invited" => Some(GeneralAccess::Invited),
        "workspace" => Some(GeneralAccess::Workspace),
        "link" => Some(GeneralAccess::Link),
        _ => None,
    }
}

fn audience_of(access: GeneralAccess) -> String {
    match access {
        GeneralAccess::Workspace => format!("Everyone in {WORKSPACE_NAME}"),
        GeneralAccess::Link => "Anyone with the link".to_string(),
        GeneralAccess::Invited => "Only people invited".to_string(),
    }
}

fn link_levels() -> Vec<RoleOption> {
    let levels = ACCESS_LEVELS.iter().filter(|level| level.value != "manage");
    levels.copied().collect()
}

fn invited_summary() -> String {
    let invited = invited_people();
    let first = invited[0];
    let second = invited[1];
    let others_count = invited.len() - 2;
    format!(
        "{}, {} and {others_count} others were invited",
        first.name, second.name
    )
}

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
}

fn tint_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.07))
        .absolute()
        .inset_0()
        .rounded(theme().radius_lg)
}

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn avatar_ring_look() -> Look {
    Look::new().ring(px(2.0), theme().popover).rounded_full()
}

fn overflow_chip_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .ring(px(2.0), theme().popover)
        .relative()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn access_group_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .gap_0()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn glyph_of(glyph: AccessGlyph) -> AnyElement {
    match glyph {
        AccessGlyph::Lock => LockIcon::new().look(glyph_look()).into_any_element(),
        AccessGlyph::Users => UsersIcon::new().look(glyph_look()).into_any_element(),
        AccessGlyph::Globe => GlobeIcon::new().look(glyph_look()).into_any_element(),
    }
}

struct AccessRow {
    key: Key,
    option: AccessOption,
    is_picked: bool,
    travel: TravelGroup,
}

component!(AccessRow);

impl AccessRow {
    #[track_caller]
    pub fn new(option: AccessOption, travel: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            option,
            is_picked: false,
            travel,
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }
}

impl RenderOnce for AccessRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            option,
            is_picked,
            travel,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = morph_of(should_reduce_motion());
        html::label()
            .look(row_look())
            .when(is_picked, |parent| {
                parent.child(TravelMark::new(travel, transition).look(tint_look()))
            })
            .child(div().look(keycap_look()).child(glyph_of(option.glyph)))
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(option.label.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(option.line.clone()),
                    ),
            )
            .child(
                RadioGroupItem::new()
                    .look(Look::new().relative())
                    .value(option.value.value()),
            )
    }
}

struct PeopleWithAccess {
    key: Key,
}

component!(PeopleWithAccess);

impl PeopleWithAccess {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PeopleWithAccess {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let invited = invited_people();
        let shown = &invited[..SHOWN_AVATARS];
        let hidden_count = invited.len() - SHOWN_AVATARS;
        let has_hidden = hidden_count > 0;
        let summary = invited_summary();
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .children_look(|look| look.not_first(|look| look.ml_neg_2())),
                    )
                    .children(shown.iter().map(|person| {
                        PersonAvatar::new(*person)
                            .key(person.id)
                            .look(avatar_ring_look())
                            .size(AvatarSize::Sm)
                    }))
                    .when(has_hidden, |parent| {
                        parent.child(
                            div()
                                .look(overflow_chip_look())
                                .child(format!("+{hidden_count}")),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(summary),
            )
    }
}

struct ShareProject {
    key: Key,
}

roots!(ShareProject);

impl ShareProject {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for ShareProject {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let access = use_signal(window, cx, || GeneralAccess::Invited);
        let link_level = use_signal(window, cx, || "view");
        let travel = use_travel_group(window, cx);
        let current_access = access();
        let is_open_beyond_invites = current_access != GeneralAccess::Invited;
        let audience = audience_of(current_access);
        let audience_line = format!("{audience} can");
        let change_access = move |value: String| {
            let next = general_access_of(&value);
            if let Some(next) = next {
                access.set(next);
            }
        };
        let change_link_level = {
            let link_level = link_level.clone();
            move |level: &'static str| link_level.set(level)
        };
        let title = format!("Share {PROJECT_NAME}");
        let link_text = format!("https://{PROJECT_LINK}");
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .gem_plate(theme().info)
                                    .flex()
                                    .size_10()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_xl),
                            )
                            .child(
                                LayersIcon::new()
                                    .look(Look::new().size_5())
                                    .stroke_width(2.25),
                            ),
                    )
                    .child(
                        ModalHeader::new()
                            .child(ModalTitle::new().child(title))
                            .child(
                                ModalDescription::new().child(
                                    "Pick who can open the project, then send them the link",
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Who can open it"),
                    )
                    .child(
                        RadioGroup::new()
                            .look(access_group_look())
                            .value(current_access.value())
                            .on_value_change(change_access)
                            .children(access_options().into_iter().map(|option| {
                                AccessRow::new(option.clone(), travel)
                                    .key(option.value.value())
                                    .is_picked(option.value == current_access)
                            })),
                    )
                    .child(AnimatedSize::new().when(is_open_beyond_invites, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .pt_1()
                                        .pl_3(),
                                )
                                .child(
                                    Swap::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .min_w_0()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .swap_key(audience)
                                        .kind(SwapKind::Label)
                                        .content(move || audience_line.clone()),
                                )
                                .child(
                                    RoleSelect::new(link_levels())
                                        .label("What people who open the link can do")
                                        .value(link_level())
                                        .on_value_change(change_link_level),
                                ),
                        )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .p_2()
                            .pl_3(),
                    )
                    .child(
                        LinkIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(PROJECT_LINK),
                    )
                    .child(
                        CopyButton::new()
                            .text(link_text)
                            .label("Copy link")
                            .announcement("Project link copied"),
                    ),
            )
            .child(PeopleWithAccess::new())
            .child(ModalFooter::new().child(ModalCloseButton::new().child("Done")))
    }
}

fn share_project(_: ()) -> AnyElement {
    ShareProject::new().into_any_element()
}

pub struct Modal05 {
    key: Key,
}

component!(Modal05);
ndekoui_gpui::default_new!(Modal05);

#[allow(dead_code)]
impl Modal05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(share_project)
            .trigger_label("Open the share dialog")
            .size(ModalSize::Md)
    }
}
