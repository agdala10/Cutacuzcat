use gtk::prelude::*;

use crate::model::*;

pub fn theme_icon(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Dark => "weather-clear-symbolic",
        ThemeMode::Light => "weather-clear-night-symbolic",
    }
}

pub fn theme_tooltip(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Dark => "Cambiar a modo claro",
        ThemeMode::Light => "Cambiar a modo oscuro",
    }
}

pub fn set_theme(shared: &SharedRef, mode: ThemeMode) {
    let windows = {
        let mut s = shared.borrow_mut();
        if s.theme == mode {
            return;
        }
        s.theme = mode;
        let _ = s
            .theme_provider
            .load_from_data(theme_css(mode).as_bytes());
        set_current_theme(mode);
        persist_shared(&s);
        s.windows.clone()
    };
    for window in windows.into_iter().filter_map(|w| w.upgrade()) {
        crate::webview::refresh_window_icons(&window);
    }
}

pub fn theme_css(mode: ThemeMode) -> String {
    let (bg, bar, bar2, entry_bg, text, muted, border, hover, accent, private_bar) = match mode {
        ThemeMode::Dark => (
            "#0a1a33", "#0d2244", "#0b1d3a", "#0f2748", "#e8f1ff", "#9db3d1", "#1f3b64",
            "#1a3a66", "#3b82f6", "#1d2350",
        ),
        ThemeMode::Light => (
            "#f5f8fd", "#e9f0fa", "#dde8f6", "#ffffff", "#0f172a", "#52627a", "#c7d4e6",
            "#d5e2f4", "#2563eb", "#e3defa",
        ),
    };

    format!(
        r#"
#splash {{
    background-color: rgba(0, 0, 0, 0);
}}

window, dialog, .background {{
    background-color: {bg};
    color: {text};
}}

label {{
    color: {text};
}}

label.dim {{
    color: {muted};
}}

label.danger {{
    color: #ef4444;
}}

label.brand {{
    font-size: 17px;
    font-weight: bold;
    color: {text};
}}

label.section-title {{
    font-weight: bold;
    color: {text};
}}

scrolledwindow, viewport {{
    background-color: transparent;
    border: none;
}}

.toolbar {{
    background-color: {bar};
    border-bottom: 1px solid {border};
    padding: 8px 10px;
}}

.toolbar.private {{
    background-color: {private_bar};
}}

.tab-bar {{
    background-color: {bar2};
    padding: 4px 8px 0 8px;
    border-bottom: 1px solid {border};
}}

.tab-strip {{
    background-color: transparent;
}}

.tab {{
    background-color: transparent;
    border: 1px solid transparent;
    border-bottom: none;
    border-radius: 9px 9px 0 0;
}}

.tab:hover {{
    background-color: {hover};
}}

.tab.active {{
    background-color: {bar};
    border-color: {border};
}}

button.tab-main {{
    padding: 5px 8px 5px 12px;
    border-radius: 8px 0 0 0;
    min-height: 20px;
}}

button.tab-main label {{
    color: {muted};
    font-size: 13px;
}}

.tab.active button.tab-main label {{
    color: {text};
    font-weight: bold;
}}

button.tab-main:hover, button.tab-close:hover, button.new-tab-button:hover {{
    background-color: transparent;
}}

button.tab-close {{
    padding: 3px;
    margin: 3px 5px 3px 0;
    min-width: 16px;
    min-height: 16px;
    border-radius: 50%;
}}

button.tab-close:hover {{
    background-color: {accent};
}}

button.new-tab-button {{
    padding: 4px 6px;
    border-radius: 8px;
}}

.find-bar {{
    background-color: {bar};
    border-bottom: 1px solid {border};
    padding: 5px 10px;
}}

.bookmarks-bar {{
    background-color: {bar2};
    padding: 3px 10px;
}}

.status-bar {{
    background-color: {bar2};
    border-top: 1px solid {border};
    padding: 4px 10px;
}}

.status-bar label {{
    font-size: 12px;
    color: {muted};
}}

entry {{
    background-color: {entry_bg};
    background-image: none;
    color: {text};
    border: 1px solid {border};
    border-radius: 8px;
    padding: 6px 10px;
    caret-color: {text};
    min-height: 20px;
}}

entry:focus {{
    border-color: {accent};
    box-shadow: 0 0 0 1px {accent};
}}

entry selection {{
    background-color: {accent};
    color: #ffffff;
}}

