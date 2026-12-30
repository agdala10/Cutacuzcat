use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gtk::gdk_pixbuf::{InterpType, PixbufLoader};
use gtk::prelude::*;
use gtk::{
    Box as GtkBox, Button, CssProvider, Entry, IconSize, Image, Label, Menu, ScrolledWindow, Stack,
    Window,
};
use serde::{Deserialize, Serialize};
use webkit2gtk::{Settings, UserContentManager, WebContext, WebView};

pub const ADMIN_PASSWORD: &str = "kiwi";
pub const MAX_HISTORY: usize = 300;

// ---------------------------------------------------------------------------
// Modelo de datos y persistencia
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Dark
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SearchEngine {
    #[default]
    DuckDuckGo,
    Google,
    Bing,
    Startpage,
    Wikipedia,
}

impl SearchEngine {
    pub fn all() -> [SearchEngine; 5] {
        [
            SearchEngine::DuckDuckGo,
            SearchEngine::Google,
            SearchEngine::Bing,
            SearchEngine::Startpage,
            SearchEngine::Wikipedia,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "DuckDuckGo",
            SearchEngine::Google => "Google",
            SearchEngine::Bing => "Bing",
            SearchEngine::Startpage => "Startpage",
            SearchEngine::Wikipedia => "Wikipedia (es)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SearchEngine::DuckDuckGo => "Búsqueda privada, sin rastreo",
            SearchEngine::Google => "Buscador de Google",
            SearchEngine::Bing => "Buscador de Microsoft Bing",
            SearchEngine::Startpage => "Resultados de Google con privacidad",
            SearchEngine::Wikipedia => "Enciclopedia libre en español",
        }
    }

    pub fn search_url(self, query: &str) -> String {
        let q = encode_query(query);
        match self {
            SearchEngine::DuckDuckGo => format!("https://duckduckgo.com/?q={q}"),
            SearchEngine::Google => format!("https://www.google.com/search?q={q}"),
            SearchEngine::Bing => format!("https://www.bing.com/search?q={q}"),
            SearchEngine::Startpage => format!("https://www.startpage.com/sp/search?query={q}"),
            SearchEngine::Wikipedia => {
                format!("https://es.wikipedia.org/w/index.php?search={q}")
            }
        }
    }

