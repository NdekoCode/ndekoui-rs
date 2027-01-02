use ndekoui_gpui::prelude::*;

use crate::components::core::linear_modal::{LinearModal, LinearModalFeature, LinearModalImage};

fn releases() -> Vec<LinearModalFeature> {
    vec![
        LinearModalFeature { id : "release-4-2".to_string(), title : "Offline drafts"
        .to_string(), summary : "Version 4.2, 28 October".to_string(), description :
        "Issues you write on a train or a plane are kept on your device and sent when the connection comes back. A small mark on the issue shows it is still waiting."
        .to_string(), image : LinearModalImage { src : "/images/scenes/scene-07.svg"
        .to_string(), alt : "A full moon over a dark ridge".to_string(), }, points :
        Vec::new(), }, LinearModalFeature { id : "release-4-1".to_string(), title :
        "Faster search".to_string(), summary : "Version 4.1, 9 October".to_string(),
        description :
        "Search now starts with the issues you opened last and narrows as you type, even in the largest workspaces."
        .to_string(), image : LinearModalImage { src : "/images/scenes/scene-04.svg"
        .to_string(), alt : "A pale valley between hills".to_string(), }, points :
        Vec::new(), }
    ]
}

pub struct LinearModalReleaseNotes {
    key: Key,
}

component!(LinearModalReleaseNotes);
ndekoui_gpui::default_new!(LinearModalReleaseNotes);

#[allow(dead_code)]
impl LinearModalReleaseNotes {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LinearModalReleaseNotes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.035))
                    .w_full()
                    .max_w_96()
                    .rounded(theme().radius_2xl)
                    .p_3(),
            )
            .child(
                LinearModal::new()
                    .look(Look::new().sm(|look| look.grid_cols(1)))
                    .features(releases())
                    .close_label("Close release note"),
            )
    }
}
