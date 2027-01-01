use std::cell::Cell;
use std::fs;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, Context, Entity, HeadlessAppContext, KeyUpEvent, Keystroke, PlatformInput,
    Window, div, px, size,
};
use gpui_base::input::InputState;
use gpui_base::{DialogHandle, Root};
use ndekoui_gpui::theme::{FONT, Theme, ring};
use ndekoui_gpui_gallery::components::blocks::pricing::pricing_01::Pricing01;
use ndekoui_gpui_gallery::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ndekoui_gpui_gallery::components::ui::dialog::Dialog;
use ndekoui_gpui_gallery::components::ui::input::Input;
use ndekoui_gpui_gallery::components::ui::wash::Wash;

const FOLDER: &str = "pictures";
const FRAME: Duration = Duration::from_millis(16);

const VARIANTS: [(&str, ButtonVariant); 6] = [
    ("Default", ButtonVariant::Default),
    ("Destructive", ButtonVariant::Destructive),
    ("Outline", ButtonVariant::Outline),
    ("Secondary", ButtonVariant::Secondary),
    ("Ghost", ButtonVariant::Ghost),
    ("Link", ButtonVariant::Link),
];

struct Sheet {
    presses: Rc<Cell<usize>>,
}

impl Render for Sheet {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let radius = px(14.0);
        let presses = self.presses.clone();
        let buttons = VARIANTS.map(|(name, variant)| {
            let presses = presses.clone();
            Button::new(name)
                .variant(variant)
                .on_click(move |_, _, _| presses.set(presses.get() + 1))
                .child(name)
        });
        let sizes = [ButtonSize::Sm, ButtonSize::Default, ButtonSize::Lg];
        let sized = sizes.map(|size| {
            let name = format!("{size:?}");
            Button::new(name.clone()).size(size).child(name)
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_6()
            .p_6()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(FONT)
            .child(div().flex().gap_3().children(buttons))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .children(sized)
                    .child(Button::new("off").disabled(true).child("Disabled")),
            )
            .child(
                div()
                    .relative()
                    .w(px(440.0))
                    .h(px(260.0))
                    .rounded(radius)
                    .bg(theme.card)
                    .shadow(vec![ring(theme.border, px(1.0))])
                    .child(Wash::new(radius))
                    .child(div().relative().p_6().child("Studio")),
            )
    }
}

struct Page {
    pricing: Entity<Pricing01>,
    field: Entity<InputState>,
    dialog: DialogHandle,
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(cx);
        let done = self.dialog.clone();
        let action = Button::new("save")
            .on_click(move |_, window, cx| done.close(window, cx))
            .child("Save");
        let dialog = Dialog::new(&self.dialog, "Rename the newsletter")
            .description("Subscribers see this name at the top of each letter.")
            .child(Input::new(&self.field))
            .footer(action);
        div()
            .size_full()
            .bg(theme.background)
            .child(self.pricing.clone())
            .child(dialog)
    }
}

fn press(cx: &mut HeadlessAppContext, window: AnyWindowHandle, keys: &[&'static str]) {
    for key in keys {
        cx.update_window(window, |_, window, cx| {
            let keystroke = Keystroke::parse(key).expect("a key");
            let release = KeyUpEvent {
                keystroke: keystroke.clone(),
            };
            window.dispatch_keystroke(keystroke, cx);
            window.dispatch_event(PlatformInput::KeyUp(release), cx);
        })
        .expect("a pressed key");
        cx.run_until_parked();
    }
}

fn shoot(cx: &mut HeadlessAppContext, window: AnyWindowHandle, name: &str) {
    let picture = cx.capture_screenshot(window).expect("a picture");
    let path = format!("{FOLDER}/{name}.png");
    picture.save(path).expect("the picture file");
}

fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) {
    for _ in 0..30 {
        cx.advance_clock(FRAME);
        cx.update_window(window, |_, window, _| window.refresh())
            .expect("a frame");
        cx.run_until_parked();
    }
}

fn check_page(cx: &mut HeadlessAppContext, name: &str, width: f32) {
    let handle = DialogHandle::new(false);
    let dialog = handle.clone();
    let mut kept = None;
    let window = cx
        .open_window(size(px(width), px(900.0)), |window, cx| {
            let field = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
            kept = Some(field.clone());
            let page = cx.new(|cx| Page {
                pricing: cx.new(|_| Pricing01::default()),
                field,
                dialog,
            });
            cx.new(|cx| Root::new(page, window, cx))
        })
        .expect("a window")
        .into();
    let field = kept.expect("the field");
    cx.run_until_parked();
    settle(cx, window);
    shoot(cx, window, &format!("pricing-{name}"));
    press(cx, window, &["tab", "right", "enter"]);
    settle(cx, window);
    shoot(cx, window, &format!("pricing-{name}-yearly"));

    cx.update_window(window, |_, window, cx| handle.open(window, cx))
        .expect("an open dialog");
    settle(cx, window);
    press(cx, window, &["tab"]);
    for text in ["é", "ç", "a", "ê"] {
        cx.update_window(window, |_, window, cx| {
            let mut keystroke = Keystroke::parse("a").expect("a key");
            keystroke.key = text.to_string();
            keystroke.key_char = Some(text.to_string());
            window.dispatch_keystroke(keystroke, cx);
        })
        .expect("typed text");
    }
    settle(cx, window);
    let typed = cx.update(|cx| field.read(cx).value());
    println!("{name}: typed {typed:?}");
    shoot(cx, window, &format!("dialog-{name}"));
    press(cx, window, &["escape"]);
    settle(cx, window);
    println!("{name}: open after Escape: {}", handle.is_open());
    shoot(cx, window, &format!("dialog-{name}-closed"));
}

fn main() {
    fs::create_dir_all(FOLDER).expect("the pictures folder");
    let platform = gpui_platform::current_platform(true);
    let text_system = platform.text_system();
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(gpui_base::init);
    for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        cx.update(|cx| cx.set_global(theme));
        let presses = Rc::new(Cell::new(0));
        let sheet = Sheet {
            presses: presses.clone(),
        };
        let window = cx
            .open_window(size(px(720.0), px(420.0)), |window, cx| {
                let sheet = cx.new(|_| sheet);
                cx.new(|cx| Root::new(sheet, window, cx))
            })
            .expect("a window");
        cx.run_until_parked();
        let started = Instant::now();
        let picture = cx.capture_screenshot(window.into()).expect("a picture");
        println!("{name}: drawn in {:?}", started.elapsed());
        picture
            .save(format!("{FOLDER}/first-{name}.png"))
            .expect("the picture file");

        press(&mut cx, window.into(), &["tab", "enter"]);
        println!("{name}: presses after Tab and Enter: {}", presses.get());
        let picture = cx.capture_screenshot(window.into()).expect("a picture");
        picture
            .save(format!("{FOLDER}/first-{name}-focus.png"))
            .expect("the picture file");
        check_page(&mut cx, name, 1024.0);
        check_page(&mut cx, &format!("{name}-phone"), 375.0);
    }
}