    pub fn placeholder(self) -> String {
        format!("Buscar en {} o escribir una URL", self.label())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SavedPassword {
    pub site: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FormData {
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub zip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Note {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Addon {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: String, // "userscript" | "userstyle"
    #[serde(default)]
    pub source: String, // path or inline
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub compatible_chrome: bool,
    #[serde(default)]
    pub compatible_firefox: bool,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub passwords: Vec<SavedPassword>,
    #[serde(default)]
    pub form_data: FormData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub time: i64,
    #[serde(default)]
    pub profile: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DownloadStatus {
    Active,
    Finished,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct DownloadEntry {
    pub id: u64,
    pub filename: String,
    pub path: String,
    pub status: DownloadStatus,
    pub received: u64,
    pub total: u64,
    pub private: bool,
}

fn default_home() -> String {
    "https://agdala10.github.io/Cutacuzcat/".to_string()
}

fn default_true() -> bool {
    true
}

fn default_eq_preset() -> String { "Flat".to_string() }
fn default_eq_gain() -> f64 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedData {
    pub profiles: Vec<Profile>,
    pub active_profile: usize,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_home")]
    pub home_page: String,
    #[serde(default = "default_true")]
    pub javascript_enabled: bool,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub search_engine: SearchEngine,
    #[serde(default)]
    pub ad_blocker: bool,
    #[serde(default = "default_true")]
    pub form_autofill: bool,
    #[serde(default = "default_true")]
    pub password_manager: bool,
    #[serde(default)]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub addons: Vec<Addon>,
    #[serde(default)]
    pub eq_enabled: bool,
    #[serde(default = "default_eq_preset")]
    pub eq_preset: String,
    #[serde(default)]
    pub eq_extra_volume: bool,
    #[serde(default = "default_eq_gain")]
    pub eq_gain: f64,
    #[serde(default)]
    pub eq_bass: f64,
    #[serde(default)]
    pub eq_mid: f64,
    #[serde(default)]
    pub eq_treble: f64,
}

impl Default for SavedData {
    fn default() -> Self {
        SavedData {
            profiles: vec![
                Profile {
                    name: "Personal".into(),
                    bookmarks: vec![
                        Bookmark {
                            name: "Rust".into(),
                            url: "https://agdala10.github.io/Cutacuzcat/".into(),
                        },
                        Bookmark {
                            name: "GitHub".into(),
                            url: "https://github.com/".into(),
                        },
                        Bookmark {
                            name: "DuckDuckGo".into(),
                            url: "https://duckduckgo.com/".into(),
                        },
                    ],
                    passwords: vec![],
                    form_data: FormData::default(),
                },
                Profile {
                    name: "Trabajo".into(),
                    bookmarks: vec![
                        Bookmark {
                            name: "Docs Rust".into(),
                            url: "https://doc.rust-lang.org/".into(),
                        },
                        Bookmark {
                            name: "Crates.io".into(),
                            url: "https://crates.io/".into(),
                        },
                    ],
                    passwords: vec![],
                    form_data: FormData::default(),
                },
                Profile {
                    name: "Invitado".into(),
                    bookmarks: vec![],
                    passwords: vec![],
                    form_data: FormData::default(),
                },
            ],
            active_profile: 0,
            theme: ThemeMode::Dark,
            home_page: default_home(),
            javascript_enabled: true,
            history: Vec::new(),
            search_engine: SearchEngine::DuckDuckGo,
            ad_blocker: true,
            form_autofill: true,
            password_manager: true,
            notes: Vec::new(),
            addons: Vec::new(),
            eq_enabled: false,
            eq_preset: "Flat".to_string(),
            eq_extra_volume: false,
            eq_gain: 1.0,
            eq_bass: 0.0,
            eq_mid: 0.0,
            eq_treble: 0.0,
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("cutacuscat").join("config.json"))
}

pub fn load_saved() -> SavedData {
    let defaults = SavedData::default();
    let Some(path) = config_path() else {
        return defaults;
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return defaults;
    };
    let mut data: SavedData = match serde_json::from_str(&raw) {
        Ok(data) => data,
        Err(_) => return defaults,
    };
    if data.profiles.is_empty() {
        data.profiles = defaults.profiles;
    }
    if data.active_profile >= data.profiles.len() {
        data.active_profile = 0;
    }
    if data.home_page.trim().is_empty() || data.home_page == "https://www.rust-lang.org/" {
        data.home_page = default_home();
    }
    data
}

// ---------------------------------------------------------------------------
// Estado compartido entre ventanas
// ---------------------------------------------------------------------------

pub type SharedRef = Rc<RefCell<Shared>>;

pub struct Shared {
    pub profiles: Vec<Profile>,
    pub active_profile: usize,
    pub theme: ThemeMode,
    pub theme_provider: CssProvider,
    pub home_page: String,
    pub javascript_enabled: bool,
    pub search_engine: SearchEngine,
    pub ad_blocker: bool,
    pub form_autofill: bool,
    pub password_manager: bool,
    pub admin_unlocked: bool,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadEntry>,
    pub next_download_id: u64,
    pub next_tab_id: u64,
    pub windows: Vec<Weak<RefCell<BrowserWindow>>>,
    pub open_windows: usize,
    pub default_context: WebContext,
    pub notes: Vec<Note>,
    pub addons: Vec<Addon>,
    pub eq_enabled: bool,
    pub eq_preset: String,
    pub eq_extra_volume: bool,
    pub eq_gain: f64,
    pub eq_bass: f64,
    pub eq_mid: f64,
    pub eq_treble: f64,
}

pub fn persist_shared(state: &Shared) {
    let Some(path) = config_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let data = SavedData {
        profiles: state.profiles.clone(),
        active_profile: state.active_profile,
        theme: state.theme,
        home_page: state.home_page.clone(),
        javascript_enabled: state.javascript_enabled,
        history: state.history.clone(),
        search_engine: state.search_engine,
        ad_blocker: state.ad_blocker,
        form_autofill: state.form_autofill,
        password_manager: state.password_manager,
        notes: state.notes.clone(),
        addons: state.addons.clone(),
        eq_enabled: state.eq_enabled,
        eq_preset: state.eq_preset.clone(),
        eq_extra_volume: state.eq_extra_volume,
        eq_gain: state.eq_gain,
        eq_bass: state.eq_bass,
        eq_mid: state.eq_mid,
        eq_treble: state.eq_treble,
    };
    if let Ok(json) = serde_json::to_string_pretty(&data) {
        let _ = std::fs::write(&path, json);
        // El archivo puede contener contraseñas guardadas: solo el propietario
        // debe poder leerlo.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
    }
}

// ---------------------------------------------------------------------------
// Ventanas, pestanas y widgets de cada ventana
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Ui {
    pub tab_strip: GtkBox,
    pub stack: Stack,
    pub new_tab_button: Button,
    pub hamburger_button: Button,
    pub url_entry: Entry,
    pub bookmarks_bar: GtkBox,
    pub profile_label: Label,
    pub js_label: Label,
    pub back_button: Button,
    pub forward_button: Button,
    pub reload_button: Button,
    pub home_button: Button,
    pub go_button: Button,
    pub star_button: Button,
    pub profiles_button: Button,
    pub theme_button: Button,
    pub admin_button: Button,
    pub settings_button: Button,
    pub find_bar: GtkBox,
    pub find_entry: Entry,
    pub find_label: Label,
    pub find_prev_button: Button,
    pub find_next_button: Button,
    pub find_close_button: Button,
    pub download_indicator: gtk::DrawingArea,
    pub addons_button: Button,
    pub ai_indicator: Label,
    pub toolbar: GtkBox,
    pub tab_bar: GtkBox,
    pub status_bar: GtkBox,
}

pub struct Tab {
    pub id: u64,
    pub webview: WebView,
    pub settings: Settings,
    pub content_manager: UserContentManager,
    pub stack_name: String,
    pub tab_box: GtkBox,
    pub title_label: Label,
    pub close_button: Button,
    pub title: String,
}

pub struct BrowserWindow {
    pub window: Option<Window>,
    pub is_private: bool,
    pub browser_context: Option<WebContext>,
    pub ui: Option<Ui>,
    pub tabs: Vec<Tab>,
    pub active_tab: usize,
    pub shared: SharedRef,
    pub menu: Option<Menu>,
}

pub fn live_windows(shared: &SharedRef) -> Vec<Rc<RefCell<BrowserWindow>>> {
    let weaks: Vec<Weak<RefCell<BrowserWindow>>> = shared.borrow().windows.clone();
    weaks.into_iter().filter_map(|w| w.upgrade()).collect()
}

pub fn get_ui(state: &Rc<RefCell<BrowserWindow>>) -> Option<Ui> {
    state.borrow().ui.clone()
}

pub fn active_webview(state: &Rc<RefCell<BrowserWindow>>) -> Option<WebView> {
    let s = state.borrow();
    s.tabs.get(s.active_tab).map(|t| t.webview.clone())
}

pub fn find_tab_index(state: &Rc<RefCell<BrowserWindow>>, tab_id: u64) -> Option<usize> {
    state.borrow().tabs.iter().position(|tab| tab.id == tab_id)
}

pub fn is_active_tab(state: &Rc<RefCell<BrowserWindow>>, tab_id: u64) -> bool {
    let s = state.borrow();
    s.tabs.get(s.active_tab).map(|t| t.id) == Some(tab_id)
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Iconos SVG propios (lineas finas estilo Firefox)
// ---------------------------------------------------------------------------

static CURRENT_THEME: AtomicU8 = AtomicU8::new(1); // 0 = claro, 1 = oscuro

pub fn set_current_theme(mode: ThemeMode) {
    let value = match mode {
        ThemeMode::Light => 0,
        ThemeMode::Dark => 1,
    };
    CURRENT_THEME.store(value, Ordering::Relaxed);
}

pub fn is_dark_theme() -> bool {
    CURRENT_THEME.load(Ordering::Relaxed) == 1
}

pub fn current_theme() -> ThemeMode {
    if CURRENT_THEME.load(Ordering::Relaxed) == 0 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

pub fn icon_color_for(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Dark => "#b6c8e4",
        ThemeMode::Light => "#44536b",
    }
}

pub fn icon_color() -> &'static str {
    icon_color_for(current_theme())
}

/// Devuelve el cuerpo SVG (viewBox 24x24) de cada icono propio. `{c}` se
/// sustituye por el color del tema. Todos usan trazos finos con extremos
/// redondeados, sin rellenos solidos ni bordes gruesos.
fn svg_body(icon: &str) -> Option<&'static str> {
    Some(match icon {
        "go-previous-symbolic" => r#"<path d="M14.5 5.5L8 12l6.5 6.5"/>"#,
        "go-next-symbolic" => r#"<path d="M9.5 5.5L16 12l-6.5 6.5"/>"#,
        "view-refresh-symbolic" => {
            r#"<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3"/><path d="M19.5 4.2v4.3h-4.3"/>"#
        }
        "go-home-symbolic" => {
            r#"<path d="M3.8 11.5L12 4.2l8.2 7.3"/><path d="M5.8 10.2v9.3h12.4v-9.3"/><path d="M9.8 19.5v-5.2h4.4v5.2"/>"#
        }
        "go-jump-symbolic" => r#"<path d="M4.5 12h14"/><path d="M13.5 7l5 5-5 5"/>"#,
        "non-starred-symbolic" => {
            r#"<path d="M12 3.9l2.5 5.1 5.6.8-4 3.9.9 5.6-5-2.6-5 2.6.9-5.6-4-3.9 5.6-.8z"/>"#
        }
        "starred-symbolic" => {
            r#"<path d="M12 3.9l2.5 5.1 5.6.8-4 3.9.9 5.6-5-2.6-5 2.6.9-5.6-4-3.9 5.6-.8z" fill="{c}" stroke="{c}"/>"#
        }
        "system-users-symbolic" => {
            r#"<circle cx="9" cy="8" r="3"/><path d="M3.5 19c0-3 2.5-5 5.5-5s5.5 2 5.5 5"/><circle cx="17" cy="9" r="2.2"/><path d="M16.4 14.3c2.6.4 4.1 2.1 4.1 4.7"/>"#
        }
        "weather-clear-symbolic" => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2.8v2.1M12 19.1v2.1M4.3 4.3l1.5 1.5M18.2 18.2l1.5 1.5M2.8 12h2.1M19.1 12h2.1M4.3 19.7l1.5-1.5M18.2 5.8l1.5-1.5"/>"#
        }
        "weather-clear-night-symbolic" => {
            r#"<path d="M20 14.6A8.5 8.5 0 0 1 9.4 4 8.5 8.5 0 1 0 20 14.6z"/>"#
        }
        "system-lock-screen-symbolic" => {
            r#"<rect x="5.5" y="11" width="13" height="8.6" rx="2"/><path d="M8.5 11V8a3.5 3.5 0 0 1 7 0v3"/><circle cx="12" cy="15.2" r="1"/>"#
        }
        "unlock-symbolic" => {
            r#"<rect x="5.5" y="11" width="13" height="8.6" rx="2"/><path d="M8.5 11V8a3.5 3.5 0 0 1 6.7-1.4"/><circle cx="12" cy="15.2" r="1"/>"#
        }
        "preferences-system-symbolic" => {
            r#"<path d="M4 7h9M17 7h3M4 17h3M11 17h9M4 12h3M11 12h9"/><circle cx="15" cy="7" r="2.1"/><circle cx="9" cy="17" r="2.1"/><circle cx="9" cy="12" r="2.1"/>"#
        }
        "open-menu-symbolic" => r#"<path d="M4.5 7h15M4.5 12h15M4.5 17h15"/>"#,
        "tab-new-symbolic" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "window-close-symbolic" => r#"<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>"#,
        "go-up-symbolic" => r#"<path d="M6 14.5L12 8.5l6 6"/>"#,
        "go-down-symbolic" => r#"<path d="M6 9.5l6 6 6-6"/>"#,
        "list-remove-symbolic" => r#"<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>"#,
        "folder-download-symbolic" => {
            r#"<path d="M12 4v10.5"/><path d="M8 11l4 4 4-4"/><path d="M4.5 17.5v2h15v-2"/>"#
        }
        "view-conceal-symbolic" => {
            r#"<path d="M3 12.2c2-2.2 5-3.2 9-3.2s7 1 9 3.2c-1.2 3-4 4.8-7 4.8-1.6 0-2-.8-2-1.8 0 1-.4 1.8-2 1.8-3 0-5.8-1.8-7-4.8z"/><circle cx="9" cy="13.3" r="1.2"/><circle cx="15" cy="13.3" r="1.2"/>"#
        }
        "document-open-recent-symbolic" => {
            r#"<circle cx="12" cy="12" r="8"/><path d="M12 7.6V12l3 1.9"/>"#
        }
        "user-bookmarks-symbolic" => {
            r#"<path d="M6.5 3.8h11v16.4l-5.5-4-5.5 4z"/>"#
        }
        "document-print-symbolic" => {
            r#"<path d="M7 8V3.8h10V8"/><rect x="4" y="8" width="16" height="8" rx="1.6"/><path d="M7 13h10v7.2H7z"/>"#
        }
        "edit-find-symbolic" => {
            r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5"/>"#
        }
        "zoom-fit-best-symbolic" => {
            r#"<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>"#
        }
        "zoom-in-symbolic" => {
            r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5M8 10.5h5M10.5 8v5"/>"#
        }
        "zoom-out-symbolic" => {
            r#"<circle cx="10.5" cy="10.5" r="6"/><path d="M15 15l5 5M8 10.5h5"/>"#
        }
        "zoom-original-symbolic" => {
            r#"<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/><circle cx="12" cy="12" r="2.2"/>"#
        }
        "security-high-symbolic" => {
            r#"<path d="M12 3.2l7.2 2.8v5.3c0 4.6-3 8.2-7.2 10-4.2-1.8-7.2-5.4-7.2-10V6z"/><path d="M8.8 12l2.2 2.2 4.2-4.4"/>"#
        }
        "dialog-password-symbolic" => {
            r#"<circle cx="8" cy="15" r="3.4"/><path d="M10.4 12.6L19 4M15.4 7.6l2.4 2.4M17.9 5.1l2 2"/>"#
        }
        "emblem-system-symbolic" => {
            r#"<path d="M4 7h9M17 7h3M4 17h3M11 17h9M4 12h3M11 12h9"/><circle cx="15" cy="7" r="2.1"/><circle cx="9" cy="17" r="2.1"/><circle cx="9" cy="12" r="2.1"/>"#
        }
        "text-x-generic-symbolic" => {
            r#"<path d="M6 3.8h8l4 4v12.4H6z"/><path d="M14 3.8v4h4M9 12h6M9 15.5h6"/>"#
        }
        "utilities-terminal-symbolic" => {
            r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2"/><path d="M7 9l3 3-3 3M12.5 15H16"/>"#
        }
        "system-run-symbolic" => {
            r#"<path d="M8 5l8 7-8 7z"/>"#
        }
        "network-workgroup-symbolic" => {
            r#"<circle cx="12" cy="7" r="2.5"/><circle cx="6.5" cy="17" r="2.2"/><circle cx="17.5" cy="17" r="2.2"/><path d="M10.2 8.8 7.8 14.8M13.8 8.8l2.4 6M8.8 17h6.4"/>"#
        }
        "document-edit-symbolic" => {
            r#"<path d="M4 20h4l10.2-10.2a1 1 0 0 0 0-1.4L16 6.2a1 1 0 0 0-1.4 0L4.4 16.4V20z"/><path d="M12.8 8 16 11.2"/>"#
        }
        "drive-harddisk-symbolic" => {
            r#"<path d="M5 6h14l2 4v8H3v-8z"/><path d="M3 10h18"/><circle cx="16.5" cy="14.5" r="1"/>"#
        }
        "folder-symbolic" => {
            r#"<path d="M3.5 7.5a2 2 0 0 1 2-2H10l2 2h6.5a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>"#
        }
        "preferences-desktop-accessibility-symbolic" => {
            r#"<circle cx="12" cy="5" r="1.8"/><path d="M6 9h12M12 6.8V13l-3 7M12 13l3 7"/>"#
        }
        "applications-system-symbolic" => {
            r#"<rect x="4" y="4" width="6" height="6" rx="1.2"/><rect x="14" y="4" width="6" height="6" rx="1.2"/><rect x="4" y="14" width="6" height="6" rx="1.2"/><rect x="14" y="14" width="6" height="6" rx="1.2"/>"#
        }
        "computer-symbolic" => {
            r#"<rect x="3.5" y="4.5" width="17" height="11" rx="1.5"/><path d="M8 19.5h8M12 15.5v4"/>"#
        }
        "input-tablet-symbolic" => {
            r#"<rect x="6" y="3.5" width="12" height="17" rx="2"/><path d="M10 17h4"/>"#
        }
        "phone-symbolic" => {
            r#"<rect x="7" y="3" width="10" height="18" rx="2"/><path d="M10 17.5h4"/>"#
        }
        "help-about-symbolic" => {
            r#"<circle cx="12" cy="12" r="8.5"/><path d="M9.5 9a2.7 2.7 0 0 1 5.1 1c0 1.8-2.6 2.2-2.6 4.2"/><circle cx="12" cy="16.8" r="0.7" fill="{c}" stroke="none"/>"#
        }
        "applications-engineering-symbolic" => {
            r#"<path d="M14.5 5.5a3 3 0 0 0-4 3.8L5 14.8l2.2 2.2 5.5-5.5a3 3 0 0 0 3.8-4l-2.3 2.3-1.7-1.7z"/>"#
        }
        _ => return None,
    })
}

pub fn icon_pixbuf(icon: &str, size: i32, color: &str) -> Option<gtk::gdk_pixbuf::Pixbuf> {
    let body = svg_body(icon)?;
    let body = body.replace("{c}", color);
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
    );
    let loader = PixbufLoader::with_type("svg").ok()?;
    loader.write(svg.as_bytes()).ok()?;
    loader.close().ok()?;
    let pixbuf = loader.pixbuf()?;
    if size == 24 {
        Some(pixbuf)
    } else {
        pixbuf.scale_simple(size, size, InterpType::Bilinear)
    }
}

pub fn icon_image_colored(icon: &str, size: i32, color: &str) -> Image {
    if let Some(pixbuf) = icon_pixbuf(icon, size, color) {
        Image::from_pixbuf(Some(&pixbuf))
    } else {
        Image::from_icon_name(Some(icon), IconSize::LargeToolbar)
    }
}

pub fn icon_image(icon: &str, size: i32) -> Image {
    icon_image_colored(icon, size, icon_color())
}

// ---------------------------------------------------------------------------
// Utilidades de interfaz
// ---------------------------------------------------------------------------

pub fn style_class(widget: &impl IsA<gtk::Widget>, class: &str) {
    widget.style_context().add_class(class);
}

pub fn icon_button(icon: &str, tooltip: &str) -> Button {
    let button = Button::new();
    set_button_icon(&button, icon, tooltip);
    button.set_relief(gtk::ReliefStyle::None);
    button.set_can_focus(false);
    button.style_context().add_class("icon-button");
    button
}

pub fn set_button_icon(button: &Button, icon: &str, tooltip: &str) {
    button.set_image(Some(&icon_image(icon, 20)));
    button.set_tooltip_text(Some(tooltip));
}

pub fn show_window(state: &Rc<RefCell<BrowserWindow>>) {
    if let Some(window) = state.borrow().window.clone() {
        window.show_all();
        window.present();
    }
}

pub fn make_list_scroller() -> (ScrolledWindow, GtkBox) {
    let list = GtkBox::new(gtk::Orientation::Vertical, 4);
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_shadow_type(gtk::ShadowType::None);
    scroll.set_hexpand(true);
    scroll.set_vexpand(true);
    scroll.set_min_content_height(280);
    scroll.add(&list);
    (scroll, list)
}

pub fn clear_container(container: &GtkBox) {
    for child in container.children() {
        container.remove(&child);
    }
}

// ---------------------------------------------------------------------------
// Utilidades de URL y texto
// ---------------------------------------------------------------------------

pub fn is_allowed_scheme(uri: &str) -> bool {
    let scheme = uri
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        scheme.as_str(),
        "http" | "https" | "about" | "data" | "blob" | "file"
    )
}

pub fn normalize_url(input: &str, engine: SearchEngine) -> String {
    let value = input.trim();
    if value.is_empty() {
        return String::new();
    }
    let lower = value.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("about:")
        || lower.starts_with("data:")
        || lower.starts_with("blob:")
        || lower.starts_with("file://")
    {
        value.to_string()
    } else if !value.contains(' ')
        && (value.contains('.') || lower.starts_with("localhost") || value.starts_with('['))
    {
        format!("https://{value}")
    } else {
        engine.search_url(value)
    }
}

pub fn encode_query(input: &str) -> String {
    let mut output = String::new();
    for byte in input.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                output.push(*byte as char);
            }
            b' ' => output.push('+'),
            other => output.push_str(&format!("%{other:02X}")),
        }
    }
    output
}

pub fn host_from_url(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url)
        .trim_start_matches("www.")
        .to_string()
}

