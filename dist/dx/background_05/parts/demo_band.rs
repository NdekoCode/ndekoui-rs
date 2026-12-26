use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum BandAlign {
    #[default]
    Center,
    End,
}

fn alignment_of(align: BandAlign) -> &'static str {
    match align {
        BandAlign::Center => "justify-center",
        BandAlign::End => "justify-end pb-10",
    }
}

#[component]
pub fn DemoBand(
    title: &'static str,
    background: Element,
    #[props(default)] align: BandAlign,
    #[props(default)] autoplay_mark: Option<String>,
    onmounted: Option<EventHandler<MountedEvent>>,
    children: Element,
) -> Element {
    let title_id = use_id();
    let alignment = alignment_of(align);
    let class = format!(
        "bg-background @container relative isolate flex h-90 w-full flex-col items-center overflow-hidden rounded-xl {alignment}"
    );
    let mounted = move |event: MountedEvent| {
        if let Some(handler) = onmounted {
            handler.call(event);
        }
    };
    rsx! {
        section {
            aria_labelledby: "{title_id}",
            class,
            "data-ndekoui-autoplay": autoplay_mark,
            onmounted: mounted,
            {background}
            div { class: "relative flex max-w-lg flex-col items-center gap-5 px-6 text-center",
                h3 {
                    id: "{title_id}",
                    class: "text-2xl font-semibold text-balance @lg:text-3xl",
                    "{title}"
                }
                div { class: "flex flex-wrap items-center justify-center gap-2", {children} }
            }
        }
    }
}
