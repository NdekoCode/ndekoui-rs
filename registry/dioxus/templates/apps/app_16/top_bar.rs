use dioxus::prelude::*;
use ndekoui_dioxus::icons::DownloadIcon;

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
pub fn TopBar(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let art = studio.read().art();
    let size = studio.read().size;
    let file_name = studio.read().file_name();
    let address = avatar_data_url(&art, size);
    rsx! {
        header { class: "flex shrink-0 items-center gap-3 px-4 py-3",
            h1 { class: "hidden shrink-0 text-sm font-semibold @2xl:block", "Avatar studio" }
            div { class: "min-w-0 flex-1 @2xl:ml-4 @2xl:max-w-64", onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                Input {
                    aria_label: "Name of the avatar",
                    placeholder: "Name",
                    autocomplete: "off",
                    maxlength: "40",
                    value: art.seed.clone(),
                    on_value_change: move |name: String| studio.write().rename(name),
                }
            }
            div { class: "ml-auto hidden items-center gap-2 @2xl:flex",
                span { class: "text-muted-foreground text-xs", "Pixels" }
                Segments {
                    label: "Size of the file",
                    value: size.to_string(),
                    segments: size_segments(),
                    on_value_change: move |label: String| studio.write().change_size(&label),
                }
            }
            Button { href: address, "download": file_name,
                DownloadIcon {}
                "Download SVG"
            }
        }
    }
}
