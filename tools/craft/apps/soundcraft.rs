impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    /// Studio colours (meters, solo, mute, counters) stay SoundCraft's.
    fn orkestri(mut self, dark: bool) -> Self {
        let Some(p) = orkestri::palette(dark) else { return self };
        self.window_bg = p.background;
        self.panel_bg = p.panel;
        self.panel_bg2 = p.raised;
        self.toolbar_bg = p.background;
        self.toolbar_group = p.panel;
        self.border = p.border;
        self.border_light = p.border;
        self.text = p.text;
        self.text_dim = p.muted;
        self.header_text = p.text;
        self.accent = p.accent;
        self.accent_dark = orkestri::mix(p.accent, p.background, 0.3);
        self.button = p.raised;
        self.button_hi = orkestri::mix(p.raised, p.text, 0.1);
        self.button_border = p.border;
        self.ruler_bg = p.panel;
        self.ruler_label_bg = p.panel;
        self.ruler_text = p.muted;
        self.playlist_bg = p.background;
        self.playlist_alt = orkestri::mix(p.background, p.panel, 0.5);
        self.grid_line = p.border;
        self.strip_bg = p.panel;
        self.strip_section = p.background;
        self.slot_bg = p.raised;
        self.menu_bar = p.background;
        self.group_border = p.border;
        self.row_selected = p.selected;
        self.header_selected = p.selected;
        self.strip_selected = p.selected;
        self.section_label = p.muted;
        self.rec = p.bad;
        self
    }

    /// The palette in use in Orkestri's colours, kept until the palette or the theme changes:
    /// Tokens::current is read many times a frame.
    fn current_orkestri() -> Tokens {
        static CACHE: std::sync::Mutex<Option<(u64, bool, Tokens)>> = std::sync::Mutex::new(None);
        let (generation, light) = (orkestri::generation(), is_light());
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((g, l, t)) = *cache
            && g == generation
            && l == light
        {
            return t;
        }
        let t = (if light { Self::LIGHT } else { Self::DARK }).orkestri(!light);
        *cache = Some((generation, light, t));
        t
    }
}
