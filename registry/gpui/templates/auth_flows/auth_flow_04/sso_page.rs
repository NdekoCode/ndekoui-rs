use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{GlobeIcon, LogInIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::button::Button;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::switch::Switch;

use super::console::Console;
use super::data::{Ask, Section, WORK_MS, address_problem_of, has_verified};
use super::panel::{Panel, PanelRow, RowMark, RowPanel};
use super::parts::{PreviewNote, TextField, focus_problem, use_delay};

fn switch_line_of(is_on: bool, is_tested: bool) -> &'static str {
    if is_on {
        return "Members with a verified domain go through your provider.";
    }
    if is_tested {
        return "The connection works. You can turn it on.";
    }
    "Test the connection first."
}

pub struct SsoPage {
    key: Key,
    console: Console,
}

roots!(SsoPage);

#[allow(dead_code)]
impl SsoPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for SsoPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { console, .. } = self;

        let address = console.sso_address;
        let error = use_signal(window, cx, || None::<String>);
        let is_testing = use_signal(window, cx, || false);
        let is_on = console.is_sso_on.cloned();
        let has_address = !address.read().is_empty();
        let is_same = *address.read() == *console.sso_tested.read();
        let is_tested = has_address && is_same;

        use_delay(window, cx, is_testing, WORK_MS, {
            let console = console.clone();
            let is_testing = is_testing.clone();
            move || {
                is_testing.set(false);
                console.finish_sso_test();
            }
        });

        let test = {
            let address = address.clone();
            let error = error.clone();
            let is_testing = is_testing.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_busy = *is_testing.peek();
                if is_busy {
                    return;
                }
                let problem = address_problem_of(&address.peek());
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_testing.set(true);
            }
        };

        let change = {
            let console = console.clone();
            move |next: bool| {
                if next {
                    console.set_sso(true);
                    return;
                }
                console.ask_about(Ask::SingleSignOnOff);
            }
        };

        let can_use = has_verified(&console.domains.read());
        if !can_use {
            return Roots::new().child(
                EmptyState::new()
                    .title("Verify a domain first")
                    .description("Single sign-on needs to know which addresses belong to you.")
                    .icon(GlobeIcon::new().into_any_element())
                    .child(
                        Button::new()
                            .on_click(move |_| console.go_to(Section::Domains))
                            .child("Go to domains"),
                    ),
            );
        }

        Roots::new()
            .child(
                Panel::new()
                    .child(
                        control::form(
                            test,
                            div()
                                .look(Look::new().flex().flex_col().gap_4())
                                .child(
                                    TextField::new(address, error)
                                        .label("Sign-in address of your provider")
                                        .kind("url")
                                        .placeholder("https://login.company.example")
                                        .read_only(is_testing() || is_on),
                                )
                                .child(
                                    PreviewNote::new()
                                        .text(
                                            "Any address that starts with https:// passes the test in this preview.",
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().justify_end())
                                        .child(
                                            SubmitButton::new()
                                                .look(Look::new().w_auto())
                                                .label("Test the connection")
                                                .working_label("Testing")
                                                .is_working(is_testing())
                                                .disabled(is_on),
                                        ),
                                ),
                        ),
                    ),
            )
            .child(
                RowPanel::new()
                    .label("Single sign-on state")
                    .child(
                        PanelRow::new()
                            .lead(
                                RowMark::new()
                                    .child(LogInIcon::new().look(Look::new().size_4()))
                                    .into_any_element(),
                            )
                            .title("Single sign-on")
                            .line(switch_line_of(is_on, is_tested))
                            .child(
                                Switch::new()
                                    .aria_label("Single sign-on")
                                    .checked(is_on)
                                    .disabled(!is_on && !is_tested)
                                    .on_checked_change(change),
                            ),
                    ),
            )
    }
}
