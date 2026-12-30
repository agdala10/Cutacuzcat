mod content;
mod dialogs;
mod menu;
mod model;
mod theme;
mod webview;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk;
use gtk::gdk::keys::constants as keys;
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, CssProvider, DrawingArea, Entry, Image, Label, Orientation,
    ScrolledWindow, Separator, Stack, StyleContext, Window, WindowPosition, WindowType,
};
use gtk::gdk_pixbuf::InterpType;
use webkit2gtk::{WebContext, WebViewExt};

use crate::dialogs::*;
use crate::menu::*;
use crate::model::*;
use crate::theme::*;
use crate::webview::*;

const SPLASH_WIDTH: i32 = 900;
const SPLASH_HEIGHT: i32 = 600;
const SPLASH_RADIUS: f64 = 28.0;

fn main() {
    if let Err(error) = run() {
        eprintln!("Error al iniciar Cutacuzcat: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    gtk::init()?;

    let logo_pixbuf = pixbuf_from_bytes(include_bytes!("../assets/logo.png"));
    let splash_pixbuf = pixbuf_from_bytes(include_bytes!("../assets/splash.jpg"));

    if let Some(icon) = logo_pixbuf.scale_simple(64, 64, InterpType::Bilinear) {
        Window::set_default_icon(&icon);
    }

    let saved = load_saved();
    set_current_theme(saved.theme);

    // --- Tema CSS ---
    let provider = CssProvider::new();
    let _ = provider.load_from_data(theme_css(saved.theme).as_bytes());
    if let Some(screen) = gdk::Screen::default() {
        StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    // --- Estado compartido ---
    let default_context = WebContext::default().unwrap_or_else(WebContext::new);
    let shared: SharedRef = Rc::new(RefCell::new(Shared {
        profiles: saved.profiles,
        active_profile: saved.active_profile,
        theme: saved.theme,
        theme_provider: provider,
        home_page: saved.home_page,
        javascript_enabled: saved.javascript_enabled,
        search_engine: saved.search_engine,
        ad_blocker: saved.ad_blocker,
        form_autofill: saved.form_autofill,
        password_manager: saved.password_manager,
        admin_unlocked: false,
        history: saved.history,
        downloads: Vec::new(),
        next_download_id: 1,
        next_tab_id: 1,
        windows: Vec::new(),
        open_windows: 0,
        default_context: default_context.clone(),
        notes: saved.notes,
        addons: saved.addons,
        eq_enabled: saved.eq_enabled,
        eq_preset: saved.eq_preset,
        eq_extra_volume: saved.eq_extra_volume,
        eq_gain: saved.eq_gain,
        eq_bass: saved.eq_bass,
        eq_mid: saved.eq_mid,
        eq_treble: saved.eq_treble,
    }));
    configure_context(&default_context, &shared, false);

    let main_state = create_browser_window(&shared, false);
    let main_window = main_state
        .borrow()
        .window
        .clone()
        .expect("Ventana principal sin crear");

    // --- Splash con esquinas redondeadas ---
    let splash = build_splash(&splash_pixbuf);
    splash.show_all();

    glib::timeout_add_local_once(Duration::from_millis(2200), move || {
        splash.close();
        main_window.show_all();
        main_window.present();
    });

    gtk::main();
    let _ = main_state;
    Ok(())
}

// ---------------------------------------------------------------------------
// Creacion de ventanas (normal o privada)
// ---------------------------------------------------------------------------


fn setup_addons_indicator(state: &Rc<RefCell<BrowserWindow>>, button: &Button) {
    let st_click = state.clone();
    let btn = button.clone();
    button.connect_clicked(move |_| {
        let (shared, window) = {
            let s = st_click.borrow();
            (s.shared.clone(), s.window.clone())
        };
        if let Some(window) = window {
            crate::dialogs::open_addons_dialog(&shared, &window);
        }
    });

    let st2 = state.clone();
    let btn2 = btn.clone();
    glib::timeout_add_local(Duration::from_millis(1000), move || {
        let (count, names) = {
            let s = st2.borrow();
            let shared = s.shared.borrow();
            let enabled: Vec<String> = shared.addons.iter().filter(|a| a.enabled).map(|a| a.name.clone()).collect();
            (enabled.len(), enabled)
        };
        btn2.set_visible(count > 0);
        if count > 0 {
            btn2.set_tooltip_text(Some(&format!("Complementos activos ({}): {}", count, names.join(", "))));
        }
        glib::ControlFlow::Continue
    });
}

fn setup_download_indicator(state: &Rc<RefCell<BrowserWindow>>, indicator: &DrawingArea) {
    indicator.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    indicator.set_has_window(true);
    let st_click = state.clone();
    indicator.connect_button_press_event(move |_, _| {
        let (shared, window) = {
            let s = st_click.borrow();
            (s.shared.clone(), s.window.clone())
        };
        if let Some(window) = window {
            crate::dialogs::open_downloads_dialog(&shared, &window);
        }
        glib::Propagation::Stop
    });

    let st = state.clone();
    let ind = indicator.clone();
    indicator.connect_draw(move |_, cr| {
        let (fraction, active, done, failed) = {
            let s = st.borrow();
            let shared = s.shared.borrow();
            if let Some(entry) = shared.downloads.iter().rev().find(|d| d.status == DownloadStatus::Active || d.status == DownloadStatus::Finished || matches!(d.status, DownloadStatus::Failed(_))) {
                let total = entry.total.max(1);
                let frac = if entry.total > 0 { (entry.received as f64 / total as f64).clamp(0.0, 1.0) } else { 0.0 };
                let active = entry.status == DownloadStatus::Active;
                let done = entry.status == DownloadStatus::Finished;
                let failed = matches!(entry.status, DownloadStatus::Failed(_));
                (frac, active, done, failed)
            } else {
                (0.0, false, false, false)
            }
        };

        let w = ind.allocated_width() as f64;
        let h = ind.allocated_height() as f64;
        let cx = w / 2.0;
        let cy = h / 2.0;
        let r = (w.min(h) / 2.0) - 3.0;

        let dark = crate::model::is_dark_theme();
        // Colors by theme:
        // Light: icon/ring base black, progress while loading blue
        // Dark: progress/ring green, icon white
        let (ring_bg, progress_color, icon_color) = if failed {
            ((0.8, 0.2, 0.2, 0.25), (0.9, 0.3, 0.3, 1.0), (0.9, 0.3, 0.3, 1.0))
        } else if dark {
            ((0.45, 0.85, 0.45, 0.25), (0.55, 0.95, 0.55, 1.0), (1.0, 1.0, 1.0, 1.0))
        } else {
            // light theme: black base, blue while loading
            let prog = if active { (0.20, 0.55, 0.95, 1.0) } else { (0.15, 0.45, 0.85, 1.0) };
            ((0.1, 0.1, 0.1, 0.20), prog, (0.05, 0.05, 0.05, 1.0))
        };

        // background ring
        cr.set_line_width(3.0);
        cr.set_source_rgba(ring_bg.0, ring_bg.1, ring_bg.2, ring_bg.3);
        cr.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
        let _ = cr.stroke();

        // progress ring
        cr.set_source_rgba(progress_color.0, progress_color.1, progress_color.2, progress_color.3);
        cr.set_line_width(3.2);
        let start = -std::f64::consts::PI / 2.0;
        let end = start + (std::f64::consts::PI * 2.0 * if done { 1.0 } else { fraction });
        if done || fraction > 0.0 || active {
            cr.arc(cx, cy, r, start, end.max(start + 0.01));
            let _ = cr.stroke();
        }

        // download arrow icon in middle
        cr.set_source_rgba(icon_color.0, icon_color.1, icon_color.2, icon_color.3);
        cr.set_line_width(1.8);
        // arrow shaft
        cr.move_to(cx, cy - 6.0);
        cr.line_to(cx, cy + 4.0);
        let _ = cr.stroke();
        // arrow head
        cr.move_to(cx - 4.0, cy + 1.0);
        cr.line_to(cx, cy + 5.5);
        cr.line_to(cx + 4.0, cy + 1.0);
        let _ = cr.stroke();
        // tray
        cr.move_to(cx - 5.0, cy + 7.0);
        cr.line_to(cx + 5.0, cy + 7.0);
        let _ = cr.stroke();

        // percent text small (only when active)
        if active && fraction > 0.0 {
            cr.set_font_size(7.0);
            let pct = format!("{}%", (fraction * 100.0).round() as i32);
            let ext = cr.text_extents(&pct).unwrap();
            cr.set_source_rgba(icon_color.0, icon_color.1, icon_color.2, icon_color.3);
            cr.move_to(cx - ext.width() / 2.0, cy + 1.0);
            let _ = cr.show_text(&pct);
        }

        // hide when nothing relevant? we keep visible but subtle
        let _ = (active, done, failed);
        glib::Propagation::Proceed
    });

    // periodic refresh
    let st2 = state.clone();
    let ind2 = indicator.clone();
    glib::timeout_add_local(Duration::from_millis(500), move || {
        let (has, active) = {
            let s = st2.borrow();
            let shared = s.shared.borrow();
            let has = !shared.downloads.is_empty();
            let active = shared.downloads.iter().any(|d| d.status == DownloadStatus::Active);
            (has, active)
        };
        ind2.set_visible(has);
        if has {
            ind2.queue_draw();
            if active {
                ind2.set_tooltip_text(Some("Descargando..."));
            } else {
                ind2.set_tooltip_text(Some("Descargas completadas"));
            }
        }
        glib::ControlFlow::Continue
    });
}
pub(crate) fn create_browser_window(
    shared: &SharedRef,
    is_private: bool,
) -> Rc<RefCell<BrowserWindow>> {
    let (theme, javascript_enabled, active_profile_name, admin_unlocked, home_page, search_engine) = {
        let s = shared.borrow();
        let name = s
            .profiles
            .get(s.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Personal".to_string());
        (
            s.theme,
            s.javascript_enabled,
            name,
            s.admin_unlocked,
            s.home_page.clone(),
            s.search_engine,
        )
    };

    let window = Window::new(WindowType::Toplevel);
    window.set_title(if is_private {
        "Ventana privada — Cutacuzcat"
    } else {
        "Cutacuzcat Browser"
    });
    if let Some(icon) = pixbuf_from_bytes(include_bytes!("../assets/logo.png")).scale_simple(128, 128, InterpType::Bilinear) {
        window.set_icon(Some(&icon));
    }
    window.set_icon_name(Some("cutacuzcat"));
    window.set_default_size(1240, 740);
    window.set_size_request(880, 560);
    window.set_position(WindowPosition::Center);

    // --- Pestanas (estilo Firefox) ---
    let tab_strip = GtkBox::new(Orientation::Horizontal, 2);
    style_class(&tab_strip, "tab-strip");
    let tab_scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    tab_scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
    tab_scroll.set_shadow_type(gtk::ShadowType::None);
    tab_scroll.set_hexpand(true);
    tab_scroll.add(&tab_strip);

    let new_tab_button = icon_button("tab-new-symbolic", "Nueva pestaña (Ctrl+T)");
    style_class(&new_tab_button, "new-tab-button");

    let tab_bar = GtkBox::new(Orientation::Horizontal, 4);
    style_class(&tab_bar, "tab-bar");
    tab_bar.pack_start(&tab_scroll, true, true, 0);
    tab_bar.pack_start(&new_tab_button, false, false, 0);

    // --- Barra de herramientas con iconos ---
    let logo_pixbuf = pixbuf_from_bytes(include_bytes!("../assets/logo.png"));
    let logo_small = logo_pixbuf.scale_simple(28, 28, InterpType::Bilinear);
    let logo_image = Image::from_pixbuf(logo_small.as_ref());
    let brand = Label::new(Some(if is_private {
        "Cutacuzcat · Privada"
    } else {
        "Cutacuzcat"
    }));
    style_class(&brand, "brand");

    let back_button = icon_button("go-previous-symbolic", "Atras (Alt+Izquierda)");
    let forward_button = icon_button("go-next-symbolic", "Adelante (Alt+Derecha)");
    let reload_button = icon_button("view-refresh-symbolic", "Recargar (F5)");
    let home_button = icon_button("go-home-symbolic", "Pagina de inicio");

    let url_entry = Entry::new();
    url_entry.set_placeholder_text(Some(&search_engine.placeholder()));
    url_entry.set_hexpand(true);
    url_entry.set_width_chars(30);
    url_entry.set_activates_default(false);
    style_class(&url_entry, "url-entry");

    let go_button = icon_button("go-jump-symbolic", "Ir");
    let star_button = icon_button("non-starred-symbolic", "Anadir marcador");

    let profiles_button = icon_button("system-users-symbolic", "Perfiles de usuario");
    let theme_button = icon_button(theme_icon(theme), theme_tooltip(theme));
    let admin_button = icon_button(
        if admin_unlocked {
            "unlock-symbolic"
        } else {
            "system-lock-screen-symbolic"
        },
        "Administrador",
    );
    let settings_button = icon_button("preferences-system-symbolic", "Configuracion");
    let hamburger_button = icon_button("open-menu-symbolic", "Menu");
    let addons_button = Button::with_label("🧩");
    addons_button.set_tooltip_text(Some("Complementos activos"));
    addons_button.set_relief(gtk::ReliefStyle::None);
    addons_button.set_can_focus(false);
    addons_button.style_context().add_class("icon-button");
    addons_button.set_visible(false);
    let download_indicator = DrawingArea::new();
    download_indicator.set_size_request(34, 34);
    download_indicator.set_tooltip_text(Some("Descargas"));
    download_indicator.set_visible(false);

    let ai_indicator = Label::new(None);
    ai_indicator.set_markup("<span foreground='#39d98a'>●</span>");
    ai_indicator.set_tooltip_text(Some("NovaShield IA: lista (verde=lista, rojo=trabajando, ámbar=examinando) "));

    let toolbar = GtkBox::new(Orientation::Horizontal, 6);
    style_class(&toolbar, "toolbar");
    if is_private {
        style_class(&toolbar, "private");
    }
    toolbar.pack_start(&logo_image, false, false, 0);
    toolbar.pack_start(&brand, false, false, 4);
    toolbar.pack_start(&ai_indicator, false, false, 4);
    toolbar.pack_start(&back_button, false, false, 0);
    toolbar.pack_start(&forward_button, false, false, 0);
    toolbar.pack_start(&reload_button, false, false, 0);
    toolbar.pack_start(&home_button, false, false, 0);
    toolbar.pack_start(&url_entry, true, true, 2);
    toolbar.pack_start(&go_button, false, false, 0);
    toolbar.pack_start(&star_button, false, false, 0);
    toolbar.pack_start(&Separator::new(Orientation::Vertical), false, false, 4);
    toolbar.pack_start(&profiles_button, false, false, 0);
    toolbar.pack_start(&theme_button, false, false, 0);
    toolbar.pack_start(&admin_button, false, false, 0);
    toolbar.pack_start(&settings_button, false, false, 0);
    toolbar.pack_start(&addons_button, false, false, 0);
    toolbar.pack_start(&download_indicator, false, false, 0);
    toolbar.pack_start(&hamburger_button, false, false, 0);

    // --- Barra de marcadores ---
    let bookmarks_bar = GtkBox::new(Orientation::Horizontal, 2);
    style_class(&bookmarks_bar, "bookmarks-bar");
    let bookmarks_scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    bookmarks_scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
    bookmarks_scroll.set_shadow_type(gtk::ShadowType::None);
    bookmarks_scroll.set_min_content_height(38);
    bookmarks_scroll.add(&bookmarks_bar);

    // --- Barra de busqueda en la pagina (oculta hasta Ctrl+F / menu) ---
    let find_bar = GtkBox::new(Orientation::Horizontal, 6);
    style_class(&find_bar, "find-bar");
    find_bar.set_no_show_all(true);
    let find_entry = Entry::new();
    find_entry.set_placeholder_text(Some("Buscar en la página"));
    find_entry.set_width_chars(26);
    let find_label = Label::new(Some(""));
    style_class(&find_label, "dim");
    let find_prev_button = icon_button("go-up-symbolic", "Anterior (Mayús+Intro)");
    let find_next_button = icon_button("go-down-symbolic", "Siguiente (Intro)");
    let find_close_button = icon_button("window-close-symbolic", "Cerrar busqueda (Esc)");
    find_bar.pack_start(&find_entry, false, false, 0);
    find_bar.pack_start(&find_prev_button, false, false, 0);
    find_bar.pack_start(&find_next_button, false, false, 0);
    find_bar.pack_start(&find_label, false, false, 0);
    find_bar.pack_end(&find_close_button, false, false, 0);

    // --- Contenido de pestanas ---
    let stack = Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    // --- Barra de estado (sin estado de admin) ---
    let status_bar = GtkBox::new(Orientation::Horizontal, 8);
    style_class(&status_bar, "status-bar");
    let profile_text = if is_private {
        format!("Perfil: {active_profile_name} · Ventana privada")
    } else {
        format!("Perfil: {active_profile_name}")
    };
    let profile_label = Label::new(Some(&profile_text));
    profile_label.set_halign(Align::Start);
    let js_label = Label::new(Some(if javascript_enabled {
        "JavaScript seguro: activado"
    } else {
        "JavaScript seguro: desactivado"
    }));
    js_label.set_halign(Align::End);
    status_bar.pack_start(&profile_label, false, false, 0);
    status_bar.pack_end(&js_label, false, false, 0);

    // --- Contenedor principal ---
    let root = GtkBox::new(Orientation::Vertical, 0);
    root.pack_start(&tab_bar, false, false, 0);
    root.pack_start(&toolbar, false, false, 0);
    root.pack_start(&bookmarks_scroll, false, false, 0);
    root.pack_start(&find_bar, false, false, 0);
    root.pack_start(&stack, true, true, 0);
    root.pack_start(&status_bar, false, false, 0);
    window.add(&root);

    let browser_context = if is_private {
        let context = WebContext::new_ephemeral();
        configure_context(&context, shared, true);
        Some(context)
    } else {
        None
    };

    let state = Rc::new(RefCell::new(BrowserWindow {
        window: Some(window.clone()),
        is_private,
        browser_context,
        ui: None,
        tabs: Vec::new(),
        active_tab: 0,
        shared: shared.clone(),
        menu: None,
    }));

    let ui = Ui {
        tab_strip,
        stack,
        new_tab_button: new_tab_button.clone(),
        hamburger_button: hamburger_button.clone(),
        url_entry,
        bookmarks_bar,
        profile_label,
        js_label,
        back_button,
        forward_button,
        reload_button,
        home_button,
        go_button,
        star_button,
        profiles_button,
        theme_button,
        admin_button,
        settings_button,
        find_bar,
        find_entry,
        find_label,
        find_prev_button,
        find_next_button,
        find_close_button,
        download_indicator: download_indicator.clone(),
        addons_button: addons_button.clone(),
        ai_indicator: ai_indicator.clone(),
        toolbar: toolbar.clone(),
        tab_bar: tab_bar.clone(),
        status_bar: status_bar.clone(),
    };
    {
        let mut s = state.borrow_mut();
        s.ui = Some(ui.clone());
    }

    setup_download_indicator(&state, &ui.download_indicator);
    setup_addons_indicator(&state, &ui.addons_button);

    {
        let mut s = shared.borrow_mut();
        s.open_windows += 1;
        s.windows.push(Rc::downgrade(&state));
    }

    connect_window_lifecycle(&state, &window);
    connect_window_shortcuts(&state, &window);
    connect_buttons(&state, &ui, &new_tab_button, &hamburger_button);
    connect_find_bar(&state, &ui);

    rebuild_bookmarks(&state);
    update_profile_label(&state);
    update_js_label(&state);

    // Primera pestana con la pagina de inicio.
    create_tab(&state, Some(&home_page));

    state
}

// ---------------------------------------------------------------------------
// Botones de la barra de herramientas y barra de busqueda
// ---------------------------------------------------------------------------

fn connect_buttons(
    state: &Rc<RefCell<BrowserWindow>>,
    ui: &Ui,
    new_tab_button: &Button,
    hamburger_button: &Button,
) {
    {
        let st = state.clone();
        ui.back_button.connect_clicked(move |_| {
            if let Some(webview) = active_webview(&st) {
                webview.go_back();
            }
        });
    }
    {
        let st = state.clone();
        ui.forward_button.connect_clicked(move |_| {
            if let Some(webview) = active_webview(&st) {
                webview.go_forward();
            }
        });
    }
    {
        let st = state.clone();
        ui.reload_button.connect_clicked(move |_| {
            if let Some(webview) = active_webview(&st) {
                webview.reload();
            }
        });
    }
    {
        let st = state.clone();
        ui.home_button.connect_clicked(move |_| {
            let home = st.borrow().shared.borrow().home_page.clone();
            if let Some(webview) = active_webview(&st) {
                webview.load_uri(&home);
            }
        });
    }
    {
        let st = state.clone();
        let entry = ui.url_entry.clone();
        ui.go_button.connect_clicked(move |_| {
            let text = entry.text().to_string();
            navigate(&st, &text);
        });
    }
    {
        let st = state.clone();
        let entry = ui.url_entry.clone();
        ui.url_entry.connect_activate(move |_| {
            let text = entry.text().to_string();
            navigate(&st, &text);
        });
    }
    {
        let st = state.clone();
        ui.star_button.connect_clicked(move |_| {
            toggle_bookmark(&st);
        });
    }
    {
        let st = state.clone();
        ui.profiles_button.connect_clicked(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                open_profiles_dialog(&shared, &window);
            }
        });
    }
    {
        let st = state.clone();
        ui.theme_button.connect_clicked(move |_| {
            let shared = st.borrow().shared.clone();
            let next = match shared.borrow().theme {
                ThemeMode::Dark => ThemeMode::Light,
                ThemeMode::Light => ThemeMode::Dark,
            };
            set_theme(&shared, next);
        });
    }
    {
        let st = state.clone();
        ui.admin_button.connect_clicked(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                open_admin_dialog(&shared, &window);
            }
        });
    }
    {
        let st = state.clone();
        ui.settings_button.connect_clicked(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                open_settings_dialog(&shared, &window);
            }
        });
    }
    {
        let st = state.clone();
        new_tab_button.connect_clicked(move |_| {
            create_tab(&st, None);
        });
    }
    {
        let st = state.clone();
        let button = hamburger_button.clone();
        hamburger_button.connect_clicked(move |_| {
            popup_main_menu(&st, &button);
        });
    }
}

