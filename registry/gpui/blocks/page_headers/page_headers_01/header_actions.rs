use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::icons::{
    ArchiveIcon, ArchiveRestoreIcon, CheckIcon, EllipsisIcon, EyeIcon, PencilIcon, Share2Icon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionId {
    Edit,
    Share,
    Watch,
}

impl ActionId {
    fn key(self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::Share => "share",
            Self::Watch => "watch",
        }
    }
}

const BY_PRIORITY: &[ActionId] = &[ActionId::Edit, ActionId::Share, ActionId::Watch];

const ROW_ORDER: &[ActionId] = &[ActionId::Watch, ActionId::Share, ActionId::Edit];

const UNREACHABLE: i32 = -1;

const TITLE_PX: f32 = 160.0;

const TITLE_GAP_PX: f32 = 12.0;

const ACTION_GAP_PX: f32 = 8.0;

fn row_look() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

/// How many actions stand beside the title, which keeps `TITLE_PX`. The others go in the menu.
fn fitting_count(row: Pixels, more: Pixels, actions: &[Pixels]) -> usize {
    let budget = row - px(TITLE_PX) - px(TITLE_GAP_PX);
    let mut used = more;
    let mut count = 0;
    for width in actions {
        let next = used + px(ACTION_GAP_PX) + *width;
        if next > budget {
            break;
        }
        used = next;
        count += 1;
    }
    count
}

fn width_of(measured: BoxProbe) -> Option<Pixels> {
    measured.get().map(|area| area.size.width)
}

/// A button that is laid out to be measured, and never seen.
fn measured_button(button: Button, measured: BoxProbe) -> impl IntoElement {
    let button = button.tabindex(UNREACHABLE);
    div().relative().child(button).child(measured.probe())
}

fn is_in_row(id: ActionId, visible_count: usize) -> bool {
    let shown = &BY_PRIORITY[..visible_count];
    shown.contains(&id)
}

fn watch_label_of(is_watching: bool) -> &'static str {
    if is_watching {
        return "Watching";
    }
    "Watch"
}

