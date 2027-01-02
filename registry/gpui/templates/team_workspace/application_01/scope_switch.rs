use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::task_model::{SCOPES, Scope, ScopeCounts, scope_id_of};

fn count_value_of(counts: ScopeCounts, scope: Scope) -> f64 {
    let count = counts.of(scope);
    count as f64
}

pub struct ScopeSwitch {
    key: Key,
    scope: Scope,
    counts: ScopeCounts,
    on_change: EventHandler<Scope>,
}

component!(ScopeSwitch);

#[allow(dead_code)]
impl ScopeSwitch {
    #[track_caller]
    pub fn new(scope: Scope, counts: ScopeCounts) -> Self {
        Self {
            key: Key::here(),
            scope,
            counts,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Scope) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for ScopeSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            scope,
            counts,
            on_change,
            ..
        } = self;

        let change = move |value: String| {
            let picked = scope_id_of(&value);
            if let Some(picked) = picked {
                on_change.call(picked);
            }
        };
        Tabs::new()
            .value(scope.value())
            .on_value_change(change)
            .child(
                TabsList::new()
                    .variant(TabsListVariant::Segmented)
                    .aria_label("Which tasks to show")
                    .children(SCOPES.into_iter().map(|option| {
                        TabsTab::new()
                            .key(option.id.value())
                            .value(option.id.value())
                            .child(option.label)
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .value(count_value_of(counts, option.id)),
                            )
                    })),
            )
    }
}
