impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.dark) else { return self };
        self.bg = p.background;
        self.panel = p.panel;
        self.canvas = p.background;
        self.border = p.border;
        self.border_strong = p.border_strong();
        self.text = p.text;
        self.text_secondary = p.muted;
        self.text_tertiary = p.faint();
        self.icon = p.text;
        self.icon_secondary = p.muted;
        self.hover = p.hover();
        self.pressed = p.pressed();
        self.field = p.raised;
        self.field_hover_border = p.border_strong();
        self.accent = p.accent;
        self.accent_hover = p.accent_hover();
        self.accent_on = p.on_accent;
        self.accent_text = p.accent;
        self.selected_row = p.selected;
        self.selected_row_child = orkestri::mix(p.selected, p.panel, 0.5);
        self.danger = p.bad;
        self.success = p.good;
        self.warning = p.warn;
        self.tab_bar = p.background;
        self.tab_active = p.panel;
        self.menu = p.raised;
        self.menu_text = p.text;
        self.menu_hover = p.accent;
        self.menu_dim = p.muted;
        self.focus = p.focus;
        self
    }
}
