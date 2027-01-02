use ndekoui_gpui::prelude::*;

use crate::components::ui::timeline::TimelineDate;

use super::dates::{ago_label_of, stamp_label_of};

pub struct AgoTime {
    key: Key,
    at: &'static str,
    look: Look,
}

component!(AgoTime);
ndekoui_gpui::default_new!(AgoTime);

#[allow(dead_code)]
impl AgoTime {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            at: "",
            look: Look::new(),
        }
    }

    pub fn at(mut self, at: &'static str) -> Self {
        self.at = at;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AgoTime {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { at, look, .. } = self;

        let title = stamp_label_of(at);
        let label = ago_label_of(at);
        let looks = cn([Look::new().mb_0(), look]);
        TimelineDate::new().look(looks).title(title).child(label)
    }
}
