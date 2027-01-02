use gpui::FocusHandle;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, ChevronsUpDownIcon, PlusIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, html, toast};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    WorkspaceFace, count_text, switch_chevron_look, switch_trigger_look,
};

const FIRST_WORKSPACES: [&str; 3] = ["Halden", "Harbor Freight Co", "Side projects"];

const WORK_MS: u64 = 900;

const MAX_LETTERS: usize = 30;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn form_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_3()
        .p_2()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.translate_x(rems(0.5)).opacity(0.0))
}

fn problem_of(name: &str, workspaces: &[String]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Give the workspace a name".to_string());
    }
    if trimmed.chars().count() > MAX_LETTERS {
        return Some("Use 30 letters or fewer".to_string());
    }
    let wanted = trimmed.to_lowercase();
    let is_taken = workspaces.iter().any(|name| name.to_lowercase() == wanted);
    if is_taken {
        return Some("You already have a workspace with this name".to_string());
    }
    None
}

async fn focus_field(event: FocusHandle) {
    control::focus(&event);
}

struct CreateForm {
    key: Key,
    workspaces: Vec<String>,
    on_create: EventHandler<String>,
    on_cancel: EventHandler<()>,
}

component!(CreateForm);

impl CreateForm {
    #[track_caller]
    pub fn new(workspaces: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            workspaces,
            on_create: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn on_create(mut self, on_create: impl Fn(String) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for CreateForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workspaces,
            on_create,
            on_cancel,
            ..
        } = self;

        let name = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let is_working = use_signal(window, cx, || false);
        use_cleanup_effect(window, cx, {
            let is_working = is_working.clone();
            let name = name.clone();
            move || {
                if !is_working() {
                    return;
                }
                let finish = {
                    let name = name.clone();
                    let on_create = on_create.clone();
                    move || {
                        let created = name.peek().trim().to_string();
                        on_create.call(created);
                    }
                };
                let timer = start_timeout(finish, WORK_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let submit = {
            let error = error.clone();
            let is_working = is_working.clone();
            let name = name.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_working() {
                    return;
                }
                let problem = problem_of(&name.peek(), &workspaces);
                let is_ready = problem.is_none();
                error.set(problem);
                is_working.set(is_ready);
            }
        };
        control::form(
            submit,
            div()
                .look(form_look())
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(error.read().is_some())
                        .child(
                            FieldLabel::new()
                                .look(Look::new().mb_1p5())
                                .child("Name of the workspace"),
                        )
                        .child(
                            Input::new()
                                .placeholder("Autumn fair")
                                .disabled(is_working())
                                .value(name())
                                .on_value_change({
                                    let error = error.clone();
                                    move |text: String| {
                                        name.set(text);
                                        error.set(None);
                                    }
                                })
                                .on_mounted(move |event: FocusHandle| {
                                    spawn(focus_field(event));
                                }),
                        )
                        .child(ErrorPresence::new().error(error())),
                )
                .child(
                    div()
                        .look(Look::new().grid().grid_cols(2).gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .disabled(is_working())
                                .on_click(move |_| on_cancel.call(()))
                                .child("Back"),
                        )
                        .child(
                            SubmitButton::new()
                                .label("Create")
                                .working_label("Creating")
                                .is_working(is_working()),
                        ),
                ),
        )
    }
}

pub struct WorkspaceSwitcher05 {
    key: Key,
}

component!(WorkspaceSwitcher05);
ndekoui_gpui::default_new!(WorkspaceSwitcher05);

#[allow(dead_code)]
impl WorkspaceSwitcher05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let workspaces = use_signal(window, cx, || FIRST_WORKSPACES.map(String::from).to_vec());
        let chosen = use_signal(window, cx, || FIRST_WORKSPACES[0].to_string());
        let is_open = use_signal(window, cx, || false);
        let is_creating = use_signal(window, cx, || false);
        let hint = count_text(workspaces.read().len() as u32, "workspace", "workspaces");
        let follow_open = {
            let is_creating = is_creating.clone();
            let is_open = is_open.clone();
            move |(next, _): (bool, OpenChangeReason)| {
                is_open.set(next);
                if next {
                    is_creating.set(false);
                }
            }
        };
        let create = {
            let chosen = chosen.clone();
            let is_creating = is_creating.clone();
            let is_open = is_open.clone();
            let workspaces = workspaces.clone();
            move |name: String| {
                workspaces.write().push(name.clone());
                chosen.set(name);
                is_creating.set(false);
                is_open.set(false);
                toast::success("Workspace created", ToastOptions::new());
            }
        };
        div().look(Look::new().w_full().max_w_72()).child(
            Popover::new()
                .open(is_open())
                .on_open_change(follow_open)
                .child(
                    PopoverTrigger::new()
                        .look(switch_trigger_look())
                        .child(WorkspaceFace::new().name(chosen()).hint(hint))
                        .child(ChevronsUpDownIcon::new().look(switch_chevron_look())),
                )
                .child(
                    PopoverContent::new()
                        .look(Look::new().w_72().p_1())
                        .align(Align::Start)
                        .child(AnimatedSize::new().axis(SizeAxis::Height).map(|parent| {
                            if is_creating() {
                                return parent.child(
                                    CreateForm::new(workspaces())
                                        .on_create(create)
                                        .on_cancel(move |()| is_creating.set(false)),
                                );
                            }
                            parent.child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_px())
                                    .children(workspaces().into_iter().map(|name| {
                                        html::button()
                                            .key(name.clone())
                                            .look(row_look())
                                            .aria_pressed(chosen() == name)
                                            .on_click({
                                                let name = name.clone();
                                                {
                                                    let chosen = chosen.clone();
                                                    let is_open = is_open.clone();
                                                    move |_| {
                                                        chosen.set(name.clone());
                                                        is_open.set(false);
                                                    }
                                                }
                                            })
                                            .child(
                                                CompanyMark::new()
                                                    .look(
                                                        Look::new()
                                                            .size_5()
                                                            .rounded(theme().radius_sm),
                                                    )
                                                    .seed(name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(name.clone()),
                                            )
                                            .when(chosen() == name, |parent| {
                                                parent.child(CheckIcon::new())
                                            })
                                    }))
                                    .child(
                                        html::button()
                                            .look(row_look())
                                            .on_click(move |_| is_creating.set(true))
                                            .child(
                                                PlusIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .mx_0p5(),
                                                ),
                                            )
                                            .child("New workspace"),
                                    ),
                            )
                        })),
                ),
        )
    }
}