fn connect_find_bar(state: &Rc<RefCell<BrowserWindow>>, ui: &Ui) {
    {
        let st = state.clone();
        ui.find_entry.connect_changed(move |_| find_run(&st));
    }
    {
        let st = state.clone();
        ui.find_entry.connect_activate(move |_| find_step(&st, false));
    }
    {
        let st = state.clone();
        ui.find_entry.connect_key_press_event(move |_, event| {
            let keyval = event.keyval();
            if keyval == keys::Escape {
                hide_find_bar(&st);
                return glib::Propagation::Stop;
            }
            if (keyval == keys::Return || keyval == keys::KP_Enter)
                && event.state().contains(gdk::ModifierType::SHIFT_MASK)
            {
                find_step(&st, true);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    {
        let st = state.clone();
        ui.find_prev_button.connect_clicked(move |_| find_step(&st, true));
    }
    {
        let st = state.clone();
        ui.find_next_button.connect_clicked(move |_| find_step(&st, false));
    }
    {
        let st = state.clone();
        ui.find_close_button.connect_clicked(move |_| {
            hide_find_bar(&st);
        });
    }
}

// ---------------------------------------------------------------------------
// Ciclo de vida de la ventana (limpieza y salida al cerrar la ultima)
// ---------------------------------------------------------------------------

fn connect_window_lifecycle(state: &Rc<RefCell<BrowserWindow>>, window: &Window) {
    let st = state.clone();
    window.connect_destroy(move |_| {
        let (ui, tabs) = {
            let mut s = st.borrow_mut();
            s.window = None;
            s.menu = None;
            (s.ui.take(), std::mem::take(&mut s.tabs))
        };
        for tab in &tabs {
            tab.webview.stop_loading();
        }
        drop(tabs);
        drop(ui);

        let shared = st.borrow().shared.clone();
        let quit = {
            let mut s = shared.borrow_mut();
            s.open_windows = s.open_windows.saturating_sub(1);
            s.open_windows == 0
        };
        if quit {
            gtk::main_quit();
        }
    });
}

// ---------------------------------------------------------------------------
// Splash con esquinas redondeadas
// ---------------------------------------------------------------------------

fn build_splash(splash_pixbuf: &gtk::gdk_pixbuf::Pixbuf) -> Window {
    let window = Window::new(WindowType::Toplevel);
    window.set_widget_name("splash");
    window.set_decorated(false);
    window.set_resizable(false);
    window.set_position(WindowPosition::Center);
    window.set_default_size(SPLASH_WIDTH, SPLASH_HEIGHT);
    window.set_size_request(SPLASH_WIDTH, SPLASH_HEIGHT);
    window.set_skip_taskbar_hint(true);
    window.set_keep_above(true);
    window.set_type_hint(gdk::WindowTypeHint::Splashscreen);
    window.set_app_paintable(true);

    if let Some(screen) = WidgetExt::screen(&window) {
        if let Some(visual) = screen.rgba_visual() {
            window.set_visual(Some(&visual));
        }
    }

    let area = DrawingArea::new();
    area.set_size_request(SPLASH_WIDTH, SPLASH_HEIGHT);
    let pixbuf = splash_pixbuf.clone();

    area.connect_draw(move |_, cr| {
        let width = f64::from(SPLASH_WIDTH);
        let height = f64::from(SPLASH_HEIGHT);
        let radius = SPLASH_RADIUS;
        let pi = std::f64::consts::PI;

        // Contorno redondeado.
        cr.new_sub_path();
        cr.arc(width - radius, radius, radius, -pi / 2.0, 0.0);
        cr.arc(width - radius, height - radius, radius, 0.0, pi / 2.0);
        cr.arc(radius, height - radius, radius, pi / 2.0, pi);
        cr.arc(radius, radius, radius, pi, 3.0 * pi / 2.0);
        cr.close_path();

        // Fondo azul oscuro por si la imagen tiene transparencia.
        cr.set_source_rgb(10.0 / 255.0, 26.0 / 255.0, 51.0 / 255.0);
        let _ = cr.fill_preserve();
        cr.clip();

        // Imagen del splash recortada a las esquinas redondeadas.
        cr.set_source_pixbuf(&pixbuf, 0.0, 0.0);
        let _ = cr.paint();

        glib::Propagation::Stop
    });

    window.add(&area);
    window
}

fn pixbuf_from_bytes(data: &'static [u8]) -> gtk::gdk_pixbuf::Pixbuf {
    let loader = gtk::gdk_pixbuf::PixbufLoader::new();
    loader.write(data).expect("No se pudo leer la imagen");
    loader.close().expect("No se pudo cerrar la imagen");
    loader.pixbuf().expect("Imagen no valida")
}
