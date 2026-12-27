use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::DownloadIcon;

use crate::components::ui::avatar_art::avatar_data_url;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::data::SIZES;
use super::model::Studio;

fn size_segments() -> Vec<Segment> {
    let labels = SIZES.into_iter().map(|(label, _)| label);
    labels.map(|label| Segment::new(label, label)).collect()
}

#[component]
pub fn TopBar(studio: RwSignal<Studio>) -> impl IntoView {
    let name = Signal::derive(move || studio.with(|studio| studio.art().seed));
    let size = Signal::derive(move || studio.with(|studio| studio.size.to_string()));
    let file_name = move || studio.with(Studio::file_name);
    let address =
        Signal::derive(move || studio.with(|studio| avatar_data_url(&studio.art(), studio.size)));
    view! {
        <header class="flex shrink-0 items-center gap-3 px-4 py-3">
            <h1 class="hidden shrink-0 text-sm font-semibold @2xl:block">"Avatar studio"</h1>
            <div
                class="min-w-0 flex-1 @2xl:ml-4 @2xl:max-w-64"
                on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
            >
                <Input
                    attr:aria-label="Name of the avatar"
                    attr:placeholder="Name"
                    attr:autocomplete="off"
                    attr:maxlength="40"
                    value=name
                    on_value_change=move |name: String| studio.update(|studio| studio.rename(name))
                />
            </div>
            <div class="ml-auto hidden items-center gap-2 @2xl:flex">
                <span class="text-muted-foreground text-xs">"Pixels"</span>
                <Segments
                    label="Size of the file"
                    value=size
                    segments=size_segments()
                    on_value_change=move |label: String| {
                        studio.update(|studio| studio.change_size(&label));
                    }
                />
            </div>
            <Button href=address attr:download=file_name>
                <DownloadIcon />
                "Download SVG"
            </Button>
        </header>
    }
}
