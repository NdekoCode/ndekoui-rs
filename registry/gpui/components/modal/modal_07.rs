use std::borrow::Cow;

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{BlocksIcon, PlusIcon, RefreshCwIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::copy_button::CopyButton;
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of};
use super::parts::people::WORKSPACE_NAME;
use super::parts::role_select::{RoleSelect, TEAM_ROLES};
use super::parts::swap::Swap;

const CODES: [[&str; 3]; 3] = [
    ["LAT", "7Q4M", "92K"],
    ["LAT", "P5ZR", "W8C"],
    ["LAT", "K2VF", "Y4D"],
];

const INITIAL_DOMAINS: [&str; 2] = ["lattice.example", "northfield.example"];

const FIRST_ROLE: &str = "member";

const NEW_CODE_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("New code"),
    working: Cow::Borrowed("Making a code"),
    done: Cow::Borrowed("New code ready"),
};

const CHIP_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

fn code_part_look() -> Look {
    Look::new()
        .keycap_3d()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .font_family(MONO)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn domain_list_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_wrap()
        .items_start()
        .gap_1p5()
        .pt_1()
}

fn domain_badge_look() -> Look {
    Look::new()
        .h_7()
        .gap_1()
        .pr_0p5()
        .pl_2()
        .text_size(px(13.0))
}

fn domain_remove_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.1)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn add_domain_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.25))
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .border_dashed()
        .px_2()
        .text_size(px(13.0))
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.03))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn domain_input_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.25))
        .h_7()
        .w_40()
        .rounded(theme().radius_md)
        .border_dashed()
        .bg(transparent_black())
        .px_2()
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .md(|look| look.text_size(px(13.0)))
}

fn domain_input_error_look() -> Look {
    Look::new().border_color(theme().destructive.opacity(0.6))
}

fn gem_plate_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_9()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn domain_line_of(is_on: bool, count: usize) -> &'static str {
    if !is_on {
        return "Only people you invite can join";
    }
    if count == 0 {
        return "Add a domain so people can join with their work e-mail";
    }
    if count == 1 {
        return "People with an address at this domain join without an invitation";
    }
    "People with an address at these domains join without an invitation"
}

fn normalize_domain(value: &str) -> String {
    let trimmed = value.trim();
    let lowered = trimmed.to_lowercase();
    let without_at = lowered.strip_prefix('@');
    let Some(without_at) = without_at else {
        return lowered;
    };
    without_at.to_string()
}

fn is_domain_label(label: &str) -> bool {
    let is_empty = label.is_empty();
    let mut characters = label.chars();
    let is_allowed = characters.all(|character| {
        let is_lower = character.is_ascii_lowercase();
        let is_digit = character.is_ascii_digit();
        is_lower || is_digit || character == '-'
    });
    !is_empty && is_allowed
}

fn is_domain(value: &str) -> bool {
    let labels: Vec<&str> = value.split('.').collect();
    let has_two = labels.len() >= 2;
    let all_valid = labels.iter().all(|label| is_domain_label(label));
    has_two && all_valid
}

fn domain_problem_of(domain: &str, taken: &[String]) -> Option<String> {
    if !is_domain(domain) {
        return Some(format!("{domain} is not a domain like company.com"));
    }
    let is_taken = taken.iter().any(|item| item == domain);
    if is_taken {
        return Some(format!("{domain} is already on the list"));
    }
    None
}

fn first_domains() -> Vec<String> {
    let domains = INITIAL_DOMAINS.iter().map(|domain| domain.to_string());
    domains.collect()
}

fn code_text_of(code_index: usize) -> String {
    let code = CODES[code_index];
    code.join("-")
}

fn next_code_of(previous: usize) -> usize {
    let next = previous + 1;
    next % CODES.len()
}

fn input_look_of(has_error: bool) -> Look {
    if has_error {
        return cn([domain_input_look(), domain_input_error_look()]);
    }
    domain_input_look()
}

fn domain_label_of(domain: &str) -> String {
    format!("@{domain}")
}

fn remove_label_of(domain: &str) -> String {
    format!("Remove {domain}")
}

fn access_line() -> String {
    format!("Choose how people join {WORKSPACE_NAME} without an invitation")
}

#[allow(dead_code)]
struct SectionTitle {
    key: Key,
    id: Option<String>,
    children: Vec<AnyElement>,
}