pub fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn error_page(uri: &str, message: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Error de carga</title>\
         <style>body{{font-family:sans-serif;background:#0a1a33;color:#e8f1ff;padding:48px;}}\
         a{{color:#60a5fa;}}h1{{font-size:22px;}}</style></head><body>\
         <h1>No se pudo cargar la pagina</h1><p><b>{}</b></p><p>{}</p>\
         <p><a href=\"{}\">Reintentar</a></p></body></html>",
        html_escape(uri),
        html_escape(message),
        html_escape(uri)
    )
}

pub fn sanitize_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c == '\0' {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').to_string();
    if cleaned.is_empty() {
        "descarga".to_string()
    } else {
        cleaned
    }
}

pub fn downloads_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_DOWNLOAD_DIR") {
        let path = PathBuf::from(dir);
        if path.is_absolute() {
            return path;
        }
    }
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return PathBuf::from(".");
    };
    // Respeta la carpeta de descargas configurada por XDG (~/Descargas, etc.).
    if let Ok(raw) = std::fs::read_to_string(home.join(".config/user-dirs.dirs")) {
        for line in raw.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("XDG_DOWNLOAD_DIR=") {
                let value = rest.trim().trim_matches('"');
                let expanded = if let Some(rel) = value.strip_prefix("$HOME/") {
                    Some(home.join(rel))
                } else if value == "$HOME" {
                    Some(home.clone())
                } else {
                    let path = PathBuf::from(value);
                    if path.is_absolute() {
                        Some(path)
                    } else {
                        None
                    }
                };
                if let Some(path) = expanded {
                    return path;
                }
            }
        }
    }
    home.join("Downloads")
}
