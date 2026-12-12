use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, ResizeObserver};
use ndekoui_leptos::cn;
use ndekoui_leptos::use_id;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::glyphs::PersonAvatar;
use super::parts::motion_parts::Swap;
use super::parts::people::{actor_name_of, person_of};
use super::parts::time::relative_time_of;

/// A run of a quote's text; a mention is drawn on a tint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Segment {
    text: &'static str,
    is_mention: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QuotedEvent {
    id: &'static str,
    actor_id: &'static str,
    at: &'static str,
    action: &'static str,
    task_key: &'static str,
    quote: &'static [Segment],
}

const EVENTS: [QuotedEvent; 3] = [
    QuotedEvent {
        id: "q1",
        actor_id: "sana",
        at: "2026-11-05T10:46:00",
        action: "mentioned you in a comment on",
        task_key: "MOS-217",
        quote: &[
            Segment {
                text: "@Amara",
                is_mention: true,
            },
            Segment {
                text: " the quarterly report filters now keep their values when you switch between teams. The saved views still forget the date range though, so I left that part for a follow-up task. Could you check whether finance needs the range saved before Friday, or whether the follow-up can wait for the next cycle?",
                is_mention: false,
            },
        ],
    },
    QuotedEvent {
        id: "q2",
        actor_id: "leo",
        at: "2026-11-05T09:58:00",
        action: "replied to your comment on",
        task_key: "MOS-214",
        quote: &[Segment {
            text: "Agreed, the totals row goes last. I will ship the column picker today and keep the totals for tomorrow morning.",
            is_mention: false,
        }],
    },
    QuotedEvent {
        id: "q3",
        actor_id: "tomas",
        at: "2026-11-04T16:12:00",
        action: "mentioned you in a comment on",
        task_key: "MOS-209",
        quote: &[
            Segment {
                text: "The refund copy reads well. ",
                is_mention: false,
            },
            Segment {
                text: "@Amara",
                is_mention: true,
            },
            Segment {
                text: ", can the second paragraph lose the legal wording? Support says people stop reading there, and the same terms already sit behind the link at the foot of the page, so nothing is lost if we cut it.",
                is_mention: false,
            },
        ],
    },
];

const QUOTE: &str = "text-[13px] leading-5 [overflow-wrap:anywhere]";

const MENTION: &str =
    "bg-primary/10 text-primary-ink dark:bg-primary/20 rounded-[4px] px-0.5 font-medium";

const TOGGLE: &str = "text-primary-ink focus-visible:ring-ring/25 mt-1 cursor-pointer rounded-sm text-xs font-medium outline-none hover:underline focus-visible:ring-[3px]";

fn quote_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[QUOTE]);
    }
    cn(&[QUOTE, "line-clamp-2"])
}

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Show less";
    }
    "Show more"
}

/// A run of the quote; a mention is drawn on a tint.
fn segment_view_of(segment: &Segment) -> AnyView {
    let text = segment.text;
    if segment.is_mention {
        return view! { <span class=MENTION>{text}</span> }.into_any();
    }
    view! { <span>{text}</span> }.into_any()
}

/// Whether the clamped text holds more than it shows.
fn overflows_of(element: &Element) -> bool {
    let scroll_height = element.scroll_height();
    let client_height = element.client_height();
    scroll_height > client_height + 1
}

/// A resize observer that tells whether the text is clamped, and stops
/// when it is dropped.
struct ClampWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut()>,
}

impl ClampWatch {
    fn start(element: &Element, is_clamped: RwSignal<bool>) -> Option<Self> {
        let measured = element.clone();
        let on_resize = Closure::<dyn FnMut()>::new(move || {
            let overflows = overflows_of(&measured);
            let _ = is_clamped.try_set(overflows);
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

impl Drop for ClampWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The quote, cut to two lines while it is closed. While closed, it
/// reports whether the cut hides any text.
#[component]
fn QuoteText(
    segments: &'static [Segment],
    #[prop(into)] is_open: Signal<bool>,
    text_id: String,
    is_clamped: RwSignal<bool>,
) -> impl IntoView {
    let text_ref = NodeRef::<leptos::html::P>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(text) = text_ref.get() else {
            return;
        };
        if is_open.get() {
            return;
        }
        let watch = ClampWatch::start(&text, is_clamped);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });
    let classes = move || quote_class_of(is_open.get());
    let runs = segments.iter().map(segment_view_of).collect_view();
    view! {
        <p node_ref=text_ref id=text_id class=classes>
            {runs}
        </p>
    }
}

#[component]
fn QuotedEntry(event: QuotedEvent) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let is_clamped = RwSignal::new(false);
    let text_id = use_id();
    let controls = StoredValue::new(text_id.clone());
    let shows_toggle = move || is_clamped.get() || is_open.get();
    let label = Signal::derive(move || toggle_label_of(is_open.get()).to_string());
    let expanded = move || is_open.get().to_string();
    let toggle = move |_| is_open.update(|open| *open = !*open);
    view! {
        <li class="flex gap-3 py-2.5">
            <PersonAvatar person=person_of(event.actor_id) class="size-7 text-[10px]" />
            <div class="min-w-0 flex-1">
                <div class="flex items-start justify-between gap-3">
                    <p class="text-muted-foreground min-w-0 text-[13px] leading-5">
                        <span class="text-foreground font-medium">
                            {actor_name_of(event.actor_id)}
                        </span>
                        " "
                        {event.action}
                        " "
                        <span class="text-foreground tabular-nums">{event.task_key}</span>
                    </p>
                    <time
                        datetime=event.at
                        class="text-muted-foreground shrink-0 pt-0.5 text-xs tabular-nums"
                    >
                        {relative_time_of(event.at)}
                    </time>
                </div>
                <blockquote class="bg-foreground/[0.03] mt-1.5 rounded-lg px-3 py-2">
                    <AnimatedSize>
                        <QuoteText
                            segments=event.quote
                            is_open=is_open
                            text_id=text_id
                            is_clamped=is_clamped
                        />
                    </AnimatedSize>
                    <Show when=shows_toggle>
                        <button
                            type="button"
                            aria-expanded=expanded
                            aria-controls=controls.get_value()
                            on:click=toggle
                            class=TOGGLE
                        >
                            <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width>
                                <Swap swap_key=label>{move || label.get()}</Swap>
                            </AnimatedSize>
                        </button>
                    </Show>
                </blockquote>
            </div>
        </li>
    }
}

/// Mentions and replies with the quoted comment cut to two lines; Show
/// more opens the rest and appears only when the cut hides something.
#[component]
pub fn Activity07() -> impl IntoView {
    let entries = EVENTS
        .into_iter()
        .map(|event| view! { <QuotedEntry event=event /> })
        .collect_view();
    view! {
        <section aria-label="Mentions and replies" class="w-full max-w-md">
            <h3 class="text-sm font-medium">"Mentions and replies"</h3>
            <ul class="mt-1">{entries}</ul>
        </section>
    }
}