component!(SectionTitle);

#[allow(dead_code)]
impl SectionTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: None,
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl ParentElement for SectionTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SectionTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        div()
            .look(
                Look::new()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .children(children)
    }
}

struct JoinCode {
    key: Key,
}

component!(JoinCode);

impl JoinCode {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for JoinCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let code_index = use_signal(window, cx, || 0_usize);
        let action = use_timed_action(window, cx);
        let code = CODES[code_index()];
        let code_text = code_text_of(code_index());
        let commit_new_code = move || {
            let next = next_code_of(*code_index.peek());
            code_index.set(next);
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(SectionTitle::new().child("Join with a code"))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Swap::new()
                            .look(Look::new().gap_1())
                            .swap_key(code_text.clone())
                            .kind(SwapKind::Label)
                            .content(move || {
                                Roots::new().children(
                                    code.clone().into_iter().map(|part| {
                                        div().id(part).look(code_part_look()).child(part)
                                    }),
                                )
                            }),
                    )
                    .child(
                        CopyButton::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .text(code_text)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Copy the join code")
                            .announcement("Join code copied"),
                    )
                    .child(
                        ActionButton::new(action.state(), NEW_CODE_LABELS)
                            .look(Look::new().text_color(theme().muted_foreground).ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| action.run(commit_new_code))
                            .idle_icon(|| RefreshCwIcon::new().into_any_element()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        "People type it in the app after they sign up. A new code ends the old one",
                    ),
            )
    }
}

struct DomainChip {
    key: Key,
    domain: String,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(DomainChip);

impl DomainChip {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            domain: String::new(),
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = domain.into();
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for DomainChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            domain,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let shown = domain_label_of(&domain);
        let remove_label = remove_label_of(&domain);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Badge::new()
                    .look(domain_badge_look())
                    .variant(BadgeVariant::Secondary)
                    .child(shown)
                    .child(
                        html::button()
                            .look(domain_remove_look())
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(domain.clone()))
                            .child(XIcon::new().look(Look::new().size_3())),
                    ),
            )
            .carried(presence)
    }
}

struct DomainSlot {
    key: Key,
    taken_domains: Vec<String>,
    on_add: EventHandler<String>,
}

component!(DomainSlot);

impl DomainSlot {
    #[track_caller]
    pub fn new(taken_domains: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            taken_domains,
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn on_add(mut self, on_add: impl Fn(String) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for DomainSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            taken_domains,
            on_add,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let shown_error = error();
        let has_error = shown_error.is_some();
        let error_message = shown_error.unwrap_or_default();
        let typed = draft();
        let close = {
            let draft = draft.clone();
            let error = error.clone();
            let is_open = is_open.clone();
            move || {
                is_open.set(false);
                draft.set(String::new());
                error.set(None);
            }
        };
        let commit = {
            let close = close.clone();
            let draft = draft.clone();
            let error = error.clone();
            move |taken: &[String]| {
                let domain = normalize_domain(&draft.peek());
                if domain.is_empty() {
                    close();
                    return;
                }
                let problem = domain_problem_of(&domain, taken);
                if let Some(problem) = problem {
                    error.set(Some(problem));
                    return;
                }
                on_add.call(domain);
                draft.set(String::new());
            }
        };
        let taken_on_key = taken_domains.clone();
        let handle_key_down = {
            let commit = commit.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Enter {
                    prevent_default();
                    commit(&taken_on_key);
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    close();
                }
            }
        };
        let taken_on_blur = taken_domains.clone();
        let blur = move |_: ()| commit(&taken_on_blur);
        let focus_on_mount = move |event: FocusHandle| {
            spawn(async move {
                control::focus(&event);
            });
        };
        if !is_open() {
            return div()
                .look(Look::new().flex())
                .child(
                    html::button()
                        .look(add_domain_look())
                        .on_click(move |_| is_open.set(true))
                        .child(PlusIcon::new().look(Look::new().size_3p5()))
                        .child("Add domain"),
                )
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                html::input()
                    .look(input_look_of(has_error))
                    .on_mounted(focus_on_mount)
                    .r#type("text")
                    .aria_label("Domain to allow")
                    .aria_invalid(has_error)
                    .placeholder("company.com")
                    .value(typed)
                    .on_input(move |event: FormEvent| {
                        draft.set(event.value());
                        error.set(None);
                    })
                    .on_key_down(handle_key_down)
                    .on_blur(blur),
            )
            .when(has_error, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(error_message),
                )
            })
            .into_any_element()
    }
}

