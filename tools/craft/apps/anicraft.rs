impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or None without a theme.
    pub fn orkestri(mut self) -> Option<Self> {
        let p = orkestri::palette(self.dark)?;
        self.chrome = p.background;
        self.panel = p.panel;
        self.panel_alt = p.raised;
        self.header = p.raised;
        self.hover = p.hover();
        self.active = p.selected;
        self.on_active = p.text;
        self.icon = orkestri::mix(p.text, p.muted, 0.5);
        self.icon_hot = p.text;
        self.field = p.raised;
        self.border = p.border;
        self.control_edge = orkestri::mix(p.border, p.text, 0.3);
        self.separator = p.border;
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_faint = p.faint();
        self.accent = p.accent;
        self.accent_dim = orkestri::mix(p.accent, p.panel, 0.5);
        self.accent_end = p.accent;
        self.accent_text = p.accent;
        self.on_fill = p.on_accent;
        self.pasteboard = p.background;
        self.danger = p.bad;
        self.error = p.bad;
        self.ok = p.good;
        Some(self)
    }
}
