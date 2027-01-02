use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive,
};

use crate::components::ui::avatar::Avatar;

use super::data::{STORIES, Story};

fn tab_look() -> Look {
    Look::new()
        .group("tab")
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_1()
        .pt_1()
        .pb_0p5()
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn name_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hidden()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("tab", |look| look.text_color(theme().foreground))
        .group_data("tab", "active", |look| look.text_color(theme().foreground))
        .at_container(px(576.0), |look| look.block())
}

fn fill_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Progress {
    Past,
    Current,
    Ahead,
}

fn progress_of(index: usize, active_index: usize) -> Progress {
    if index == active_index {
        return Progress::Current;
    }
    if index < active_index {
        return Progress::Past;
    }
    Progress::Ahead
}

fn fill_look_of(progress: Progress) -> Look {
    match progress {
        Progress::Past => Look::new().scale_x(1.0).bg(theme().foreground.opacity(0.3)),
        Progress::Current => Look::new().scale_x(1.0).bg(theme().primary),
        Progress::Ahead => Look::new().scale_x(0.0).bg(theme().foreground.opacity(0.3)),
    }
}

fn is_story_id(value: &str) -> bool {
    STORIES.iter().any(|story| story.id == value)
}

fn index_of(story_id: &str) -> usize {
    let found = STORIES.iter().position(|story| story.id == story_id);
    found.unwrap_or_default()
}

fn tab_label_of(story: &Story) -> String {
    let person = &story.person;
    format!("{}, {}", person.name, person.company)
}

fn bar_look_of(index: usize, active_index: usize) -> Look {
    let progress = progress_of(index, active_index);
    let look = fill_look_of(progress);
    cn([fill_look(), look])
}

#[allow(dead_code)]
pub struct PersonTabs {
    key: Key,
    active_id: &'static str,
    tab_id_base: String,
    panel_id: String,
    on_pick: EventHandler<String>,
    look: Option<Look>,
}

component!(PersonTabs);
ndekoui_gpui::default_new!(PersonTabs);

#[allow(dead_code)]
impl PersonTabs {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_id: "",
            tab_id_base: String::new(),
            panel_id: String::new(),
            on_pick: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn tab_id_base(mut self, tab_id_base: impl Into<String>) -> Self {
        self.tab_id_base = tab_id_base.into();
        self
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PersonTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            active_id,
            tab_id_base,
            on_pick,
            look,
            ..
        } = self;

        let active_index = index_of(active_id);
        let pick_tab = move |value: String| {
            if is_story_id(&value) {
                on_pick.call(value);
            }
        };
        TabsPrimitive::new()
            .look(look.unwrap_or_default())
            .value(active_id)
            .on_value_change(pick_tab)
            .child(
                TabsListPrimitive::new()
                    .look(Look::new().grid().grid_cols(4).gap_2())
                    .activate_on_focus(true)
                    .aria_label("Choose a customer")
                    .children(STORIES.iter().enumerate().map(|(index, story)| {
                        TabsTabPrimitive::new()
                            .key(story.id)
                            .look(tab_look())
                            .value(story.id)
                            .id(tab_id_of(&tab_id_base, story.id))
                            .aria_label(tab_label_of(story))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_2())
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_6())
                                            .seed(story.person.name),
                                    )
                                    .child(div().look(name_look()).child(story.person.name)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.1))
                                            .relative()
                                            .h_0p5()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .child(div().look(bar_look_of(index, active_index))),
                            )
                    })),
            )
    }
}

pub fn tab_id_of(base: &str, story_id: &str) -> String {
    format!("{base}-tab-{story_id}")
}
