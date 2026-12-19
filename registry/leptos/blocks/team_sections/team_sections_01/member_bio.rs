use leptos::html::P;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, ResizeObserver};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TOGGLE_LABELS: [&str; 2] = ["Read more", "Show less"];

const BIO: &str = "text-muted-foreground text-[13px] leading-5 text-pretty";

const TOGGLE: &str = "-mx-1 h-6 px-1 text-[13px]";

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Show less";
    }
    "Read more"
}

fn clamp_of(is_open: bool) -> &'static str {
    if is_open {
        return "line-clamp-none";
    }
    "line-clamp-3"
}

/// Whether the clamp hides part of the text.
fn is_cut(element: &Element) -> bool {
    let scroll_height = element.scroll_height();
    let client_height = element.client_height();
    scroll_height > client_height
}

/// A resize observer that tells whether the clamp hides something, at
/// every width, and stops when it is dropped. While the bio is open there
/// is nothing to measure, so the last answer stands.
struct CutWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut()>,
}

impl CutWatch {
    fn start(element: &Element, is_open: Signal<bool>, can_expand: RwSignal<bool>) -> Option<Self> {
        let measured = element.clone();
        let on_resize = Closure::<dyn FnMut()>::new(move || {
            let is_shown_whole = is_open.try_get_untracked().unwrap_or_default();
            if is_shown_whole {
                return;
            }
            let cut = is_cut(&measured);
            let _ = can_expand.try_set(cut);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(element);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for CutWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// `useCanExpand`: Read more shows only when the clamp hides something.
fn use_can_expand(text_ref: NodeRef<P>, is_open: Signal<bool>) -> Signal<bool> {
    let can_expand = RwSignal::new(true);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(text) = text_ref.get() else {
            return;
        };
        let watch = CutWatch::start(&text, is_open, can_expand);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });
    can_expand.into()
}

/// A bio cut to three lines, with Read more when the cut hides something.
#[component]
pub fn MemberBio(
    name: &'static str,
    bio: &'static str,
    is_open: Signal<bool>,
    is_pressed: Signal<bool>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let bio_id = use_id();
    let text_ref = NodeRef::<P>::new();
    let can_expand = use_can_expand(text_ref, is_open);
    let shows_toggle = Memo::new(move |_| {
        let can = can_expand.get();
        let open = is_open.get();
        can || open
    });
    let text_class = move || cn(&[BIO, clamp_of(is_open.get())]);
    let toggle_class = Signal::derive(move || cn(&[TOGGLE, pressed_quiet_of(is_pressed.get())]));
    let label = Signal::derive(move || toggle_label_of(is_open.get()).to_string());
    let labels = TOGGLE_LABELS.iter().map(|label| label.to_string());
    let labels = StoredValue::new(labels.collect::<Vec<String>>());
    let controls = StoredValue::new(bio_id.clone());
    let about = StoredValue::new(format!(" about {name}"));
    view! {
        <div class="flex flex-col items-start gap-1">
            <AnimatedSize class="w-full">
                <p node_ref=text_ref id=bio_id class=text_class>
                    {bio}
                </p>
            </AnimatedSize>
            <Show when=move || shows_toggle.get()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Link
                    size=ButtonSize::Sm
                    attr:aria-expanded=move || is_open.get().to_string()
                    attr:aria-controls=controls.get_value()
                    on_click=move |_| on_toggle.run(())
                    class=toggle_class
                >
                    <WordRoll text=label labels=labels.get_value() />
                    <span class="sr-only">{about.get_value()}</span>
                </Button>
            </Show>
        </div>
    }
}
