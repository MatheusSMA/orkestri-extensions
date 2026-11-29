impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.dark) else { return self };
        self.chrome = p.background;
        self.card = p.panel;
        self.card_border = p.border;
        self.text_field = p.raised;
        self.canvas = p.background;
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_faint = p.faint();
        self.border = p.border;
        self.separator = p.border;
        self.hover = p.hover();
        self.pressed = p.pressed();
        self.selected = p.selected;
        self.accent = p.accent;
        self.accent_text = p.on_accent;
        self.contextual = p.accent;
        self.field_bg = p.raised;
        self.control = orkestri::mix(p.raised, p.text, 0.15);
        self.control_hover = orkestri::mix(p.raised, p.text, 0.25);
        self.control_pressed = orkestri::mix(p.raised, p.text, 0.32);
        self
    }
}
