impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    /// The page keeps its own colours.
    fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.dark) else { return self };
        self.title_bar = p.background;
        self.ribbon = p.panel;
        self.tab_strip = p.background;
        self.canvas = p.background;
        self.panel = p.panel;
        self.border = p.border;
        self.border_strong = p.border_strong();
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_disabled = p.faint();
        self.icon = p.text;
        self.hover = p.hover();
        self.pressed = p.pressed();
        self.checked = p.selected;
        self.accent = p.accent;
        self.nav = p.accent;
        self.accent_text = p.accent;
        self.on_accent = p.on_accent;
        self.input = p.raised;
        self.input_border = p.border_strong();
        self.group_label = p.muted;
        self.ruler = p.raised;
        self.ruler_margin = p.panel;
        self.ruler_tick = p.muted;
        self.status_bar = p.background;
        self.markup_area = p.background;
        self.markup_edge = p.border;
        self.balloon = p.raised;
        self.menu = p.raised;
        self.blue = p.info;
        self.red = p.bad;
        self.green = p.good;
        self.orange = p.warn;
        self
    }
}
