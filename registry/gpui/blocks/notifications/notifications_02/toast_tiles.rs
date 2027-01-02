use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ArchiveIcon, DownloadIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::text_pattern::is_email_shaped;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::toast::{PromiseToasts, ToastAction, ToastContent, ToastOptions, ToastResult};
use ndekoui_gpui::{control, toast};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

use super::data::{
    ARCHIVABLE_TASK, ESTIMATE_VALUE, EXPORT_DURATION_MS, INVITE_EMAIL, REPORT_NAME,
    REPORT_RECIPIENT, TEAM_NAME,
};
use super::motion_parts::{MorphText, Swap, fade_presence, height_presence_of};

const INVALID_HINT: &str = "Enter an email address such as name@example.com";

struct Tile {
    key: Key,
    title: &'static str,
    line: &'static str,
    children: Vec<AnyElement>,
}

component!(Tile);

impl Tile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }
}

impl ParentElement for Tile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_0p5()
                                    .text_size(px(13.0)),
                            )
                            .child(line),
                    ),
            )
            .child(div().look(Look::new().mt_auto()).children(children))
    }
}

pub struct InviteTile {
    key: Key,
}

component!(InviteTile);
ndekoui_gpui::default_new!(InviteTile);

#[allow(dead_code)]
impl InviteTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InviteTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field_id = use_id(window, cx);
        let email = use_signal(window, cx, || INVITE_EMAIL.to_string());
        let is_invalid = use_signal(window, cx, || false);
        let send = {
            let email = email.clone();
            let is_invalid = is_invalid.clone();
            move |_: FormEvent| {
                prevent_default();
                let typed = email.peek().clone();
                let trimmed = typed.trim();
                let is_email = is_email_shaped(trimmed);
                if !is_email {
                    is_invalid.set(true);
                    return;
                }
                is_invalid.set(false);
                let description = format!("They can join {TEAM_NAME} from the email");
                let options = ToastOptions::new().description(description);
                let title = format!("Invite sent to {trimmed}");
                toast::success(title, options);
            }
        };
        let invalid = is_invalid();
        Tile::new()
            .title("Success")
            .line("The invite lands in an inbox the sender cannot see, so a toast confirms it")
            .child(control::form(
                send,
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(Label::new().r#for(field_id.clone()).child("Email address"))
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                Input::new()
                                    .id(field_id)
                                    .r#type("email")
                                    .value(email.to_string())
                                    .on_value_change(move |next: String| email.set(next))
                                    .aria_invalid(invalid),
                            )
                            .child(Button::new().r#type("submit").child("Send invite")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .when(invalid, |parent| parent.child(INVALID_HINT)),
                    ),
            ))
    }
}

fn save_estimate_again() {
    let title = format!("Estimate saved as {ESTIMATE_VALUE}");
    toast::success(title, ToastOptions::new());
}

fn show_save_failure() {
    let retry = ToastAction::new("Retry", |_| save_estimate_again());
    let options = ToastOptions::new()
        .description(
            "The connection dropped while saving, the value stays in the field until you retry",
        )
        .action(retry);
    toast::error("Couldn’t save the estimate", options);
}

pub struct EstimateTile {
    key: Key,
}

component!(EstimateTile);
ndekoui_gpui::default_new!(EstimateTile);

#[allow(dead_code)]
impl EstimateTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EstimateTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Tile::new()
            .title("Error with its reason")
            .line("A failure says what went wrong in words and offers the way back")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_16()
                                    .flex_shrink_0()
                                    .text_size(px(13.0)),
                            )
                            .child("Estimate"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(ESTIMATE_VALUE),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| show_save_failure())
                            .child("Save"),
                    ),
            )
    }
}

async fn wait_for_export() -> Result<(), ()> {
    wait_ms(EXPORT_DURATION_MS).await;
    Ok(())
}

fn export_label_of(is_exporting: bool) -> &'static str {
    if is_exporting {
        return "Exporting";
    }
    "Export report"
}

fn export_glyph_of(is_exporting: bool) -> AnyElement {
    if is_exporting {
        return LoaderIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element();
    }
    DownloadIcon::new().into_any_element()
}

fn preparing_title() -> AnyElement {
    let text = format!("Preparing the {REPORT_NAME}");
    MorphText::new().text(text).into_any_element()
}

fn ready_title() -> AnyElement {
    let text = format!("{REPORT_NAME} is ready");
    MorphText::new().text(text).into_any_element()
}

pub struct ExportTile {
    key: Key,
}

component!(ExportTile);
ndekoui_gpui::default_new!(ExportTile);

