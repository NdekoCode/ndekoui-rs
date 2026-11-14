//! The Dioxus gallery of ndekoui-rs. Each primitive of the registry has a
//! page of its own at `/view/kit/<name>`, as on ndekoui's site, and every
//! other address shows the page that says it does not exist.

mod components;
mod item_presentation;
mod kit;
mod registry;
mod site;

use dioxus::prelude::*;
// Completes the browser APIs dioxus-web asks for (see `Cargo.toml`).
use web_sys as _;

use crate::item_presentation::ItemPresentation;
use crate::kit::{KIT_VIEW_PREFIX, KitUnit, kit_anchor_path_of, kit_unit_of};
use crate::registry::{RegistryItem, registry_item_of};
use crate::site::not_found::NotFound;
use crate::site::theme::use_theme_provider;

/// What the link back from a primitive's page is called.
const KIT_BACK_LABEL: &str = "Primitives";

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    dioxus::launch(App);
}

/// The path of an address, without its query or its fragment.
fn path_of(route: &str) -> &str {
    let end = route.find(['?', '#']);
    let Some(end) = end else {
        return route;
    };
    &route[..end]
}

/// The registry item that `path` names and the demo that shows it, when
/// both exist.
fn kit_item_at(path: &str) -> Option<(&'static RegistryItem, &'static KitUnit)> {
    let name = path.strip_prefix(KIT_VIEW_PREFIX)?;
    let item = registry_item_of(name)?;
    let unit = kit_unit_of(name)?;
    Some((item, unit))
}

/// The page `path` asks for: a primitive's own page, or the page that says
/// it does not exist.
fn page_at(path: &str) -> Element {
    let Some((item, unit)) = kit_item_at(path) else {
        return rsx! {
            NotFound {}
        };
    };
    kit_view_page(item, unit)
}

/// The page the address asks for, in the frame every page shares. The
/// address is read from Dioxus's history, which leaves out the folder the
/// gallery is served from, if any.
#[component]
fn App() -> Element {
    use_theme_provider();
    let route = history().current_route();
    let path = path_of(&route);
    let page = page_at(path);
    rsx! {
        div { class: "isolate min-h-screen",
            div { class: BARE_SHELL, {page} }
        }
    }
}

/// One primitive alone on its page, as `app/view/kit/[name]/page.tsx` shows
/// it.
fn kit_view_page(item: &'static RegistryItem, unit: &'static KitUnit) -> Element {
    let page_title = format!("{} - ndekoui", item.title);
    let back_href = kit_anchor_path_of(item.name);
    let demo = unit.demo;
    rsx! {
        document::Title { "{page_title}" }
        ItemPresentation {
            title: item.title,
            item_name: item.name,
            back_label: KIT_BACK_LABEL,
            back_href,
            width: unit.width,
            {demo()}
        }
    }
}
