use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::constants::VIEW_OPTIONS;
use super::types::CalendarView;

pub struct ViewSwitcher {
    key: Key,
    views: Vec<CalendarView>,
    value: CalendarView,
    on_value_change: EventHandler<CalendarView>,
}

component!(ViewSwitcher);

#[allow(dead_code)]
impl ViewSwitcher {
    #[track_caller]
    pub fn new(views: Vec<CalendarView>, value: CalendarView) -> Self {
        Self {
            key: Key::here(),
            views,
            value,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(CalendarView) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ViewSwitcher {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            views,
            value,
            on_value_change,
            ..
        } = self;

        let change_view = move |next_view: String| {
            if let Some(next_view) = CalendarView::from_name(&next_view) {
                on_value_change.call(next_view);
            }
        };
        let options = VIEW_OPTIONS
            .iter()
            .filter(|option| views.contains(&option.view))
            .collect::<Vec<_>>();
        Tabs::new()
            .look(
                Look::new()
                    .order(9999)
                    .w_full()
                    .at_container(px(672.0), |look| look.order(0).w_auto()),
            )
            .value(value.name())
            .on_value_change(change_view)
            .child(
                TabsList::new()
                    .look(
                        Look::new()
                            .w_full()
                            .at_container(px(672.0), |look| look.w_fit()),
                    )
                    .variant(TabsListVariant::Segmented)
                    .aria_label("Calendar view")
                    .children(options.into_iter().map(|option| {
                        TabsTab::new()
                            .key(option.view.name())
                            .look(
                                Look::new()
                                    .flex_1()
                                    .px_2()
                                    .at_container(px(672.0), |look| look.flex_none().px_3()),
                            )
                            .value(option.view.name())
                            .aria_keyshortcuts(option.shortcut)
                            .child(option.label)
                    })),
            )
    }
}