struct DomainList {
    key: Key,
    domains: Signal<Vec<String>>,
}

component!(DomainList);

impl DomainList {
    #[track_caller]
    pub fn new(domains: Signal<Vec<String>>) -> Self {
        Self {
            key: Key::here(),
            domains,
        }
    }
}

impl RenderOnce for DomainList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { domains, .. } = self;

        let domains = domains;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let variants = chip_variants_of(reduces_motion);
        let listed = domains();
        let slide = use_layout_slide(window, cx);
        let layout = listed.join(",");
        slide.follow(&layout, &CHIP_SLIDE, reduces_motion);
        let chips = use_presence_list(window, cx, &listed, String::clone, PresenceMode::PopLayout);
        let rows = chips.rows();
        div()
            .look(domain_list_look())
            .role(Role::List)
            .aria_label("Allowed domains")
            .children(rows.into_iter().map(|row| {
                DomainChip::new(row.presence, variants)
                    .key(row.key.to_string())
                    .domain(row.item.clone())
                    .on_remove({
                        let domains = domains.clone();
                        move |domain: String| domains.write().retain(|item| *item != domain)
                    })
            }))
            .child(
                DomainSlot::new(listed.clone())
                    .on_add(move |domain: String| domains.write().push(domain)),
            )
    }
}

struct DomainJoin {
    key: Key,
}

component!(DomainJoin);

impl DomainJoin {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DomainJoin {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_on = use_signal(window, cx, || true);
        let domains = use_signal(window, cx, first_domains);
        let switch_id = use_id(window, cx);
        let switched_on = is_on();
        let count = domains.read().len();
        let line = domain_line_of(switched_on, count);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .r#for(switch_id.clone())
                                    .child("Join with a work e-mail"),
                            )
                            .child(
                                Swap::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .swap_key(line.to_string())
                                    .kind(SwapKind::Label)
                                    .content_look(
                                        Look::new().max_w_full().min_w_0().whitespace_normal(),
                                    )
                                    .content(move || line),
                            ),
                    )
                    .child(
                        Switch::new()
                            .id(switch_id)
                            .checked(switched_on)
                            .on_checked_change(move |next: bool| is_on.set(next)),
                    ),
            )
            .child(
                AnimatedSize::new()
                    .when(switched_on, |parent| parent.child(DomainList::new(domains))),
            )
    }
}

struct WorkspaceAccess {
    key: Key,
}

roots!(WorkspaceAccess);

impl WorkspaceAccess {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for WorkspaceAccess {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let role = use_signal(window, cx, || FIRST_ROLE);
        let role_label_id = use_id(window, cx);
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().pr_8())
                    .child(
                        div().look(gem_plate_look()).child(
                            BlocksIcon::new()
                                .look(Look::new().size_4())
                                .stroke_width(2.25),
                        ),
                    )
                    .child(
                        ModalHeader::new()
                            .look(Look::new().pr_0())
                            .child(ModalTitle::new().child("Workspace access"))
                            .child(ModalDescription::new().child(access_line())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_6().pt_1())
                    .child(JoinCode::new())
                    .child(DomainJoin::new())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_4())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        SectionTitle::new()
                                            .id(role_label_id)
                                            .child("Role of people who join"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("You can change it for each person later"),
                                    ),
                            )
                            .child(
                                RoleSelect::new(TEAM_ROLES)
                                    .look(Look::new().text_color(theme().foreground))
                                    .label("Role of people who join")
                                    .value(role())
                                    .on_value_change(move |next: &'static str| role.set(next)),
                            ),
                    ),
            )
            .child(ModalFooter::new().child(ModalCloseButton::new().child("Done")))
    }
}

fn workspace_access(_: ()) -> AnyElement {
    WorkspaceAccess::new().into_any_element()
}

pub struct Modal07 {
    key: Key,
}

component!(Modal07);
ndekoui_gpui::default_new!(Modal07);

#[allow(dead_code)]
impl Modal07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(workspace_access)
            .trigger_label("Open the workspace access dialog")
            .size(ModalSize::Md)
    }
}