fn variant_of(id: ActionId) -> ButtonVariant {
    if id == ActionId::Edit {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn unmeasured_of(is_measured: bool) -> Look {
    if is_measured {
        return Look::new();
    }
    Look::new().opacity(0.0)
}

fn share_icon_of(is_link_copied: bool) -> AnyElement {
    if is_link_copied {
        return CheckIcon::new().into_any_element();
    }
    Share2Icon::new().into_any_element()
}

fn watch_icon_of(is_watching: bool) -> AnyElement {
    if is_watching {
        return CheckIcon::new().into_any_element();
    }
    EyeIcon::new().into_any_element()
}

struct Actions {
    is_watching: bool,
    is_link_copied: bool,
    on_edit: EventHandler<()>,
    on_share: EventHandler<()>,
    on_watch: EventHandler<()>,
}

impl Actions {
    fn handler_of(&self, id: ActionId) -> EventHandler<()> {
        match id {
            ActionId::Edit => self.on_edit.clone(),
            ActionId::Share => self.on_share.clone(),
            ActionId::Watch => self.on_watch.clone(),
        }
    }

    fn label_of(&self, id: ActionId) -> &'static str {
        match id {
            ActionId::Edit => "Edit",
            ActionId::Share => "Share",
            ActionId::Watch => watch_label_of(self.is_watching),
        }
    }

    fn glyph_of(&self, id: ActionId) -> AnyElement {
        match id {
            ActionId::Edit => PencilIcon::new().into_any_element(),
            ActionId::Share => {
                let is_link_copied = self.is_link_copied;
                Swap::new()
                    .swap_key(is_link_copied.to_string())
                    .content(move || share_icon_of(is_link_copied))
                    .into_any_element()
            }
            ActionId::Watch => {
                let is_watching = self.is_watching;
                Swap::new()
                    .swap_key(is_watching.to_string())
                    .content(move || watch_icon_of(is_watching))
                    .into_any_element()
            }
        }
    }
}

fn row_button_of(id: ActionId, actions: &Actions) -> AnyElement {
    let variant = variant_of(id);
    let handler = actions.handler_of(id);
    let label = actions.label_of(id);
    let key = id.key();
    Button::new()
        .key(key)
        .r#type("button")
        .variant(variant)
        .data(format!("action={key}"), true)
        .on_click(move |_| handler.call(()))
        .child(actions.glyph_of(id))
        .child(label)
        .into_any_element()
}

fn folded_item_of(id: ActionId, actions: &Actions) -> AnyElement {
    let handler = actions.handler_of(id);
    let label = actions.label_of(id);
    let key = id.key();
    DropdownMenuItem::new()
        .key(key)
        .on_click(move |_| handler.call(()))
        .child(actions.glyph_of(id))
        .child(label)
        .into_any_element()
}

fn archive_item_of(is_archived: bool, on_archive: EventHandler<()>) -> AnyElement {
    if is_archived {
        return DropdownMenuItem::new()
            .on_click(move |_| on_archive.call(()))
            .child(ArchiveRestoreIcon::new())
            .child("Restore project")
            .into_any_element();
    }
    DropdownMenuItem::new()
        .variant(DropdownMenuItemVariant::Destructive)
        .on_click(move |_| on_archive.call(()))
        .child(ArchiveIcon::new())
        .child("Archive project")
        .into_any_element()
}

pub struct HeaderActions {
    key: Key,
    is_watching: bool,
    is_link_copied: bool,
    is_archived: bool,
    on_edit: EventHandler<()>,
    on_share: EventHandler<()>,
    on_watch: EventHandler<()>,
    on_archive: EventHandler<()>,
}

roots!(HeaderActions);
ndekoui_gpui::default_new!(HeaderActions);

#[allow(dead_code)]
impl HeaderActions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_watching: false,
            is_link_copied: false,
            is_archived: false,
            on_edit: Callback::new(|_| {}),
            on_share: Callback::new(|_| {}),
            on_watch: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn is_watching(mut self, is_watching: bool) -> Self {
        self.is_watching = is_watching;
        self
    }

    pub fn is_link_copied(mut self, is_link_copied: bool) -> Self {
        self.is_link_copied = is_link_copied;
        self
    }

    pub fn is_archived(mut self, is_archived: bool) -> Self {
        self.is_archived = is_archived;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_share(mut self, on_share: impl Fn(()) + 'static) -> Self {
        self.on_share = Callback::new(on_share);
        self
    }

    pub fn on_watch(mut self, on_watch: impl Fn(()) + 'static) -> Self {
        self.on_watch = Callback::new(on_watch);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(()) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }
}

impl RenderRoots for HeaderActions {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            is_watching,
            is_link_copied,
            is_archived,
            on_edit,
            on_share,
            on_watch,
            on_archive,
            ..
        } = self;

        let row = use_box(window, cx);
        let edit = use_box(window, cx);
        let share = use_box(window, cx);
        let watch = use_box(window, cx);
        let more = use_box(window, cx);
        let widths = [edit, share, watch].map(width_of);
        let widths: Vec<Pixels> = widths.into_iter().flatten().collect();
        let is_measured = widths.len() == BY_PRIORITY.len();
        let row_width = width_of(row).unwrap_or_default();
        let more_width = width_of(more).unwrap_or_default();
        let count = match is_measured {
            true => fitting_count(row_width, more_width, &widths),
            false => BY_PRIORITY.len(),
        };
        let actions = Actions {
            is_watching,
            is_link_copied,
            on_edit,
            on_share,
            on_watch,
        };
        let folded = &BY_PRIORITY[count..];
        let has_folded = !folded.is_empty();
        let unmeasured = unmeasured_of(is_measured);
        let own_row_look = cn([row_look(), unmeasured]);
        let more_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        Roots::new()
            .child(
                div()
                    .look(own_row_look)
                    .children(
                        ROW_ORDER
                            .iter()
                            .filter(|&id| is_in_row(*id, count))
                            .map(|id| row_button_of(*id, &actions)),
                    )
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(more_look)
                                    .data("action=more", true)
                                    .aria_label("More actions")
                                    .child(EllipsisIcon::new()),
                            )
                            .child(
                                DropdownMenuContent::new()
                                    .look(Look::new().min_w_48())
                                    .align(Align::End)
                                    .children(folded.iter().map(|id| folded_item_of(*id, &actions)))
                                    .when(has_folded, |parent| {
                                        parent.child(DropdownMenuSeparator::new())
                                    })
                                    .child(archive_item_of(is_archived, on_archive)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_0()
                            .w_0()
                            .overflow_hidden(),
                    )
                    .child(
                        div()
                            .look(Look::new().invisible().flex().w_fit().gap_2())
                            .child(measured_button(
                                Button::new().child(PencilIcon::new()).child("Edit"),
                                edit,
                            ))
                            .child(measured_button(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .child(Share2Icon::new())
                                    .child("Share"),
                                share,
                            ))
                            .child(measured_button(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .child(EyeIcon::new())
                                    .child("Watching"),
                                watch,
                            ))
                            .child(measured_button(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .child(EllipsisIcon::new()),
                                more,
                            )),
                    ),
            )
            .child(row.probe())
    }
}
