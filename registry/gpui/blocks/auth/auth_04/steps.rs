use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ChevronRightIcon, LoaderCircleIcon, MailIcon, PlusIcon, ShieldCheckIcon,
};
use ndekoui_gpui::motion::{PresenceRow, TravelGroup, use_row_presence, use_swap, use_travel};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::brand_logos::BrandLogo;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::auth_frame::{CardHead, FieldProblem};
use super::data::{
    CODE_LENGTH, EMAIL_PLACEHOLDER, PERSON_NAME, PREVIEW_CODE_LABEL, PRODUCT_NAME, PROVIDERS,
    Provider, ProviderId, WORKSPACE_NAME_MAX_LENGTH, Workspace,
};
use super::session::{AuthAction, AuthState};

const SEPARATOR_AFTER: usize = 2;

fn row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.98))
}

fn create_button_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_2p5()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .bg(theme().foreground.opacity(0.03))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const ROW_PART: &str = "row";

const FORM_PART: &str = "form";

fn busy_of(is_busy: bool) -> MorphState {
    if is_busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn members_of(count: u32) -> String {
    if count == 1 {
        return "1 member".to_string();
    }
    format!("{count} members")
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn resend_label_of(is_resent: bool) -> String {
    if is_resent {
        return "New code sent".to_string();
    }
    "Send a new code".to_string()
}

fn provider_label_of(provider: &Provider, is_connecting: bool) -> String {
    if is_connecting {
        return format!("Waiting for {}", provider.name);
    }
    format!("Continue with {}", provider.name)
}

fn create_part_of(is_creating: bool) -> &'static str {
    if is_creating {
        return FORM_PART;
    }
    ROW_PART
}

fn mark_look_of(is_large: bool) -> Look {
    if is_large {
        return Look::new().size(rems(3.5)).rounded(theme().radius_xl);
    }
    Look::new()
}

fn part_of(part: &&'static str) -> &'static str {
    part
}

struct MarkTile {
    key: Key,
    children: Vec<AnyElement>,
}

component!(MarkTile);

impl MarkTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for MarkTile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MarkTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .size_10()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_lg),
            )
            .children(children)
    }
}

struct ProviderButton {
    key: Key,
    provider: &'static Provider,
    connecting: Option<ProviderId>,
    is_locked: bool,
    on_press: EventHandler<ProviderId>,
}

component!(ProviderButton);

impl ProviderButton {
    #[track_caller]
    pub fn new(provider: &'static Provider) -> Self {
        Self {
            key: Key::here(),
            provider,
            connecting: None,
            is_locked: false,
            on_press: Callback::new(|_| {}),
        }
    }

    pub fn connecting(mut self, connecting: ProviderId) -> Self {
        self.connecting = Some(connecting);
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(ProviderId) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl RenderOnce for ProviderButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            provider,
            connecting,
            is_locked,
            on_press,
            ..
        } = self;

        let is_connecting = connecting == Some(provider.id);
        let glyph_key = is_connecting.to_string();
        let label = provider_label_of(provider, is_connecting);
        Button::new()
            .look(Look::new().w_full())
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Lg)
            .disabled(is_locked)
            .focusable_when_disabled(true)
            .on_click({
                let provider = provider.clone();
                move |_| on_press.call(provider.id)
            })
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().relative().flex().items_center().gap_2())
                    .child(Swap::new().swap_key(glyph_key).content({
                        let provider = provider.clone();
                        move || {
                            Roots::new()
                                .when(is_connecting, |parent| {
                                    parent.child(
                                        LoaderCircleIcon::new()
                                            .look(Look::new().animate(Animation::Spin)),
                                    )
                                })
                                .when(!is_connecting, |parent| {
                                    parent.child(BrandLogo::new().brand(provider.brand))
                                })
                        }
                    }))
                    .child(
                        Swap::new()
                            .swap_key(label.clone())
                            .content(move || label.clone()),
                    ),
            )
    }
}

