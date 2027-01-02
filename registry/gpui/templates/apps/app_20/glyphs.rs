use ndekoui_gpui::icons::{
    BookOpenIcon, CloudIcon, CoffeeIcon, LeafIcon, MonitorIcon, MoonIcon, MotionIcon, RouteIcon,
    SmileIcon, SunIcon,
};
use ndekoui_gpui::prelude::*;

use super::model::{HabitKind, Mood};

pub struct HabitGlyph {
    key: Key,
    kind: HabitKind,
}

component!(HabitGlyph);

#[allow(dead_code)]
impl HabitGlyph {
    #[track_caller]
    pub fn new(kind: HabitKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for HabitGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        match kind {
            HabitKind::Water => CoffeeIcon::new().into_any_element(),
            HabitKind::Walk => RouteIcon::new().into_any_element(),
            HabitKind::Read => BookOpenIcon::new().into_any_element(),
            HabitKind::Stretch => MotionIcon::new().into_any_element(),
            HabitKind::Screens => MonitorIcon::new().into_any_element(),
        }
    }
}

pub struct MoodGlyph {
    key: Key,
    mood: Mood,
}

component!(MoodGlyph);

#[allow(dead_code)]
impl MoodGlyph {
    #[track_caller]
    pub fn new(mood: Mood) -> Self {
        Self {
            key: Key::here(),
            mood,
        }
    }
}

impl RenderOnce for MoodGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mood, .. } = self;

        match mood {
            Mood::Bright => SunIcon::new().into_any_element(),
            Mood::Good => SmileIcon::new().into_any_element(),
            Mood::Calm => LeafIcon::new().into_any_element(),
            Mood::Low => CloudIcon::new().into_any_element(),
            Mood::Tired => MoonIcon::new().into_any_element(),
        }
    }
}
