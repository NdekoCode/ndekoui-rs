use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, ImageIcon, WandIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{Attachment, AttachmentKind, SkillId, ToolId, skill_of, tool_of};

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * KILOBYTE;

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .pl_1p5()
        .pr_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
}

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_5()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn kind_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
}

fn format_bytes(bytes: u64) -> String {
    let size = bytes as f64;
    if size < MEGABYTE {
        let kilobytes = size / KILOBYTE;
        let rounded = kilobytes.round();
        let shown = rounded.max(1.0);
        return format!("{shown} KB");
    }
    let megabytes = size / MEGABYTE;
    format!("{megabytes:.1} MB")
}

fn kind_icon_of(kind: AttachmentKind) -> AnyElement {
    if kind == AttachmentKind::Photo {
        return ImageIcon::new().look(kind_icon_look()).into_any_element();
    }
    FileTextIcon::new()
        .look(kind_icon_look())
        .into_any_element()
}

struct RemoveButton {
    key: Key,
    label: String,
    on_remove: EventHandler<()>,
}

component!(RemoveButton);

impl RemoveButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for RemoveButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, on_remove, ..
        } = self;

        html::button()
            .look(remove_look())
            .aria_label(label)
            .on_click(move |_| on_remove.call(()))
            .child(XIcon::new().look(Look::new().size_3()))
    }
}

pub struct AttachmentChip {
    key: Key,
    attachment: Attachment,
    on_remove: Option<EventHandler<String>>,
}

component!(AttachmentChip);

#[allow(dead_code)]
impl AttachmentChip {
    #[track_caller]
    pub fn new(attachment: Attachment) -> Self {
        Self {
            key: Key::here(),
            attachment,
            on_remove: None,
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Some(Callback::new(on_remove));
        self
    }
}

impl RenderOnce for AttachmentChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            on_remove,
            ..
        } = self;

        let size = format_bytes(attachment.bytes);
        let label = format!("Remove {}", attachment.name);
        let id = attachment.id.clone();

        div()
            .look(chip_look())
            .child(kind_icon_of(attachment.kind))
            .child(
                div()
                    .look(Look::new().min_w_0().truncate())
                    .child(attachment.name.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .tabular(),
                    )
                    .child(size),
            )
            .when_some(on_remove, |parent, on_remove| {
                parent.child(
                    RemoveButton::new()
                        .label(label)
                        .on_remove(move |()| on_remove.call(id.clone())),
                )
            })
    }
}

pub struct ToolChip {
    key: Key,
    tool_id: ToolId,
    on_remove: EventHandler<ToolId>,
}

component!(ToolChip);

#[allow(dead_code)]
impl ToolChip {
    #[track_caller]
    pub fn new(tool_id: ToolId) -> Self {
        Self {
            key: Key::here(),
            tool_id,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(ToolId) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ToolChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool_id, on_remove, ..
        } = self;

        let tool = tool_of(tool_id);
        let label = format!("Turn off {}", tool.name);
        let looks = cn([chip_look(), Look::new().pl_1()]);

        div()
            .look(looks)
            .child(BrandTile::new().brand(tool.brand).size(BrandTileSize::Sm))
            .child(
                div()
                    .look(Look::new().min_w_0().truncate())
                    .child(tool.name),
            )
            .child(
                RemoveButton::new()
                    .label(label)
                    .on_remove(move |()| on_remove.call(tool_id)),
            )
    }
}

pub struct SkillChip {
    key: Key,
    skill_id: SkillId,
    on_remove: EventHandler<SkillId>,
}

component!(SkillChip);

#[allow(dead_code)]
impl SkillChip {
    #[track_caller]
    pub fn new(skill_id: SkillId) -> Self {
        Self {
            key: Key::here(),
            skill_id,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(SkillId) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for SkillChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            skill_id,
            on_remove,
            ..
        } = self;

        let skill = skill_of(skill_id);
        let label = format!("Turn off {}", skill.name);
        let looks = cn([chip_look(), Look::new().pl_1()]);

        div()
            .look(looks)
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_4()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.0)),
                    )
                    .data("aria-hidden", true)
                    .child(WandIcon::new().look(Look::new().size_2p5())),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().truncate())
                    .child(skill.name),
            )
            .child(
                RemoveButton::new()
                    .label(label)
                    .on_remove(move |()| on_remove.call(skill_id)),
            )
    }
}
