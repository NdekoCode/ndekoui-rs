use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::data::LegalSection;
use super::legal_model::{document_of, section_dom_id_of};

const ROW_HEIGHT_PX: f64 = 28.0;

/// A section becomes current once its heading passes this line, measured from the top of the window.
const READING_LINE_PX: f64 = 120.0;

const BOTTOM_SLACK_PX: f64 = 4.0;

const LINK: &str = "focus-visible:ring-ring/25 flex h-7 items-center truncate rounded-sm ps-3.5 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const PREVENT_SCROLL: &str = r#"{"preventScroll":true}"#;

fn scroll_options_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return r#"{"behavior":"auto","block":"start"}"#;
    }
    r#"{"behavior":"smooth","block":"start"}"#
}

fn link_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("location");
    }
    None
}

fn is_scrolled_to_bottom() -> bool {
    let window = window();
    let inner_height = window.inner_height().ok();
    let inner_height = inner_height.and_then(|height| height.as_f64());
    let scroll_y = window.scroll_y().unwrap_or_default();
    let scrolled = inner_height.unwrap_or_default() + scroll_y;
    let root = document().document_element();
    let page_height = root.map(|root| root.scroll_height()).unwrap_or_default();
    scrolled >= f64::from(page_height) - BOTTOM_SLACK_PX
}

fn is_above_reading_line(dom_id: &str) -> bool {
    let Some(heading) = document().get_element_by_id(dom_id) else {
        return false;
    };
    let top = heading.get_bounding_client_rect().top();
    top <= READING_LINE_PX
}

/// The last heading above the reading line, or the last section once the page cannot scroll further.
fn current_section_of(
    document_id: &'static str,
    sections: &'static [LegalSection],
) -> &'static str {
    let Some(last_section) = sections.last() else {
        return "";
    };
    if is_scrolled_to_bottom() {
        return last_section.id;
    }
    let mut current = sections[0].id;
    for section in sections {
        let dom_id = section_dom_id_of(document_id, section.id);
        if is_above_reading_line(&dom_id) {
            current = section.id;
        }
    }
    current
}

/// Follows the window scroll once per frame and names the section being read.
pub fn use_current_section(document_id: Signal<&'static str>) -> Signal<&'static str> {
    let first_sections = document_of(document_id.get_untracked()).sections;
    let current_id = RwSignal::new(first_sections[0].id);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let id = document_id.get();
        let sections = document_of(id).sections;
        let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
        let measure = move || {
            frame.set_value(None);
            let next = current_section_of(id, sections);
            current_id.set(next);
        };
        let schedule = move || {
            let is_waiting = frame.with_value(Option::is_some);
            if is_waiting {
                return;
            }
            let handle = request_animation_frame_with_handle(measure).ok();
            frame.set_value(handle);
        };
        schedule();
        let on_scroll = window_event_listener(ev::scroll, move |_| schedule());
        let on_resize = window_event_listener(ev::resize, move |_| schedule());
        on_cleanup(move || {
            if let Some(handle) = frame.get_value() {
                handle.cancel();
            }
            on_scroll.remove();
            on_resize.remove();
        });
    });
    current_id.into()
}

/// `element[method](options)`, the options written as JSON.
fn call_with_options(element: &Element, method: &str, options: &str) {
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str(method);
    let Ok(found) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(found) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = found.call1(element, &options);
}

#[component]
fn SectionLink(
    document_id: &'static str,
    section: &'static LegalSection,
    current_id: Signal<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let dom_id = section_dom_id_of(document_id, section.id);
    let href = format!("#{dom_id}");
    let is_current = Memo::new(move |_| current_id.get() == section.id);
    let class = move || {
        let tone = link_tone_of(is_current.get());
        cn(&[LINK, tone])
    };
    let jump = move |event: ev::MouseEvent| {
        let Some(heading) = document().get_element_by_id(&dom_id) else {
            return;
        };
        event.prevent_default();
        let options = scroll_options_of(should_reduce_motion.get_untracked());
        call_with_options(&heading, "scrollIntoView", options);
        call_with_options(&heading, "focus", PREVENT_SCROLL);
    };
    view! {
        <li>
            <a
                href=href
                aria-current=move || aria_current_of(is_current.get())
                on:click=jump
                class=class
            >
                {section.title}
            </a>
        </li>
    }
}

/// The sections of the open document, with a marker that travels to the one being read.
#[component]
pub fn SectionIndex(
    document_id: &'static str,
    #[prop(into)] current_id: Signal<&'static str>,
) -> impl IntoView {
    let sections = document_of(document_id).sections;
    let marker_style = move || {
        let current = current_id.get();
        let current_index = sections.iter().position(|section| section.id == current);
        let marker_index = current_index.unwrap_or_default();
        let marker_index = marker_index as f64;
        let marker_offset = marker_index * ROW_HEIGHT_PX;
        format!("height:{ROW_HEIGHT_PX}px;transform:translateY({marker_offset}px)")
    };
    let links = sections
        .iter()
        .map(|section| view! { <SectionLink document_id=document_id section=section current_id=current_id /> })
        .collect_view();
    view! {
        <nav aria-label="On this page" class="flex flex-col gap-2">
            <p class="text-muted-foreground text-xs">"On this page"</p>
            <div class="relative">
                <span
                    aria-hidden="true"
                    class="hairline-l border-border absolute inset-y-0 start-0"
                ></span>
                <span
                    aria-hidden="true"
                    style=marker_style
                    class="absolute start-0 top-0 flex w-0.5 py-1.5 transition-transform duration-300 ease-(--ease-out-strong)"
                >
                    <span class="bg-primary w-full rounded-full"></span>
                </span>
                <ul class="flex flex-col">{links}</ul>
            </div>
        </nav>
    }
}