pub struct StartStep {
    key: Key,
    state: AuthState,
    pressed: Option<&'static str>,
    on_action: EventHandler<AuthAction>,
    on_request: EventHandler<()>,
    on_provider: EventHandler<ProviderId>,
}

roots!(StartStep);

#[allow(dead_code)]
impl StartStep {
    #[track_caller]
    pub fn new(state: AuthState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_request: Callback::new(|_| {}),
            on_provider: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AuthAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_request(mut self, on_request: impl Fn(()) + 'static) -> Self {
        self.on_request = Callback::new(on_request);
        self
    }

    pub fn on_provider(mut self, on_provider: impl Fn(ProviderId) + 'static) -> Self {
        self.on_provider = Callback::new(on_provider);
        self
    }
}

impl RenderRoots for StartStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            on_action,
            on_request,
            on_provider,
            ..
        } = self;

        let is_waiting = state.connecting.is_some();
        let is_locked = is_waiting || state.is_sending;
        let has_email_error = state.email_error.is_some();
        let is_send_pressed = pressed == Some("send");
        let send_pressed_look = pressed_solid_of(is_send_pressed);
        let send_look = cn([Look::new().w_full(), send_pressed_look]);
        let send_labels = MorphLabels::new("Email me a code", "Sending code", "Code sent");
        let title = format!("Sign in to {PRODUCT_NAME}");
        let submit = move |_: FormEvent| {
            prevent_default();
            on_request.call(());
        };
        Roots::new()
            .child(
                CardHead::new()
                    .mark(
                        MarkTile::new()
                            .child(MailIcon::new().look(Look::new().size_5()))
                            .into_any_element(),
                    )
                    .title(title)
                    .child(
                        "One press with an account you already have, or a code by email. No password to remember.",
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .children(
                        PROVIDERS
                            .iter()
                            .map(|provider| {
                                ProviderButton::new(provider)
                                    .key(provider.name)
                                    .when_some(
                                        state.connecting,
                                        |parent, connecting| parent.connecting(connecting),
                                    )
                                    .is_locked(is_locked)
                                    .on_press({
                                        let on_provider = on_provider.clone();
                                        move |event| on_provider.call(event)
                                    })
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new().bg(theme().border).h(theme().hairline).flex_1(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child("or with your email")
                    .child(
                        div()
                            .look(
                                Look::new().bg(theme().border).h(theme().hairline).flex_1(),
                            )
                            .data("aria-hidden", true),
                    ),
            )
            .child(
                control::form(
                    submit,
                    div()
                        .look(Look::new().flex().flex_col().gap_4())
                        .child(
                            Field::new()
                                .look(Look::new().gap_0())
                                .invalid(has_email_error)
                                .child(
                                    FieldLabel::new()
                                        .look(Look::new().mb_1p5())
                                        .child("Work email"),
                                )
                                .child(
                                    Input::new()
                                        .r#type("email")
                                        .data("email", true)
                                        .placeholder(EMAIL_PLACEHOLDER)
                                        .readonly(is_locked)
                                        .value(state.email.clone())
                                        .on_value_change(move |value: String| {
                                            on_action.call(AuthAction::EmailTyped { value })
                                        }),
                                )
                                .child(
                                    FieldProblem::new()
                                        .when_some(
                                            state.email_error.clone(),
                                            |parent, problem| parent.problem(problem),
                                        ),
                                ),
                        )
                        .child(
                            MorphButton::new()
                                .look(send_look)
                                .r#type("submit")
                                .size(ButtonSize::Lg)
                                .state(busy_of(state.is_sending))
                                .labels(send_labels)
                                .disabled(is_waiting),
                        ),
                ),
            )
    }
}

pub struct CodeStep {
    key: Key,
    state: AuthState,
    pressed: Option<&'static str>,
    on_action: EventHandler<AuthAction>,
    on_submit: EventHandler<()>,
    on_resend: EventHandler<()>,
    on_restart: EventHandler<()>,
}

roots!(CodeStep);

#[allow(dead_code)]
impl CodeStep {
    #[track_caller]
    pub fn new(state: AuthState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
            on_resend: Callback::new(|_| {}),
            on_restart: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AuthAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_resend(mut self, on_resend: impl Fn(()) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_restart(mut self, on_restart: impl Fn(()) + 'static) -> Self {
        self.on_restart = Callback::new(on_restart);
        self
    }
}

impl RenderRoots for CodeStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            on_action,
            on_submit,
            on_resend,
            on_restart,
            ..
        } = self;

        let email = state.email.trim().to_string();
        let has_code_error = state.code_error.is_some();
        let resend_label = resend_label_of(state.is_resent);
        let is_sign_in_pressed = pressed == Some("sign-in");
        let sign_in_pressed_look = pressed_solid_of(is_sign_in_pressed);
        let sign_in_look = cn([
            Look::new()
                .w_full()
                .at_container(px(384.0), |look| look.w_auto()),
            sign_in_pressed_look,
        ]);
        let sign_in_labels = MorphLabels::new("Sign in", "Checking", "Signed in");
        let submit = {
            let on_submit = on_submit.clone();
            move |_: FormEvent| {
                prevent_default();
                on_submit.call(());
            }
        };
        Roots::new()
            .child(
                CardHead::new()
                    .mark(
                        MarkTile::new()
                            .child(ShieldCheckIcon::new().look(Look::new().size_5()))
                            .into_any_element(),
                    )
                    .title("Check your email")
                    .child("Enter the code sent to ")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(email),
                    )
                    .child(". ")
                    .child(
                        Button::new()
                            .look(Look::new().h_auto().px_0().text_size(px(13.0)))
                            .r#type("button")
                            .variant(ButtonVariant::Link)
                            .on_click(move |_| on_restart.call(()))
                            .child("Use another email"),
                    ),
            )
            .child(control::form(
                submit,
                div()
                    .look(Look::new().flex().flex_col().gap_5())
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(has_code_error)
                            .child(
                                FieldLabel::new()
                                    .look(Look::new().mb_1p5())
                                    .child(format!("{CODE_LENGTH}-digit code")),
                            )
                            .child(
                                OtpField::new()
                                    .look(
                                        Look::new()
                                            .gap_1p5()
                                            .at_container(px(448.0), |look| look.gap_2()),
                                    )
                                    .length(CODE_LENGTH)
                                    .value(state.code.clone())
                                    .autocomplete("one-time-code")
                                    .read_only(state.is_checking)
                                    .on_value_change(move |value: String| {
                                        on_action.call(AuthAction::CodeTyped { value })
                                    })
                                    .on_value_complete(move |_: String| on_submit.call(()))
                                    .children((0..CODE_LENGTH).flat_map(|index| {
                                        Roots::new()
                                            .child(
                                                OtpFieldInput::new()
                                                    .key(index)
                                                    .look(
                                                        Look::new()
                                                            .at_container(px(448.0), |look| {
                                                                look.size_11()
                                                            }),
                                                    )
                                                    .data(format!("code-slot={index}"), true)
                                                    .aria_label(slot_label_of(index)),
                                            )
                                            .when(index == SEPARATOR_AFTER, |parent| {
                                                parent.child(OtpFieldSeparator::new())
                                            })
                                    })),
                            )
                            .child(
                                FieldProblem::new()
                                    .when_some(state.code_error.clone(), |parent, problem| {
                                        parent.problem(problem)
                                    }),
                            ),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .text_color(theme().muted_foreground)
                                    .rounded(theme().radius_lg)
                                    .px_3()
                                    .py_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("This preview sends no email. The code it accepts is ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(PREVIEW_CODE_LABEL),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col_reverse()
                                    .gap_3()
                                    .at_container(px(384.0), |look| {
                                        look.flex_row().items_center().justify_between()
                                    }),
                            )
                            .child(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .self_center(),
                                    )
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(state.is_resent)
                                    .on_click(move |_| on_resend.call(()))
                                    .child(
                                        AnimatedSize::new()
                                            .r#as(AnimatedSizeAs::Span)
                                            .axis(SizeAxis::Width)
                                            .content_look(Look::new().relative().flex())
                                            .child(
                                                Swap::new()
                                                    .swap_key(resend_label.clone())
                                                    .content(move || resend_label.clone()),
                                            ),
                                    ),
                            )
                            .child(
                                MorphButton::new()
                                    .look(sign_in_look)
                                    .r#type("submit")
                                    .size(ButtonSize::Lg)
                                    .state(busy_of(state.is_checking))
                                    .labels(sign_in_labels),
                            ),
                    ),
            ))
    }
}

