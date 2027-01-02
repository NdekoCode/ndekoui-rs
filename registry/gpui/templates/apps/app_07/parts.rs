use gpui::ClickEvent;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    FileSpreadsheetIcon, FileTextIcon, FolderIcon, Icon, ImageIcon, MusicIcon, VideoIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::mesh_tile::MeshTile;

use super::dom::focus_later;
use super::model::{Item, Kind};
use super::store::{Store, act};

fn picture_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .using(|look, vars| {
            look.bg(mix(vars.color("kind"), theme().card, 0.12))
                .text_color(vars.color("kind"))
        })
}

pub fn icon_of(kind: Kind) -> Icon {
    match kind {
        Kind::Folder => FolderIcon,
        Kind::Image => ImageIcon,
        Kind::Document => FileTextIcon,
        Kind::Sheet => FileSpreadsheetIcon,
        Kind::Audio => MusicIcon,
        Kind::Video => VideoIcon,
    }
}

fn offer_undo(store: Store, title: String, items: Vec<Item>) {
    let restore = move |_: &ClickEvent| act(store, |cabinet| cabinet.restore(items.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message(title, options);
}

pub fn delete_selected(store: Store) {
    let count = store.peek().selected.len();
    if count == 0 {
        return;
    }
    let mut gone = Vec::new();
    act(store, |cabinet| gone = cabinet.delete_selected());
    let items = count_of(count, "item", None);
    offer_undo(store, format!("{items} deleted"), gone);
    focus_later("[data-file]".to_string());
}

pub fn move_selected(store: Store, folder: u32) {
    let mut origins = Vec::new();
    act(store, |cabinet| origins = cabinet.move_to(folder));
    if origins.is_empty() {
        return;
    }
    let items = count_of(origins.len(), "item", None);
    let name = store.peek().name_of(folder);
    offer_undo(store, format!("{items} moved to {name}"), origins);
}

pub struct Picture {
    key: Key,
    item: Item,
    look: Look,
}

component!(Picture);

#[allow(dead_code)]
impl Picture {
    #[track_caller]
    pub fn new(item: Item) -> Self {
        Self {
            key: Key::here(),
            item,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, look, .. } = self;

        let icon = icon_of(item.kind);
        let color = item.kind.color();
        div()
            .look(cn([
                cn([picture_look(), look]),
                Look::new().var("kind", css_color(color)),
            ]))
            .data("aria-hidden", true)
            .map(|parent| {
                if item.kind == Kind::Image {
                    return parent.child(
                        MeshTile::new()
                            .look(Look::new().absolute().inset_0().size_full())
                            .seed(format!("file-{}", item.id)),
                    );
                }
                parent.child(icon.draw().into_any_element())
            })
    }
}