button {{
    background-color: transparent;
    background-image: none;
    color: {text};
    border: none;
    box-shadow: none;
    text-shadow: none;
    -gtk-icon-shadow: none;
}}

button:hover {{
    background-color: {hover};
}}

button:active, button:checked {{
    background-color: {accent};
    color: #ffffff;
}}

button:disabled {{
    opacity: 0.4;
}}

button.icon-button {{
    padding: 7px;
    min-width: 20px;
    min-height: 20px;
    border-radius: 8px;
    border: none;
    box-shadow: none;
    background-image: none;
    -gtk-icon-shadow: none;
    outline: none;
}}

button.icon-button:hover {{
    background-color: {hover};
}}

button.icon-button:active, button.icon-button:checked {{
    background-color: {hover};
    color: {text};
}}

button.icon-button image {{
    opacity: 0.9;
}}

button.icon-button:hover image {{
    opacity: 1.0;
}}

/* Mejoras UI */
entry {{
    min-height: 28px;
    font-size: 13px;
}}

.toolbar button.icon-button {{
    margin: 0 1px;
}}

.tab.active {{
    box-shadow: inset 0 2px 0 {accent};
}}

.bookmarks-bar button {{
    padding: 2px 8px;
    border-radius: 6px;
    font-size: 12px;
}}

.bookmarks-bar button:hover {{
    background-color: {hover};
}}

menubar, menu, .menu, .context-menu {{
    background-color: {bar};
    color: {text};
    border: 1px solid {border};
}}

menuitem:hover {{
    background-color: {hover};
}}

tooltip {{
    background-color: {bar2};
    color: {text};
    border: 1px solid {border};
    border-radius: 6px;
}}

.settings-sidebar {{
    background-color: {bar2};
    border-right: 1px solid {border};
    padding: 14px 8px;
}}

button.settings-nav {{
    padding: 9px 10px;
    border-radius: 8px;
    border: none;
}}

button.settings-nav label {{
    color: {muted};
    font-size: 14px;
}}

button.settings-nav:hover {{
    background-color: {hover};
}}

button.settings-nav.active {{
    background-color: {hover};
}}

button.settings-nav.active label {{
    color: {text};
    font-weight: bold;
}}

.settings-page {{
    padding: 18px 24px;
}}

label.settings-heading {{
    font-size: 21px;
    font-weight: bold;
    color: {text};
}}

.settings-card {{
    background-color: {bar2};
    border: 1px solid {border};
    border-radius: 10px;
    padding: 14px;
}}

button.settings-choice {{
    padding: 9px 12px;
    border-radius: 8px;
    border: 1px solid transparent;
}}

button.settings-choice:hover {{
    background-color: {hover};
}}

button.settings-choice.active {{
    background-color: {hover};
    border-color: {accent};
}}

button.settings-choice.active label {{
    font-weight: bold;
}}

label.password-mask {{
    color: {muted};
    letter-spacing: 2px;
}}

button.bookmark-btn {{
    padding: 3px 9px;
    border-radius: 6px;
}}

button.bookmark-btn label {{
    font-size: 13px;
    color: {text};
}}

button.text-button {{
    padding: 6px 14px;
    border-radius: 8px;
    background-color: {entry_bg};
    border: 1px solid {border};
}}

button.text-button:hover {{
    background-color: {hover};
}}

button.list-button {{
    padding: 8px 10px;
    border-radius: 8px;
}}

button.list-button:hover {{
    background-color: {hover};
}}

checkbutton {{
    color: {text};
}}

checkbutton check {{
    background-color: {entry_bg};
    background-image: none;
    border: 1px solid {border};
    border-radius: 4px;
    color: #ffffff;
}}

checkbutton check:checked {{
    background-color: {accent};
    border-color: {accent};
}}

separator {{
    background-color: {border};
}}

menu {{
    background-color: {bar};
    color: {text};
    border: 1px solid {border};
    border-radius: 10px;
    padding: 6px;
}}

menu menuitem {{
    background-color: transparent;
    color: {text};
    padding: 7px 10px;
    border-radius: 6px;
}}

menu menuitem:hover {{
    background-color: {hover};
}}

menu menuitem label {{
    color: {text};
}}

menu menuitem:disabled label {{
    color: {muted};
}}

menu separator {{
    min-height: 1px;
    margin: 4px 2px;
}}

label.menu-shortcut {{
    color: {muted};
    font-size: 12px;
}}
"#
    )
}