struct CreatePart {
    key: Key,
    part: &'static str,
    presence: PresenceRow,
    state: AuthState,
    on_action: EventHandler<AuthAction>,
    on_toggle: EventHandler<()>,
    on_create: EventHandler<()>,
}

component!(CreatePart);

impl CreatePart {
    #[track_caller]
    pub fn new(presence: PresenceRow, state: AuthState) -> Self {
        Self {
            key: Key::here(),
            part: "",
            presence,
            state,
            on_action: Callback::new(|_| {}),
            on_toggle: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn part(mut self, part: &'static str) -> Self {
        self.part = part;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AuthAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(()) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderOnce for CreatePart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            part,
            presence,
            state,
            on_action,
            on_toggle,
            on_create,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        if part == ROW_PART {
            return div()
                .look(presence.look())
                .child(
                    html::button()
                        .look(create_button_look())
                        .data("create-workspace", true)
                        .on_click(move |_| on_toggle.call(()))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.05))
                                        .flex()
                                        .size_7()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_md),
                                )
                                .child(PlusIcon::new().look(Look::new().size_4())),
                        )
                        .child("Create workspace"),
                )
                .carried(presence)
                .into_any_element();
        }
        let has_new_name_error = state.new_name_error.is_some();
        let submit = move |_: FormEvent| {
            prevent_default();
            on_create.call(());
        };
        let close_on_escape = {
            let on_toggle = on_toggle.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                on_toggle.call(());
            }
        };
        control::form(
            submit,
            html::tag()
                .look(cn([
                    Look::new()
                        .bg(theme().foreground.opacity(0.03))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .rounded(theme().radius_lg)
                        .p_3(),
                    presence.look(),
                ]))
                .on_key_down(close_on_escape)
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(has_new_name_error)
                        .child(
                            FieldLabel::new()
                                .look(Look::new().mb_1p5())
                                .child("Workspace name"),
                        )
                        .child(
                            Input::new()
                                .data("new-workspace", true)
                                .placeholder("Your team or company")
                                .maxlength(WORKSPACE_NAME_MAX_LENGTH)
                                .value(state.new_name.clone())
                                .on_value_change(move |value: String| {
                                    on_action.call(AuthAction::NewNameTyped { value })
                                }),
                        )
                        .child(
                            FieldProblem::new()
                                .when_some(state.new_name_error.clone(), |parent, problem| {
                                    parent.problem(problem)
                                }),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_2())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_toggle.call(()))
                                .child("Cancel"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .child("Create and open"),
                        ),
                )
                .carried(presence),
        )
        .into_any_element()
    }
}