#[allow(dead_code)]
impl ExportTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ExportTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_exporting = use_signal(window, cx, || false);
        let start_export = {
            let is_exporting = is_exporting.clone();
            move |_: ClickEvent| {
                is_exporting.set(true);
                let loading = ToastContent::view(preparing_title);
                let ready = ToastContent::view(ready_title);
                let description = format!("Sent to {REPORT_RECIPIENT} as a PDF");
                let success = ToastResult::new(ready).description(description);
                let toasts = PromiseToasts::new()
                    .loading(loading)
                    .success(success)
                    .finally({
                        let is_exporting = is_exporting.clone();
                        move || is_exporting.set(false)
                    });
                toast::promise(wait_for_export(), toasts);
            }
        };
        let exporting = is_exporting();
        let swap_key = exporting.to_string();
        let label = export_label_of(exporting);
        Tile::new()
            .title("Loading, then the result")
            .line("One toast follows the work and becomes its outcome when it ends")
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .disabled(exporting)
                    .on_click(start_export)
                    .child(
                        Swap::new()
                            .swap_key(swap_key)
                            .content(move || export_glyph_of(exporting)),
                    )
                    .child(
                        AnimatedSize::new()
                            .axis(SizeAxis::Width)
                            .child(MorphText::new().text(label)),
                    ),
            )
    }
}

struct TaskPane {
    key: Key,
    is_archived: bool,
    presence: PresenceRow,
    on_archive: EventHandler<ClickEvent>,
    on_restore: EventHandler<ClickEvent>,
}

component!(TaskPane);

impl TaskPane {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            is_archived: false,
            presence,
            on_archive: Callback::new(|_| {}),
            on_restore: Callback::new(|_| {}),
        }
    }

    pub fn is_archived(mut self, is_archived: bool) -> Self {
        self.is_archived = is_archived;
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }

    pub fn on_restore(mut self, on_restore: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_restore = Callback::new(on_restore);
        self
    }
}

impl RenderOnce for TaskPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_archived,
            presence,
            on_archive,
            on_restore,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = task_motion_of(is_archived, should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        if is_archived {
            return div()
                .look(presence.look())
                .child(
                    div()
                        .look(
                            Look::new()
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.2))
                                .text_color(theme().muted_foreground)
                                .flex()
                                .h_10()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .border_dashed()
                                .pl_3()
                                .pr_1()
                                .text_size(px(13.0)),
                        )
                        .child(
                            div()
                                .look(Look::new().truncate())
                                .child(format!("{} is archived", ARCHIVABLE_TASK.key)),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |event| on_restore.call(event))
                                .child(RotateCcwIcon::new())
                                .child("Restore"),
                        ),
                )
                .carried(presence)
                .into_any_element();
        }
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .h_10()
                            .items_center()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .pl_3()
                            .pr_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(ARCHIVABLE_TASK.key),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(ARCHIVABLE_TASK.title),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |event| on_archive.call(event))
                            .child(ArchiveIcon::new())
                            .child("Archive"),
                    ),
            )
            .carried(presence)
            .into_any_element()
    }
}

fn task_motion_of(is_archived: bool, should_reduce_motion: bool) -> PresenceMotion {
    if is_archived {
        return fade_presence();
    }
    height_presence_of(should_reduce_motion)
}

fn restore_task(is_archived: Signal<bool>) {
    let archived = is_archived;
    archived.set(false);
}

pub struct ArchiveTile {
    key: Key,
}

component!(ArchiveTile);
ndekoui_gpui::default_new!(ArchiveTile);

#[allow(dead_code)]
impl ArchiveTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ArchiveTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_archived = use_signal(window, cx, || false);
        let archive = {
            let is_archived = is_archived.clone();
            move |_: ClickEvent| {
                is_archived.set(true);
                let description = format!("{} {}", ARCHIVABLE_TASK.key, ARCHIVABLE_TASK.title);
                let undo = ToastAction::new("Undo", {
                    let is_archived = is_archived.clone();
                    move |_| restore_task(is_archived)
                });
                let options = ToastOptions::new().description(description).action(undo);
                toast::message("Task archived", options);
            }
        };
        let archived = is_archived();
        let swap = use_swap(window, cx, &archived, |archived: &bool| *archived);
        let panes = swap.rows();
        Tile::new()
            .title("Undo")
            .line("A reversible action runs at once and keeps a way back for a few seconds")
            .child(AnimatedSize::new().children(panes.into_iter().map(|pane| {
                TaskPane::new(pane.presence)
                    .key(pane.key.to_string())
                    .is_archived(pane.item)
                    .on_archive(archive)
                    .on_restore({
                        let is_archived = is_archived.clone();
                        move |_| restore_task(is_archived)
                    })
            })))
    }
}
