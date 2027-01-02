use ndekoui_gpui::icons::{
    EyeIcon, EyeOffIcon, MonitorIcon, PlusIcon, StickyNoteIcon, TextQuoteIcon, TypeIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarMenu,
    SidebarMenuAction, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, sidebar_action,
};

use super::model::{Editor, KINDS, Kind, Layer};

pub struct KindIcon {
    key: Key,
    kind: Kind,
}

component!(KindIcon);

#[allow(dead_code)]
impl KindIcon {
    #[track_caller]
    pub fn new(kind: Kind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for KindIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        match kind {
            Kind::Title => TypeIcon::new().into_any_element(),
            Kind::Text => TextQuoteIcon::new().into_any_element(),
            Kind::Note => StickyNoteIcon::new().into_any_element(),
        }
    }
}

fn eye_label_of(layer: &Layer) -> String {
    if layer.is_visible {
        return format!("Hide {}", layer.text);
    }
    format!("Show {}", layer.text)
}

fn text_look_of(is_visible: bool) -> Look {
    if is_visible {
        return Look::new().min_w_0().flex_1().truncate();
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_0()
        .flex_1()
        .truncate()
        .line_through()
}

struct LayerItem {
    key: Key,
    layer: Layer,
    editor: Signal<Editor>,
}

component!(LayerItem);

impl LayerItem {
    #[track_caller]
    pub fn new(layer: Layer, editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            layer,
            editor,
        }
    }
}

impl RenderOnce for LayerItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { layer, editor, .. } = self;

        let editor = editor;
        let id = layer.id;
        let is_visible = layer.is_visible;
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .is_active(editor.read().selected == Some(id))
                    .on_click({
                        let editor = editor.clone();
                        let id = id.clone();
                        move |_| editor.write().select(id)
                    })
                    .child(KindIcon::new(layer.kind))
                    .child(
                        div()
                            .look(text_look_of(is_visible))
                            .child(layer.text.clone()),
                    ),
            )
            .child(
                SidebarMenuAction::new()
                    .label(eye_label_of(&layer))
                    .shows_on_hover(is_visible)
                    .on_click(move |_| editor.write().toggle_visible(id))
                    .map(|parent| {
                        if is_visible {
                            return parent.child(EyeIcon::new());
                        }
                        parent.child(EyeOffIcon::new())
                    }),
            )
    }
}

struct AddMenu {
    key: Key,
    editor: Signal<Editor>,
}

component!(AddMenu);

impl AddMenu {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for AddMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let editor = editor;
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([sidebar_action(), Look::new().top_2p5().right_3()]))
                    .aria_label("Add a layer")
                    .child(PlusIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_40())
                    .align(Align::End)
                    .children(KINDS.into_iter().map(|kind| {
                        DropdownMenuItem::new()
                            .key(kind.label())
                            .on_click({
                                let editor = editor.clone();
                                let kind = kind.clone();
                                move |_| editor.write().add(kind)
                            })
                            .child(KindIcon::new(kind))
                            .child(kind.label())
                    })),
            )
    }
}

pub struct LayersSidebar {
    key: Key,
    editor: Signal<Editor>,
}

component!(LayersSidebar);

#[allow(dead_code)]
impl LayersSidebar {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for LayersSidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let editor = editor;
        let screens = editor.read().screens.clone();
        let layers = editor.read().screen().layers;
        Sidebar::new()
            .label("Screens and layers")
            .width("15rem")
            .child(
                SidebarHeader::new().child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .h_8()
                                .items_center()
                                .px_2()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::SEMIBOLD),
                        )
                        .child("Pier 9 signs"),
                ),
            )
            .child(
                SidebarContent::new()
                    .child(
                        SidebarGroup::new()
                            .child(SidebarGroupLabel::new().child("Screens"))
                            .child(SidebarMenu::new().children(screens.into_iter().map(
                                |screen| {
                                    SidebarMenuItem::new()
                                        .key(screen.id.to_string())
                                        .child(
                                            SidebarMenuButton::new()
                                                .is_active(editor.read().is_open(screen.id))
                                                .keeps_sheet(true)
                                                .on_click({
                                                    let editor = editor.clone();
                                                    let screen = screen.clone();
                                                    move |_| editor.write().open(screen.id)
                                                })
                                                .child(MonitorIcon::new())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .min_w_0()
                                                                .flex_1()
                                                                .truncate(),
                                                        )
                                                        .child(screen.name),
                                                ),
                                        )
                                        .child(
                                            SidebarMenuBadge::new()
                                                .child(screen.layers.len().to_string()),
                                        )
                                },
                            ))),
                    )
                    .child(
                        SidebarGroup::new()
                            .child(SidebarGroupLabel::new().child("Layers"))
                            .child(AddMenu::new(editor))
                            .child(SidebarMenu::new().children(layers.into_iter().map(|layer| {
                                LayerItem::new(layer.clone(), editor).key(layer.id.to_string())
                            }))),
                    ),
            )
    }
}
