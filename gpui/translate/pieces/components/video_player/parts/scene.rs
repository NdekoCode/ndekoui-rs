use ndekoui_gpui::css::css_color;
use ndekoui_gpui::paint::{hex, picture};

impl Layer {
    fn drawn(self) -> String {
        let Self { d, fill, x, y } = self;
        let ink = hex(css_color(fill));
        format!(r#"<path d="{d}" fill="{ink}" transform="translate({x:.2} {y:.2})"/>"#)
    }
}

/// GPUI plays no video: the scene is drawn, as the web edition does when the footage is missing.
impl RenderOnce for Scene {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let layers = layers_of(self.kind, self.time);
        let drawn: String = layers.into_iter().map(Layer::drawn).collect();
        let scene = picture(move |size, _| {
            let width = f32::from(size.width);
            let height = f32::from(size.height);
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 320 180" preserveAspectRatio="xMidYMid slice">{drawn}</svg>"#
            )
        });
        let frame = Look::new().block().size_full();
        div().look(cn([frame, self.look.unwrap_or_default()])).child(scene)
    }
}
