use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

/// Where the band sets its headline and its actions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum BandAlign {
    #[default]
    Center,
    /// At the foot of the band, leaving its middle to the background.
    End,
}

fn alignment_of(align: BandAlign) -> &'static str {
    match align {
        BandAlign::Center => "justify-center",
        BandAlign::End => "justify-end pb-10",
    }
}

/// The band every background is shown in: the page colour, a headline in
/// the foreground colour and the actions laid straight over the
/// background, to prove that text stays readable above it.
/// `autoplay_mark` names the band for the demonstration that plays it.
#[component]
pub fn DemoBand(
    title: &'static str,
    /// The background under test. It fills the band, behind the headline
    /// and the actions.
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