struct CreateRow {
    key: Key,
    state: AuthState,
    on_action: EventHandler<AuthAction>,
    on_toggle: EventHandler<()>,
    on_create: EventHandler<()>,
}

roots!(CreateRow);

impl CreateRow {
    #[track_caller]
    pub fn new(state: AuthState) -> Self {
        Self {
            key: Key::here(),
            state,
            on_action: Callback::new(|_| {}),
            on_toggle: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
        }
    }

    pub fn on_action(mut self, on_action: impl Fn(AuthAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(()) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }
}

impl RenderRoots for CreateRow {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            state,
            on_action,
            on_toggle,
            on_create,
            ..
        } = self;

        let shown = create_part_of(state.is_creating);
        let parts = use_swap(window, cx, &shown, part_of);
        let rows = parts.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            CreatePart::new(row.presence, state.clone())
                .key(row.key)
                .part(row.key)
                .on_action({
                    let on_action = on_action.clone();
                    move |event| on_action.call(event)
                })
                .on_toggle({
                    let on_toggle = on_toggle.clone();
                    move |event| on_toggle.call(event)
                })
                .on_create({
                    let on_create = on_create.clone();
                    move |event| on_create.call(event)
                })
        }))
    }
}

struct WorkspaceMark {
    key: Key,
    workspace: Workspace,
    marks: TravelGroup,
    is_large: bool,
}

