//! The Leptos gallery of ndekoui-rs. Each primitive of the registry has a
//! page of its own at `/view/kit/<name>`, as on ndekoui's site.

mod components;
mod item_presentation;
mod kit;
mod registry;
mod site;

use leptos::prelude::*;

use crate::item_presentation::ItemPresentation;
use crate::kit::{KitUnit, kit_unit_of};
use crate::registry::{RegistryItem, registry_item_of};
use crate::site::not_found::NotFound;
use crate::site::theme::provide_theme;

/// Where a primitive's own page lives, as `kitFullPagePathOf` gives it.
const KIT_VIEW_PREFIX: &str = "/view/kit/";

/// What the link back from a primitive's page is called.
const KIT_BACK_LABEL: &str = "Primitives";

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// Where the link back from a primitive's page points: its tile in the
/// catalogue, as `kitAnchorPathOf` gives it.
fn kit_anchor_path_of(name: &str) -> String {
    format!("/kit#{name}")
}

/// The registry item that `path` names and the demo that shows it, when
/// both exist.
fn kit_item_at(path: &str) -> Option<(&'static RegistryItem, &'static KitUnit)> {
    let name = path.strip_prefix(KIT_VIEW_PREFIX)?;
    let item = registry_item_of(name)?;
    let unit = kit_unit_of(name)?;
    Some((item, unit))
}

/// The page the address asks for: a primitive's own page, or the page that
/// says it does not exist.
#[component]
fn App() -> impl IntoView {
    provide_theme();
    let location = window().location();
    let path = location.pathname().unwrap_or_default();
    let kit_item = kit_item_at(&path);
    let page = match kit_item {
        Some((item, unit)) => view! { <KitViewPage item unit /> }.into_any(),
        None => view! { <NotFound /> }.into_any(),
    };
    view! {
        <div class="isolate min-h-screen">
            <div class=BARE_SHELL>{page}</div>
        </div>
    }
}

/// One primitive alone on its page, as `app/view/kit/[name]/page.tsx` shows
/// it.
#[component]
fn KitViewPage(item: &'static RegistryItem, unit: &'static KitUnit) -> impl IntoView {
    let page_title = format!("{} - ndekoui", item.title);
    document().set_title(&page_title);
    let back_href = kit_anchor_path_of(item.name);
    let demo = unit.demo;
    view! {
        <ItemPresentation
            title=item.title
            item_name=item.name
            back_label=KIT_BACK_LABEL
            back_href
            width=unit.width
        >
            {demo()}
        </ItemPresentation>
    }
}
