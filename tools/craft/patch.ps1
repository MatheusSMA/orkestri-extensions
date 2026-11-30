# Orkestri's change to an ArtCraft app (github.com/storytold, MIT OR Apache-2.0): its interface colours come
# from the theme file Orkestri writes (ORKESTRI_THEME_FILE, schema "craft-design-theme"), read again while the
# app runs when the file changes. Run from the root of the app's checkout:
#   pwsh tools/craft/patch.ps1 -App figcraft
# What it does, for every app:
# 1. puts orkestri_theme.rs beside the app's theme.rs and declares it there as `theme::orkestri`
#    (the theme file's colours, checked again at most once a second);
# 2. appends apps/<app>.rs to theme.rs: the mapping of those colours onto the app's own Tokens;
# 3. makes the app's token constructors return their tokens through that mapping;
# 4. in the app's per-frame code, applies its look again when the theme file changed;
# 5. DeckCraft, SoundCraft and AniCraft (no way to size them from outside): their interface size follows
#    ORKESTRI_SCALE_FILE (`theme::orkestri::scale`), which Orkestri writes as the canvas zooms.
# Without ORKESTRI_THEME_FILE (or ORKESTRI_SCALE_FILE), or with a file that can't be read, the app looks exactly as upstream.
# Each change must match exactly once, or the script stops: a new upstream tag is checked, not patched blindly.
param([Parameter(Mandatory = $true)] [string]$App)
$ErrorActionPreference = 'Stop'

function Edit-Source([string]$File, [string]$Old, [string]$New) {
    $text = [IO.File]::ReadAllText((Resolve-Path $File))
    $count = ([regex]::Matches($text, [regex]::Escape($Old))).Count
    if ($count -ne 1) { throw "$File changed upstream: '$Old' matches $count times, not once" }
    [IO.File]::WriteAllText((Resolve-Path $File), $text.Replace($Old, $New))
}

# A constructor `pub fn <name>(<args>) -> <type> {` becomes a wrapper over the upstream body, renamed <name>_upstream.
function Wrap-Constructor([string]$File, [string]$Signature, [string]$Name, [string]$CallArgs, [string]$Through) {
    $upstream = $Signature.Replace("fn $Name(", "fn ${Name}_upstream(").Replace('pub fn', 'fn')
    Edit-Source $File $Signature "$Signature`n        Self::${Name}_upstream($CallArgs)$Through`n    }`n`n    $upstream"
}

$theme = if ($App -eq 'anicraft') { 'src\theme.rs' } else { 'crates\ui-egui\src\theme.rs' }
$ui = Split-Path $theme
Copy-Item "$PSScriptRoot\orkestri_theme.rs" (Join-Path $ui 'orkestri_theme.rs')
$mapping = Get-Content -Raw "$PSScriptRoot\apps\$App.rs"
Add-Content -NoNewline -LiteralPath $theme -Value "`n// Orkestri's theme (orkestri-extensions tools/craft).`n#[path = `"orkestri_theme.rs`"]`npub mod orkestri;`n`n$mapping"

