use leptos::html::Section;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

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
#[component]
pub fn DemoBand(
    title: &'static str,
    /// The background under test. It fills the band, behind the headline
    /// and the actions.
    #[prop(into)]
    background: ViewFn,
    #[prop(optional)] align: BandAlign,
    #[prop(optional)] node_ref: NodeRef<Section>,
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let alignment = alignment_of(align);
    let class = format!(
        "bg-background @container relative isolate flex h-90 w-full flex-col items-center overflow-hidden rounded-xl {alignment}"
    );
    let label_id = title_id.clone();
    view! {
        <section node_ref=node_ref aria-labelledby=label_id class=class>
            {background.run()}
            <div class="relative flex max-w-lg flex-col items-center gap-5 px-6 text-center">
                <h3 id=title_id class="text-2xl font-semibold text-balance @lg:text-3xl">
                    {title}
                </h3>
                <div class="flex flex-wrap items-center justify-center gap-2">{children()}</div>
            </div>
        </section>
    }
}
