use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::icons::{FolderIcon, Icon, MessageCircleIcon, UserIcon, WalletIcon};
use ndekoui_gpui::motion::{Transition, use_measured_size, use_moving_value};
use ndekoui_gpui::prelude::*;

use ndekoui_gpui::layer::{BareButton, bare_button};

const TRANSITION: Transition = Transition::spring(0.25, 0.1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    User,
    Messages,
    Documents,
    Wallet,
}

const TOOLS: [Tool; 4] = [Tool::User, Tool::Messages, Tool::Documents, Tool::Wallet];

impl Tool {
    fn label(self) -> &'static str {
        match self {
            Self::User => "User",
            Self::Messages => "Messages",
            Self::Documents => "Documents",
            Self::Wallet => "Wallet",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::User => UserIcon,
            Self::Messages => MessageCircleIcon,
            Self::Documents => FolderIcon,
            Self::Wallet => WalletIcon,
        }
    }

    fn action(self) -> &'static str {
        match self {
            Self::User => "Edit profile",
            Self::Messages => "View more",
            Self::Documents => "Manage documents",
            Self::Wallet => "View transactions",
        }
    }

    fn content(self) -> AnyElement {
        match self {
            Self::User => user_content().into_any_element(),
            Self::Messages => div().child("You have 3 new messages.").into_any_element(),
            Self::Documents => documents_content().into_any_element(),
            Self::Wallet => wallet_content().into_any_element(),
        }
    }
}

fn user_content() -> impl IntoElement {
    let theme = theme();
    let initials = div()
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.primary.opacity(0.15))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.primary_ink)
        .child("NC");
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(initials)
        .child("ndekocode")
}

fn documents_content() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child("Project_Proposal.pdf")
        .child("Meeting_Notes.docx")
        .child("Financial_Report.xls")
}

fn wallet_content() -> impl IntoElement {
    let title = div()
        .text_color(theme().muted_foreground)
        .child("Current balance");
    let balance = div().look(Look::new().tabular()).child("$1,250.32");
    div().flex().flex_col().child(title).child(balance)
}

fn card_look() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[shade])
}

fn action_look() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0));
    Look::new()
        .relative()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.card)
        .px_3p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .select_none()
        .hairline_ring()
        .ring_color(ink.opacity(0.12))
        .shadow_css(&[shade])
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .dark(move |look| look.bg(ink.opacity(0.04)).ring_color(ink.opacity(0.15)))
        .hover(move |look| look.bg(ink.opacity(0.03)))
        .active(|look| look.scale(0.97))
        .focus_visible(move |look| look.ring(px(2.0), theme.ring))
}

fn toggle_look(is_active: bool) -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let look = Look::new()
        .relative()
        .flex()
        .size_9()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius_lg)
        .text_color(theme.muted_foreground)
        .select_none()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(move |look| look.bg(ink.opacity(0.05)).text_color(ink))
        .active(|look| look.scale(0.97))
        .focus_visible(move |look| look.ring(px(2.0), theme.ring));
    if is_active {
        return look.bg(ink.opacity(0.06)).text_color(ink);
    }
    look
}

struct ToolToggle {
    key: Key,
    tool: Tool,
    active: Signal<Option<Tool>>,
}

component!(ToolToggle);

impl RenderOnce for ToolToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tool = self.tool;
        let active = self.active;
        let is_active = active.get() == Some(tool);
        let mut attributes = Attributes::new("toolbar-toggle");
        attributes.set_label(SharedString::from(tool.label()));
        let button = BareButton {
            attributes,
            look: toggle_look(is_active),
            disabled: false,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |_, _, _| {
            let was_active = *active.peek() == Some(tool);
            let next = (!was_active).then_some(tool);
            active.set(next);
        });
        let icon = tool.icon().draw().look(Look::new().size_5());
        button.child(icon)
    }
}

/// What a tool shows above the bar. It fades in when it takes the place of another one.
struct ToolPanel {
    key: Key,
    tool: Tool,
    has_entered: bool,
}

component!(ToolPanel);

impl RenderOnce for ToolPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tool = self.tool;
        let mut target = 0.0;
        if self.has_entered {
            target = 1.0;
        }
        let is_drawn = use_signal(window, cx, || false);
        use_effect(window, cx, move || is_drawn.set(true));
        if !is_drawn.get() {
            target = 0.0;
        }
        let opacity = use_moving_value(window, cx, target, &TRANSITION, 0.0);
        let button = BareButton {
            attributes: Attributes::new("toolbar-action"),
            look: action_look(),
            disabled: false,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, |_, _, _| {});
        div()
            .flex()
            .flex_col()
            .gap_4()
            .px_2()
            .pt_2()
            .text_size(px(13.0))
            .text_color(theme().foreground)
            .opacity(opacity.clamp(0.0, 1.0) as f32)
            .child(tool.content())
            .child(button.child(tool.action()))
    }
}

pub struct ToolbarExpandable {
    key: Key,
}

component!(ToolbarExpandable);
ndekoui_gpui::default_new!(ToolbarExpandable);

impl ToolbarExpandable {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToolbarExpandable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || None::<Tool>);
        let menu = use_measured_size(window, cx);
        let measured = use_measured_size(window, cx);
        let is_still = use_prefers_reduced_motion(cx);
        let shown = active.get();
        let is_open = shown.is_some();
        let content_height = measured.size().map(|size| size.height);
        let has_entered = is_open && content_height.is_some();
        let mut transition = TRANSITION;
        if is_still {
            transition = Transition::Instant;
        }
        let mut wanted_height = 0.0;
        if is_open {
            wanted_height = content_height.unwrap_or_default();
        }
        let height = use_moving_value(window, cx, wanted_height, &transition, 0.0);
        let width = menu.size().map(|size| size.width).unwrap_or_default();
        let panel = shown.map(|tool| ToolPanel {
            key: Key::here().named(SharedString::from(tool.label())),
            tool,
            has_entered,
        });
        let panel = panel.map(|panel| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(width as f32))
                .p_2()
                .child(measured.probe())
                .child(panel)
        });
        let panels = div()
            .relative()
            .overflow_hidden()
            .w(px(width as f32))
            .h(px(height.max(0.0) as f32))
            .children(panel);
        let toggles = TOOLS.into_iter().map(|tool| ToolToggle {
            key: Key::here().named(SharedString::from(tool.label())),
            tool,
            active,
        });
        let bar = div()
            .relative()
            .flex()
            .gap_2()
            .p_2()
            .child(menu.probe())
            .children(toggles);
        div()
            .id("toolbar")
            .absolute()
            .bottom_8()
            .on_mouse_down_out(move |_, _, _| {
                if active.peek().is_some() {
                    active.set(None);
                }
            })
            .child(div().look(card_look()).child(panels).child(bar))
    }
}