component!(WorkspaceMark);

impl WorkspaceMark {
    #[track_caller]
    pub fn new(workspace: Workspace, marks: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            workspace,
            marks,
            is_large: false,
        }
    }

    pub fn is_large(mut self, is_large: bool) -> Self {
        self.is_large = is_large;
        self
    }
}

impl RenderOnce for WorkspaceMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workspace,
            marks,
            is_large,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let group = marks.part(&workspace.id);
        let travel = use_travel(window, cx, group, spring_of(should_reduce_motion()));
        let mark_look = mark_look_of(is_large);
        div()
            .look(Look::new().flex().flex_shrink_0())
            .child(
                CompanyMark::new()
                    .look(mark_look)
                    .seed(workspace.name.clone())
                    .size(CompanyMarkSize::Lg),
            )
            .carried(travel)
    }
}

struct WorkspaceRow {
    key: Key,
    workspace: Workspace,
    pressed: Option<&'static str>,
    marks: TravelGroup,
    on_pick: EventHandler<String>,
}

component!(WorkspaceRow);

impl WorkspaceRow {
    #[track_caller]
    pub fn new(workspace: Workspace, marks: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            workspace,
            pressed: None,
            marks,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for WorkspaceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workspace,
            pressed,
            marks,
            on_pick,
            ..
        } = self;

        let press_key = format!("workspace-{}", workspace.id);
        let is_pressed = pressed == Some(press_key.as_str());
        let pressed_look = pressed_quiet_of(is_pressed);
        let own_row_look = cn([row_look(), pressed_look]);
        let picked_id = workspace.id.clone();
        let members = members_of(workspace.members);
        div().child(
            html::button()
                .look(own_row_look)
                .on_click(move |_| on_pick.call(picked_id.clone()))
                .child(WorkspaceMark::new(workspace.clone(), marks))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(workspace.name.clone()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(members),
                        ),
                )
                .child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                ),
        )
    }
}

pub struct WorkspaceStep {
    key: Key,
    state: AuthState,
    pressed: Option<&'static str>,
    marks: TravelGroup,
    on_action: EventHandler<AuthAction>,
    on_pick: EventHandler<String>,
    on_toggle_create: EventHandler<()>,
    on_create: EventHandler<()>,
    on_restart: EventHandler<()>,
}

roots!(WorkspaceStep);

