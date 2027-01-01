use ndekoui_gpui::css::css_color;

impl RenderOnce for MetaGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = css_color(self.meta.color);
        let glyph = Look::new().size(rems(0.875)).flex_shrink_0();
        let look = cn([glyph, self.look, Look::new().text_color(color)]);
        self.meta.icon.draw().stroke_width(2.25).look(look)
    }
}