$hook = 'theme::orkestri::changed(ctx)'
switch ($App) {
    'figcraft' {
        Wrap-Constructor $theme 'pub fn light() -> Self {' 'light' '' '.orkestri()'
        Wrap-Constructor $theme 'pub fn dark() -> Self {' 'dark' '' '.orkestri()'
        $themed = 'orkestri::palette(t.dark).is_some()'
        Edit-Source $theme 'v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);' "v.widgets.active.bg_stroke = Stroke::new(1.0, if $themed { t.focus } else { ACCENT });"
        Edit-Source $theme 'v.text_cursor.stroke = Stroke::new(1.0, ACCENT);' "v.text_cursor.stroke = Stroke::new(1.0, if $themed { t.accent } else { ACCENT });"
        # The theme is applied every frame: only the wake-up is needed.
        Edit-Source "$ui\app.rs" 'theme::apply_with(ctx, if dark {' "$hook;`n        theme::apply_with(ctx, if dark {"
    }
    'photocraft' {
        Wrap-Constructor $theme 'pub fn for_kind(kind: ThemeKind) -> Self {' 'for_kind' 'kind' '.orkestri()'
        Edit-Source "$ui\app\frame.rs" 'self.check_gpu(ctx);' "self.check_gpu(ctx);`n        if crate::$hook {`n            crate::theme::apply(ctx, self.ui.theme);`n            self.checker = None;`n        }"
    }
    'anicraft' {
        # The theme goes in as a theme of the user's (ADR 0117) over the palette the preferences choose.
        Edit-Source 'src\app.rs' 'let palette = self.prefs.palette(self.system_look);' @"
let palette = self.prefs.palette(self.system_look);
        if let Some(t) = (*palette.tokens()).orkestri() {
            theme::apply_user_theme(ctx, palette, t);
            crate::onion::refresh_colors(self);
            ctx.request_repaint();
            return;
        }
"@
        # Orkestri's interface size, over the preferences' (set once at start by apply_prefs).
        Edit-Source 'src\app.rs' 'fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {' @"
fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if let Some(z) = theme::orkestri::scale(ui.ctx()) {
            if (ui.ctx().zoom_factor() - z).abs() > 1e-3 {
                ui.ctx().set_zoom_factor(z);
            }
        }
        if theme::orkestri::changed(ui.ctx()) {
            let ctx = ui.ctx().clone();
            self.apply_theme(&ctx);
        }
"@
    }
    'filmcraft' {
        Wrap-Constructor $theme 'pub fn for_kind(kind: ThemeKind) -> Self {' 'for_kind' 'kind' '.orkestri()'
        # Settings > Appearance's highlight colour is laid over the theme: Orkestri's accent goes over it again.
        Edit-Source "$ui\app\prefs.rs" 'self.tokens = Tokens::for_kind(k).with_appearance(highlight, a.accessible_contrast);' 'self.tokens = Tokens::for_kind(k).with_appearance(highlight, a.accessible_contrast).orkestri();'
        Edit-Source "$ui\app\prefs.rs" 'self.apply_ui_scale(ctx);' "self.apply_ui_scale(ctx);`n        if $hook {`n            self.set_theme(ctx, self.tokens.kind);`n        }"
    }
    'vectorcraft' {
        Wrap-Constructor $theme 'pub fn for_scheme(scheme: Scheme, b: Brightness, accent: Accent) -> Self {' 'for_scheme' 'scheme, b, accent' '.orkestri()'
        Edit-Source "$ui\prefs_dialog.rs" 'if force || prev != Some(want) {' "if $hook | force || prev != Some(want) {"
    }
    'gridcraft' {
        Wrap-Constructor $theme 'fn palette(dark: bool) -> Tokens {' 'palette' 'dark' '.orkestri()'
        Edit-Source "$ui\app.rs" 'pub fn logic(&mut self, ctx: &egui::Context) {' "pub fn logic(&mut self, ctx: &egui::Context) {`n        if $hook {`n            theme::apply(ctx, self.ui.dark);`n        }"
    }
    'wordcraft' {
        Wrap-Constructor $theme 'pub fn light() -> Self {' 'light' '' '.orkestri()'
        Wrap-Constructor $theme 'pub fn dark() -> Self {' 'dark' '' '.orkestri()'
        Edit-Source "$ui\app.rs" 'if self.applied_theme != Some(effective) {' "if $hook | (self.applied_theme != Some(effective)) {"
    }
    'deckcraft' {
        Wrap-Constructor $theme 'pub fn light() -> Self {' 'light' '' '.orkestri()'
        Wrap-Constructor $theme 'pub fn dark() -> Self {' 'dark' '' '.orkestri()'
        Edit-Source "$ui\app\frame.rs" 'if self.restyle {' "if $hook | self.restyle {"
        # Orkestri's interface size, over Settings' interface scale.
        Edit-Source "$ui\app\frame.rs" 'let scale = self.ui.ui_scale.clamp(0.5, 3.0);' 'let scale = theme::orkestri::scale(ctx).unwrap_or(self.ui.ui_scale).clamp(0.5, 3.0);'
    }
    'soundcraft' {
        # Tokens::current() is read many times a frame: a copy kept until the palette or the theme changes.
        Edit-Source $theme 'if is_light() { Self::LIGHT } else { Self::DARK }' 'Self::current_orkestri()'
        Edit-Source "$ui\app.rs" 'if self.theme_applied != Some(light) || theme::is_light() != light {' "if $hook | (self.theme_applied != Some(light)) || theme::is_light() != light {"
        # Orkestri's interface size, over Settings' interface scale (and past its 0.75..1.5).
        Edit-Source "$ui\panels\extra_windows.rs" 'let want = (app.extra.ui_scale.clamp(0.75, 1.5), reduce);' 'let want = (crate::theme::orkestri::scale(ctx).map_or(app.extra.ui_scale.clamp(0.75, 1.5), |z| z.clamp(0.5, 3.0)), reduce);'
    }
    default { throw "unknown app: $App" }
}
Write-Output "patched $App"