#[allow(dead_code)]
impl WorkspaceStep {
    #[track_caller]
    pub fn new(state: AuthState, marks: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            marks,
            on_action: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
            on_toggle_create: Callback::new(|_| {}),
            on_create: Callback::new(|_| {}),
            on_restart: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(AuthAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_toggle_create(mut self, on_toggle_create: impl Fn(()) + 'static) -> Self {
        self.on_toggle_create = Callback::new(on_toggle_create);
        self
    }

    pub fn on_create(mut self, on_create: impl Fn(()) + 'static) -> Self {
        self.on_create = Callback::new(on_create);
        self
    }

    pub fn on_restart(mut self, on_restart: impl Fn(()) + 'static) -> Self {
        self.on_restart = Callback::new(on_restart);
        self
    }
}

impl RenderRoots for WorkspaceStep {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            marks,
            on_action,
            on_pick,
            on_toggle_create,
            on_create,
            on_restart,
            ..
        } = self;

        Roots::new()
            .child(
                CardHead::new()
                    .mark(
                        Avatar::new()
                            .look(Look::new().size_10())
                            .seed(PERSON_NAME)
                            .into_any_element(),
                    )
                    .title("Pick a workspace")
                    .child("Signed in as ")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(state.account.clone()),
                    )
                    .child(". ")
                    .child(
                        Button::new()
                            .look(Look::new().h_auto().px_0().text_size(px(13.0)))
                            .r#type("button")
                            .variant(ButtonVariant::Link)
                            .on_click(move |_| on_restart.call(()))
                            .child("Not you?"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .role(Role::List)
                            .aria_label("Your workspaces")
                            .children(state.workspaces.iter().map(|workspace| {
                                WorkspaceRow::new(workspace.clone(), marks)
                                    .key(workspace.id.clone())
                                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                                    .on_pick({
                                        let on_pick = on_pick.clone();
                                        move |event| on_pick.call(event)
                                    })
                            })),
                    )
                    .children(
                        CreateRow::new(state.clone())
                            .on_action(move |event| on_action.call(event))
                            .on_toggle(move |event| on_toggle_create.call(event))
                            .on_create(move |event| on_create.call(event))
                            .roots(window, cx),
                    ),
            )
    }
}

pub struct OpeningStep {
    key: Key,
    workspace: Workspace,
    marks: TravelGroup,
}

component!(OpeningStep);

#[allow(dead_code)]
impl OpeningStep {
    #[track_caller]
    pub fn new(workspace: Workspace, marks: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            workspace,
            marks,
        }
    }
}

impl RenderOnce for OpeningStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workspace, marks, ..
        } = self;

        let title = format!("Opening {}", workspace.name);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .py_4()
                    .text_center(),
            )
            .child(WorkspaceMark::new(workspace, marks).is_large(true))
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_1p5())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .data("step-heading", true)
                            .tabindex(-1)
                            .child(
                                LoaderCircleIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_5()
                                        .flex_shrink_0()
                                        .animate(Animation::Spin),
                                ),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Loading its projects and timesheets"),
                    ),
            )
    }
}

pub struct DoneStep {
    key: Key,
    workspace: Workspace,
    account: String,
    marks: TravelGroup,
    on_switch: EventHandler<()>,
    on_restart: EventHandler<()>,
}

component!(DoneStep);

#[allow(dead_code)]
impl DoneStep {
    #[track_caller]
    pub fn new(workspace: Workspace, marks: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            workspace,
            account: String::new(),
            marks,
            on_switch: Callback::new(|_| {}),
            on_restart: Callback::new(|_| {}),
        }
    }

    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = account.into();
        self
    }

    pub fn on_switch(mut self, on_switch: impl Fn(()) + 'static) -> Self {
        self.on_switch = Callback::new(on_switch);
        self
    }

    pub fn on_restart(mut self, on_restart: impl Fn(()) + 'static) -> Self {
        self.on_restart = Callback::new(on_restart);
        self
    }
}

impl RenderOnce for DoneStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workspace,
            account,
            marks,
            on_switch,
            on_restart,
            ..
        } = self;

        let title = format!("You are in {}", workspace.name);
        let members = members_of(workspace.members);
        let members_line = format!("{members}. Signed in as ");
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_5()
                    .py_2()
                    .text_center(),
            )
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .child(WorkspaceMark::new(workspace, marks).is_large(true))
                    .child(
                        StatusOrb::new()
                            .look(Look::new().absolute().right_neg_2p5().bottom_neg_2p5())
                            .tone(StatusOrbTone::Success)
                            .size(StatusOrbSize::Sm),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_1p5())
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .data("step-heading", true)
                            .tabindex(-1)
                            .child(title),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(members_line)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(account),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().justify_center().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_switch.call(()))
                            .child("Switch workspace"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_restart.call(()))
                            .child("Sign out"),
                    ),
            )
    }
}
