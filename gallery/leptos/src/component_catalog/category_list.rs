use leptos::html::Nav;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{DomRect, HtmlElement, Storage};

struct Place {
    top: i32,
    left: i32,
}

fn storage() -> Option<Storage> {
    window().session_storage().ok().flatten()
}

fn last_place_of(id: &str) -> Option<Place> {
    let stored = storage()?.get_item(id).ok().flatten()?;
    let (top, left) = stored.split_once(' ')?;
    let top = top.parse().ok()?;
    let left = left.parse().ok()?;
    Some(Place { top, left })
}

fn keep_place(list: &HtmlElement, id: &str) {
    let Some(storage) = storage() else {
        return;
    };
    let top = list.scroll_top();
    let left = list.scroll_left();
    let place = format!("{top} {left}");
    let _ = storage.set_item(id, &place);
}

fn scroll_list_to(list: &HtmlElement, place: &Place) {
    list.set_scroll_top(place.top);
    list.set_scroll_left(place.left);
}

fn is_in_view(list: &DomRect, link: &DomRect) -> bool {
    let fits_across = link.left() >= list.left() && link.right() <= list.right();
    let fits_down = link.top() >= list.top() && link.bottom() <= list.bottom();
    fits_across && fits_down
}

fn place_centred_on(link: &HtmlElement, list: &HtmlElement) -> Place {
    let half_height = list.client_height() / 2;
    let half_width = list.client_width() / 2;
    Place {
        top: link.offset_top() - half_height,
        left: link.offset_left() - half_width,
    }
}

fn open_link_of(list: &HtmlElement) -> Option<HtmlElement> {
    let link = list.query_selector("[aria-current=page]").ok().flatten()?;
    link.dyn_into::<HtmlElement>().ok()
}

fn show_open_link(list: &HtmlElement) {
    let Some(link) = open_link_of(list) else {
        return;
    };
    let list_box = list.get_bounding_client_rect();
    let link_box = link.get_bounding_client_rect();
    if is_in_view(&list_box, &link_box) {
        return;
    }
    let place = place_centred_on(&link, list);
    scroll_list_to(list, &place);
}

// NOTE: a link reloads the page, so the place of the list is kept under its id for the next page.
#[component]
pub fn CategoryList(
    id: &'static str,
    label: &'static str,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    let list_ref = NodeRef::<Nav>::new();
    Effect::new(move |_| {
        let Some(list) = list_ref.get() else {
            return;
        };
        if let Some(place) = last_place_of(id) {
            scroll_list_to(&list, &place);
        }
        show_open_link(&list);
    });
    let follow_scroll = move |_| {
        if let Some(list) = list_ref.get_untracked() {
            keep_place(&list, id);
        }
    };
    view! {
        <nav node_ref=list_ref id=id aria-label=label class=class on:scroll=follow_scroll>
            {children()}
        </nav>
    }
}
