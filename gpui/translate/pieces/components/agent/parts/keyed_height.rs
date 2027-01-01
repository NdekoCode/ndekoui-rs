use crate::components::ui::animated_size::AnimatedSize;

/// The height follows the content at any change, not only when the key changes.
impl RenderOnce for KeyedHeight {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([Look::new().m(rems(-0.25)).overflow_hidden(), self.look.unwrap_or_default()]);
        let content = div().p(rems(0.25)).children(self.children);
        AnimatedSize::new().look(look).child(content)
    }
}
