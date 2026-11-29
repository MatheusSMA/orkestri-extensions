impl Tokens {
    /// These tokens in Orkestri's colours (orkestri::palette), or unchanged without a theme.
    pub fn orkestri(mut self) -> Self {
        let Some(p) = orkestri::palette(self.kind != ThemeKind::Light) else { return self };
        self.app_bg = p.background;
        self.header_bg = p.panel;
        self.panel_bg = p.panel;
        self.tab_bg = p.panel;
        self.tab_text = p.muted;
        self.tab_text_active = p.text;
        self.focus = p.focus;
        self.accent = p.accent;
        self.accent_hover = p.accent_hover();
        self.text = p.text;
        self.text_dim = p.muted;
        self.text_faint = p.faint();
        self.icon = p.muted;
        self.icon_active = p.text;
        self.hover = p.hover();
        self.pressed = p.pressed();
        self.field_bg = p.raised;
        self.field_border = p.border;
        self.separator = p.border;
        self.row_alt = orkestri::mix(p.panel, p.background, 0.5);
        self.row_selected = p.selected;
        self.hot_text = p.accent;
        self.pill_active_bg = p.selected;
        self.control_surface = p.raised;
        self.control_well = p.background;
        self.control_border = p.border;
        self.plot_bg = p.background;
        self.plot_grid = p.border;
        self.button_hover = p.hover();
        self.button_border = p.border;
        self.scroll_thumb = orkestri::mix(p.panel, p.text, 0.25);
        self.scroll_thumb_hover = orkestri::mix(p.panel, p.text, 0.4);
        self.vertical_scroll_thumb = orkestri::mix(p.panel, p.text, 0.25);
        self.tl_bg = p.panel;
        self.tl_track_bg = p.panel;
        self.tl_track_bg_alt = p.panel;
        self.tl_header_bg = p.panel;
        self.tl_ruler_bg = p.panel;
        self.tl_ruler_text = p.muted;
        self.playhead = p.accent;
        self.track_target = p.accent;
        self.monitor_bg = p.panel;
        self.timecode = p.accent;
        self.danger = p.bad;
        self
    }
}
