use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    FileSpreadsheetIcon, FileTextIcon, FolderIcon, Icon, IconProps, ImageIcon, MusicIcon, VideoIcon,
};
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::mesh_tile::MeshTile;

use super::dom::focus_later;
use super::model::{Item, Kind};
use super::store::{Store, act};

const PICTURE: &str = "relative grid place-items-center overflow-hidden rounded-lg bg-[color-mix(in_oklab,var(--kind)_12%,var(--card))] text-[var(--kind)]";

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
    let restore = move |_: &ev::MouseEvent| act(store, |cabinet| cabinet.restore(items.clone()));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message(title, options);
}

pub fn delete_selected(store: Store) {
    let count = store.with_untracked(|cabinet| cabinet.selected.len());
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
    let name = store.with_untracked(|cabinet| cabinet.name_of(folder));
    offer_undo(store, format!("{items} moved to {name}"), origins);
}

pub fn picture(id: u32, kind: Kind, class: &'static str) -> impl IntoView {
    let color = kind.color();
    let icon = icon_of(kind);
    let face = match kind {
        Kind::Image => {
            view! { <MeshTile seed=format!("file-{id}") class="absolute inset-0 size-full" /> }
                .into_any()
        }
        _ => icon(IconProps::builder().build()).into_any(),
    };
    view! {
        <span aria-hidden="true" class=cn(&[PICTURE, class]) style=format!("--kind:{color}")>
            {face}
        </span>
    }
}
