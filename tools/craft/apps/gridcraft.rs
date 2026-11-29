impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    /// The sheet keeps its own colours: it stays white in both modes.
    fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.dark) else { return self };
        self.window = p.background;
        self.ribbon = p.panel;
        self.ribbon_border = p.border;
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_disabled = p.faint();
        self.accent = p.accent;
        self.accent_dark = orkestri::mix(p.accent, p.text, 0.2);
        self.accent_soft = p.selected;
        self.hover = p.hover();
        self.pressed = p.pressed();
        self.separator = p.border;
        self.desk = p.background;
        self.header_bg = p.panel;
        self.header_text = p.muted;
        self.header_line = p.border;
        self.header_sel_bg = p.selected;
        self.header_sel_text = p.text;
        self.input_bg = p.raised;
        self.input_border = p.border;
        self.tab_bar = p.background;
        self.tab_active = p.panel;
        self.status_bar = p.background;
        self.menu_bg = p.raised;
        self.danger = p.bad;
        self.on_accent = p.on_accent;
        self
    }
}
