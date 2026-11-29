impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.dark()) else { return self };
        self.chrome = p.panel;
        self.canvas = p.background;
        self.canvas_dot = p.background;
        self.dock = p.background;
        self.card = p.panel;
        self.card_border = p.border;
        self.field = p.raised;
        self.field_border = p.border;
        self.hover = p.hover();
        self.pressed = p.pressed();
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_faint = p.faint();
        self.icon = p.text;
        self.accent = p.accent;
        self.accent_soft = p.selected;
        self.accent_border = p.focus;
        self.accent_text = p.accent;
        self.separator = p.border;
        self.primary_bg = p.accent;
        self.primary_text = p.on_accent;
        self.danger = p.bad;
        self.warning = p.warn;
        self.tab_strip = p.background;
        self.row_selected = p.selected;
        self.histogram_bg = p.background;
        self
    }
}
