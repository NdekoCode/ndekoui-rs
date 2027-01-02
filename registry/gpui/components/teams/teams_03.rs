use gpui::Role;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CheckIcon, CircleAlertIcon, CopyIcon, EllipsisIcon, RotateCcwIcon, UserMinusIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::parts::people::{Member, RoleName, member_by_id};
use super::parts::presence_avatar::PresenceAvatar;
use super::parts::role_menu::RoleMenu;
use super::parts::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

const ARRIVE: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Email copied";
    }
    "Copy email"
}

fn copy_glyph_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground))
            .into_any_element();
    }
    CopyIcon::new().into_any_element()
}

fn member() -> Member {
    member_by_id("sana")
}

struct CurrentTask {
    key: Key,
}

component!(CurrentTask);

impl CurrentTask {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CurrentTask {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hidden()
                    .min_w_0()
                    .flex_col()
                    .items_end()
                    .gap_0p5()
                    .md(|look| look.flex()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .gem_plate(theme().destructive)
                                    .flex()
                                    .size_4()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(5.0)),
                            )
                            .role(Role::Image)
                            .aria_label("Bug")
                            .child(
                                CircleAlertIcon::new()
                                    .look(Look::new().size_2p5())
                                    .stroke_width(2.5),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child("FRN-152"),
                    )
                    .child(
                        div()
                            .look(Look::new().max_w_40().truncate().text_size(px(13.0)))
                            .child("Photo sync drops captions"),
                    ),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Today ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground).tabular())
                            .child("2h 05m"),
                    ),
            )
    }
}

struct MemberDetails {
    key: Key,
    role: Signal<RoleName>,
    on_remove: EventHandler<()>,
}

component!(MemberDetails);

impl MemberDetails {
    #[track_caller]
    pub fn new(role: Signal<RoleName>) -> Self {
        Self {
            key: Key::here(),
            role,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for MemberDetails {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            role, on_remove, ..
        } = self;

        let member = member();
        let role_signal = role;
        let is_copied = use_signal(window, cx, || false);
        let copied = is_copied();
        let copy_email = move |_| {
            is_copied.set(true);
            start_timeout(
                {
                    let is_copied = is_copied;
                    move || is_copied.set(false)
                },
                COPIED_RESET_MS,
            );
        };
        let more_label = format!("More actions for {}", member.name);
        let more_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            Look::new().text_color(theme().muted_foreground),
        ]);
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(PresenceAvatar::new(member))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(member.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(member.title),
                    ),
            )
            .child(CurrentTask::new())
            .child(
                RoleMenu::new(role())
                    .member_name(member.name)
                    .on_change(move |next| role_signal.set(next)),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(more_look)
                            .aria_label(more_label)
                            .child(EllipsisIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(13.0)))
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .close_on_click(false)
                                    .on_click(copy_email)
                                    .child(
                                        Swap::new()
                                            .swap_key(copied.to_string())
                                            .content({ move || copy_glyph_of(copied) }),
                                    )
                                    .child(copy_label_of(copied)),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .variant(DropdownMenuItemVariant::Destructive)
                                    .on_click(move |_| on_remove.call(()))
                                    .child(UserMinusIcon::new())
                                    .child("Remove from team"),
                            ),
                    ),
            )
    }
}

struct RemovedNotice {
    key: Key,
    on_undo: EventHandler<()>,
}

component!(RemovedNotice);

impl RemovedNotice {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for RemovedNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_undo, .. } = self;

        let member = member();
        div()
            .look(Look::new().flex().min_h_9().items_center().gap_3())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(member.name),
                    )
                    .child(" was removed from Atlas Redesign. Open tasks stay assigned to Sana"),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_undo.call(()))
                    .child(RotateCcwIcon::new())
                    .child("Undo"),
            )
    }
}

fn content_of(is_removed: bool, role: Signal<RoleName>, removed: Signal<bool>) -> AnyElement {
    if is_removed {
        return RemovedNotice::new()
            .on_undo(move |_| removed.set(false))
            .into_any_element();
    }
    MemberDetails::new(role)
        .on_remove(move |_| removed.set(true))
        .into_any_element()
}

struct RowState {
    key: Key,
    is_removed: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    role: Signal<RoleName>,
    removed: Signal<bool>,
}

component!(RowState);

impl RowState {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        role: Signal<RoleName>,
        removed: Signal<bool>,
    ) -> Self {
        Self {
            key: Key::here(),
            is_removed: false,
            presence,
            motion,
            role,
            removed,
        }
    }

    pub fn is_removed(mut self, is_removed: bool) -> Self {
        self.is_removed = is_removed;
        self
    }
}

impl RenderOnce for RowState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_removed,
            presence,
            motion,
            role,
            removed,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(content_of(is_removed, role, removed))
            .carried(presence)
    }
}

pub struct Teams03 {
    key: Key,
}

component!(Teams03);
ndekoui_gpui::default_new!(Teams03);

#[allow(dead_code)]
impl Teams03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let role = use_signal(window, cx, || member().role);
        let removed = use_signal(window, cx, || false);
        let motion = variants_of(should_reduce_motion());
        let list = use_swap(window, cx, &removed(), |is_removed: &bool| *is_removed);
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .max_w(rems(36.0))
                    .rounded(theme().radius_xl)
                    .px_3()
                    .py_2p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    rows.into_iter().map(|row| {
                        RowState::new(row.presence, motion, role, removed)
                            .key(row.key.to_string())
                            .is_removed(row.item)
                    }),
                )),
            )
    }
}
