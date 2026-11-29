impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.dark) else { return self };
        self.app_bar = p.background;
        self.panel = p.panel;
        self.panel_darker = orkestri::mix(p.panel, p.background, 0.5);
        self.input = p.raised;
        self.input_border = p.border;
        self.border = p.border;
        self.divider = p.border;
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_disabled = p.faint();
        self.icon = p.text;
        self.hover = p.hover();
        self.tool_active = p.selected;
        self.accent = p.accent;
        self.accent_strong = p.accent;
        self.row_selected = p.selected;
        self.pasteboard = p.background;
        self.ruler = p.panel;
        self.ruler_tick = p.muted;
        self.button = p.raised;
        self.text_strong = p.text;
        self.tab_strip = p.background;
        self.button_border = p.border;
        self.flyout_active = p.accent;
        self.error = p.bad;
        self.warning = p.warn;
        self
    }
}
