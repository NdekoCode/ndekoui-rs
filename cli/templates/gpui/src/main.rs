use gpui::prelude::*;
use gpui::{App, Context, FontWeight, Window, WindowAppearance, WindowOptions, div, px, relative};
use gpui_base::{Button, Root};
use ndekoui_gpui::theme::{FONT, Theme, theme};
use ndekoui_gpui::{PublicFiles, window_layers};

fn main() {
    let pictures = PublicFiles::new(concat!(env!("CARGO_MANIFEST_DIR"), "/public"));
    gpui_platform::application().with_assets(pictures).run(open);
}

fn open(cx: &mut App) {
    gpui_base::init(cx);
    follow_system(cx);
    let opened = cx.open_window(WindowOptions::default(), |window, cx| {
        let changes = window.observe_window_appearance(|_, cx| follow_system(cx));
        changes.detach();
        let view = cx.new(|_| Home { count: 0 });
        cx.new(|cx| Root::new(view, window, cx))
    });
    opened.detach_and_log_err(cx);
    cx.activate(true);
}

fn follow_system(cx: &mut App) {
    let appearance = cx.window_appearance();
    let is_dark = matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    );
    Theme::apply(cx, Theme::preset("rust", is_dark));
}

struct Home {
    count: usize,
}

impl Render for Home {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme();
        let ring = theme.ring;
        let add_one = cx.listener(|home, _, _, cx| {
            home.count += 1;
            cx.notify();
        });
        let button = Button::new("count")
            .flex()
            .items_center()
            .h(px(32.0))
            .px(px(14.0))
            .rounded(px(8.0))
            .border_2()
            .border_color(theme.primary)
            .bg(theme.primary)
            .text_color(theme.primary_foreground)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(|style| style.opacity(0.9))
            .focus_visible(move |style| style.border_color(ring))
            .on_click(add_one)
            .child(format!("Count: {}", self.count));
        let title = div()
            .text_size(px(24.0))
            .font_weight(FontWeight::SEMIBOLD)
            .child("Ready for ndekoui components");
        let hint = div()
            .text_size(px(13.0))
            .text_color(theme.muted_foreground)
            .child("Add one with ndekoui add button");
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_6()
            .font_family(FONT)
            .line_height(relative(1.5))
            .text_center()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(title)
            .child(hint)
            .child(div().pt_4().child(button))
            .child(window_layers())
    }
}
