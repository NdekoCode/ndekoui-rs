//! The Leptos gallery of ndekoui-rs. The catalogue at `/` and `/kit` lists
//! the primitives of the registry in their groups, and each has a page of its
//! own at `/view/kit/<name>`, as on ndekoui's site.

mod components;
mod item_presentation;
mod kit;
mod registry;
mod site;

use leptos::prelude::*;

use crate::item_presentation::ItemPresentation;
use crate::kit::page::KitPage;
use crate::kit::{KIT_VIEW_PREFIX, KitUnit, kit_anchor_path_of, kit_unit_of};
use crate::registry::{RegistryItem, registry_item_of};
use crate::site::not_found::NotFound;
use crate::site::site_shell::SiteShell;
use crate::site::theme::provide_theme;

/// The addresses of the catalogue: the gallery's home, and the one the links
/// back from a primitive's page point to, as on ndekoui's site.
const CATALOGUE_PATHS: [&str; 2] = ["/", "/kit"];

/// What the link back from a primitive's page is called.
const KIT_BACK_LABEL: &str = "Primitives";

/// The frame of every page, as ndekoui's `BareShell` draws it.
const BARE_SHELL: &str = "font-[system-ui,-apple-system,'Segoe_UI',Roboto,'Helvetica_Neue',Arial,sans-serif] bg-background text-foreground min-h-screen antialiased";

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// The registry item that `path` names and the demo that shows it, when
/// both exist.
fn kit_item_at(path: &str) -> Option<(&'static RegistryItem, &'static KitUnit)> {
    let name = path.strip_prefix(KIT_VIEW_PREFIX)?;
    let item = registry_item_of(name)?;
    let unit = kit_unit_of(name)?;
    Some((item, unit))
}

fn is_catalogue_path(path: &str) -> bool {
    CATALOGUE_PATHS.contains(&path)
}

/// The page `path` asks for: the catalogue in the site's frame, as
/// `app/kit/layout.tsx` frames it, a primitive's own page, or the page that
/// says it does not exist.
fn page_at(path: &str) -> AnyView {
    if is_catalogue_path(path) {
        return view! {
            <SiteShell>
                <KitPage />
            </SiteShell>
        }
        .into_any();
    }
    let Some((item, unit)) = kit_item_at(path) else {
        return view! { <NotFound /> }.into_any();
    };
    view! { <KitViewPage item unit /> }.into_any()
}

/// The page the address asks for, in the frame every page shares.
#[component]
fn App() -> impl IntoView {
    provide_theme();
    let location = window().location();
    let path = location.pathname().unwrap_or_default();
    let page = page_at(&path);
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
