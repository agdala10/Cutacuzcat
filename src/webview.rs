use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{pango, Box as GtkBox, Button, Label, Orientation, ReliefStyle};
use webkit2gtk::{
    CacheModel, DownloadExt, FindControllerExt, FindOptions, LoadEvent, NavigationPolicyDecision,
    NavigationPolicyDecisionExt, PermissionRequest, PermissionRequestExt, PolicyDecisionExt,
    PolicyDecisionType, PrintOperation, PrintOperationExt, ResponsePolicyDecision,
    ResponsePolicyDecisionExt, Settings, SettingsExt, URIRequestExt, URIResponseExt,
    UserContentManager, WebContext, WebContextExt, WebInspectorExt, WebView, WebViewExt,
};

use crate::content;
use crate::model::*;
use std::sync::{Mutex, OnceLock};

fn shield() -> &'static Mutex<nova_shield::ShieldCore> {
    static S: OnceLock<Mutex<nova_shield::ShieldCore>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(nova_shield::ShieldCore::default()))
}
fn nova_shield_block(url: &str) -> bool {
    if let Ok(mut s) = shield().lock() {
        let d = s.evaluate_url(url);
        if d.blocked {
            println!("[NovaShield] {}", d.reason);
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Configuracion de WebKit (JavaScript seguro y poca memoria)
// ---------------------------------------------------------------------------

pub fn configure_settings(settings: &Settings, javascript_enabled: bool) {
    // JavaScript seguro: activado por defecto, aislado por el sandbox de WebKit.
    settings.set_enable_javascript(javascript_enabled);
    settings.set_enable_javascript_markup(javascript_enabled);
    // Necesario para Inspector/Consola/Depurador/etc. (solo se abre desde el menu).
    settings.set_enable_developer_extras(true);
    // WebGL/juegos
    settings.set_enable_webgl(true);
    settings.set_enable_webaudio(true);
    settings.set_enable_media_stream(true);
    settings.set_enable_media(true);
    settings.set_enable_mediasource(true);
    settings.set_enable_html5_local_storage(true);
    settings.set_enable_html5_database(true);
    settings.set_enable_offline_web_application_cache(false);
    settings.set_enable_page_cache(true);
    settings.set_enable_dns_prefetching(true);
    settings.set_enable_write_console_messages_to_stdout(false);
    settings.set_enable_smooth_scrolling(true);
    settings.set_javascript_can_open_windows_automatically(false);
    settings.set_allow_file_access_from_file_urls(true);
    settings.set_allow_universal_access_from_file_urls(true);
    settings.set_enable_back_forward_navigation_gestures(true);
    // Aceleración (mejor para WebGL/juegos cuando está disponible)
    settings.set_hardware_acceleration_policy(webkit2gtk::HardwareAccelerationPolicy::Always);
}

pub fn configure_context(context: &WebContext, shared: &SharedRef, private: bool) {
    // Menos memoria: cache minima.
    context.set_cache_model(CacheModel::DocumentViewer);

    let shared_dl = shared.clone();
    context.connect_download_started(move |_, download| {
        let suggested = download
            .response()
            .and_then(|response| response.suggested_filename())
            .map(|name| name.to_string())
            .or_else(|| {
                // Al iniciar una descarga manual la respuesta aun no ha
                // llegado: usa el nombre del archivo de la URL pedida.
                download
                    .request()
                    .and_then(|request| request.uri())
                    .and_then(|uri| {
                        uri.split(['?', '#'])
                            .next()
                            .and_then(|path| path.rsplit('/').next())
                            .map(|name| name.to_string())
                    })
                    .filter(|name| !name.is_empty())
            })
            .unwrap_or_else(|| "descarga".to_string());
        let total = download
            .response()
            .map(|response| response.content_length())
            .unwrap_or(0);
        let name = sanitize_file_name(&suggested);
        let dir = downloads_dir();
        let _ = std::fs::create_dir_all(&dir);
        let mut destination = dir.join(&name);
        if destination.exists() {
            let stem = destination
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("descarga")
                .to_string();
            let extension = destination
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| format!(".{s}"))
                .unwrap_or_default();
            for index in 1..1000 {
                let candidate = dir.join(format!("{stem} ({index}){extension}"));
                if !candidate.exists() {
                    destination = candidate;
                    break;
                }
            }
        }
        download.set_destination(&destination.to_string_lossy());
        let id = {
            let mut s = shared_dl.borrow_mut();
            let id = s.next_download_id;
            s.next_download_id += 1;
            s.downloads.push(DownloadEntry {
                id,
                filename: name.clone(),
                path: destination.to_string_lossy().to_string(),
                status: DownloadStatus::Active,
                received: 0,
                total,
                private,
            });
            id
        };
        {
            let sh = shared_dl.clone();
            download.connect_received_data(move |_, length| {
                let mut s = sh.borrow_mut();
                if let Some(entry) = s.downloads.iter_mut().find(|e| e.id == id) {
                    entry.received = entry.received.saturating_add(length);
                }
            });
        }
        {
            let sh = shared_dl.clone();
            download.connect_finished(move |_| {
                let mut s = sh.borrow_mut();
                if let Some(entry) = s.downloads.iter_mut().find(|e| e.id == id) {
                    entry.status = DownloadStatus::Finished;
                }
            });
        }
        {
            let sh = shared_dl.clone();
            download.connect_failed(move |_, error| {
                let mut s = sh.borrow_mut();
                if let Some(entry) = s.downloads.iter_mut().find(|e| e.id == id) {
                    entry.status = DownloadStatus::Failed(error.message().to_string());
                }
            });
        }
    });
}

// ---------------------------------------------------------------------------
// Pestanas
// ---------------------------------------------------------------------------

pub fn create_tab(state: &Rc<RefCell<BrowserWindow>>, url: Option<&str>) {
    let (shared, context) = {
        let s = state.borrow();
        (s.shared.clone(), s.browser_context.clone())
    };
    let (js_enabled, home, tab_id) = {
        let mut sh = shared.borrow_mut();
        let id = sh.next_tab_id;
        sh.next_tab_id += 1;
        (sh.javascript_enabled, sh.home_page.clone(), id)
    };

    // Cada pestana tiene su propio gestor de contenido para inyectar los
    // scripts de autocompletado y bloqueo de anuncios.
    let manager = UserContentManager::new();
    let webview = if let Some(ctx) = &context {
        WebView::builder()
            .web_context(ctx)
            .user_content_manager(&manager)
            .build()
    } else {
        let ctx = shared.borrow().default_context.clone();
        WebView::builder()
            .web_context(&ctx)
            .user_content_manager(&manager)
            .build()
    };
    webview.set_hexpand(true);
    webview.set_vexpand(true);
    let settings = WebViewExt::settings(&webview).expect("WebKit sin ajustes");
    configure_settings(&settings, js_enabled);

    // Etiqueta de la pestana (estilo Firefox: titulo + boton de cerrar).
    let title_label = Label::new(Some("Nueva pestaña"));
    title_label.set_ellipsize(pango::EllipsizeMode::End);
    title_label.set_max_width_chars(20);
    title_label.set_xalign(0.0);

    let main_button = Button::new();
    main_button.set_relief(ReliefStyle::None);
    main_button.set_can_focus(false);
    main_button.add(&title_label);
    style_class(&main_button, "tab-main");

    let close_button = Button::new();
    close_button.set_relief(ReliefStyle::None);
    close_button.set_can_focus(false);
    close_button.set_image(Some(&icon_image_colored(
        "window-close-symbolic",
        14,
        icon_color(),
    )));
    close_button.set_tooltip_text(Some("Cerrar pestaña"));
    style_class(&close_button, "tab-close");

    let tab_box = GtkBox::new(Orientation::Horizontal, 0);
    style_class(&tab_box, "tab");
    tab_box.pack_start(&main_button, true, true, 0);
    tab_box.pack_start(&close_button, false, false, 0);

    let stack_name = format!("tab-{tab_id}");

    content::setup_tab_content(state, tab_id, &manager);
    connect_tab_webview(state, tab_id, &webview, &title_label);

    {
        let st = state.clone();
        main_button.connect_clicked(move |_| {
            if let Some(index) = find_tab_index(&st, tab_id) {
                select_tab(&st, index);
            }
        });
    }
    {
        let st = state.clone();
        close_button.connect_clicked(move |_| {
            close_tab(&st, tab_id);
        });
    }

    let Some(ui) = get_ui(state) else { return };

    ui.stack.add_named(&webview, &stack_name);
    webview.show();
    ui.tab_strip.pack_start(&tab_box, false, false, 0);
    tab_box.show_all();

    let new_index = {
        let mut s = state.borrow_mut();
        s.tabs.push(Tab {
            id: tab_id,
            webview: webview.clone(),
            settings,
            content_manager: manager,
            stack_name,
            tab_box,
            title_label,
            close_button,
            title: String::new(),
        });
        let index = s.tabs.len() - 1;
        s.active_tab = index;
        index
    };
    select_tab(state, new_index);

    let target = url
        .map(|u| u.to_string())
        .unwrap_or_else(|| home.clone());
    if !target.trim().is_empty() {
        webview.load_uri(&target);
    }
}

fn connect_tab_webview(
    state: &Rc<RefCell<BrowserWindow>>,
    tab_id: u64,
    webview: &WebView,
    title_label: &Label,
) {
    // Seguridad: denegar todas las peticiones de permisos (camara, microfono,
    // ubicacion, notificaciones, etc.).
    webview.connect_permission_request(|_, request: &PermissionRequest| {
        request.deny();
        true
    });

    // Fullscreen de video/contenido (no solo ventana).
    {
        let st = state.clone();
        webview.connect_enter_fullscreen(move |_wv| {
            let s = st.borrow();
            if let Some(ui) = &s.ui {
                ui.toolbar.set_visible(false);
                ui.tab_bar.set_visible(false);
                ui.bookmarks_bar.set_visible(false);
                ui.status_bar.set_visible(false);
                ui.find_bar.set_visible(false);
            }
            if let Some(win) = &s.window {
                win.fullscreen();
            }
            true
        });
    }
    {
        let st = state.clone();
        webview.connect_leave_fullscreen(move |_wv| {
            let s = st.borrow();
            if let Some(win) = &s.window { win.unfullscreen(); }
            if let Some(ui) = &s.ui {
                ui.toolbar.set_visible(true);
                ui.tab_bar.set_visible(true);
                ui.bookmarks_bar.set_visible(true);
                ui.status_bar.set_visible(true);
            }
            true
        });
    }

    // Seguridad: permitir solo esquemas seguros. Los enlaces que piden una
    // ventana nueva (target=_blank) se abren como pestana nueva.
    {
        let st = state.clone();
        webview.connect_decide_policy(move |view, decision, decision_type| match decision_type {
            PolicyDecisionType::NavigationAction => {
                if let Some(navigation) = decision.downcast_ref::<NavigationPolicyDecision>() {
                    if let Some(action) = navigation.navigation_action() {
                        if let Some(request) = action.request() {
                            let uri = request
                                .uri()
                                .map(|uri| uri.to_string())
                                .unwrap_or_default();
                            if !is_allowed_scheme(&uri) {
                                decision.ignore();
                                return true;
                            }
                            let ad_block = {
                                let s = st.borrow();
                                s.shared.borrow().ad_blocker
                            };
                            if ad_block && content::is_blocked_ad_url(&uri) {
                                // Permite la navegacion principal del usuario, pero
                                // bloquea subrecursos/redirecciones de anuncios.
                                if !action.is_user_gesture() {
                                    decision.ignore();
                                    return true;
                                }
                            }
                            // NovaShield (3 micro-IA): bloquea ads/video-ads/malware/spyware
                            if nova_shield_block(&uri) && !action.is_user_gesture() {
                                decision.ignore();
                                return true;
                            }
                        }
                    }
                }
                false
            }
            PolicyDecisionType::Response => {
                if let Some(response) = decision.downcast_ref::<ResponsePolicyDecision>() {
                    let mut uri = String::new();
                    if let Some(request) = response.request() {
                        if let Some(value) = request.uri() {
                            uri = value.to_string();
                        }
                    }
                    if !uri.is_empty() && !is_allowed_scheme(&uri) {
                        decision.ignore();
                        return true;
                    }
                    let ad_block = {
                        let s = st.borrow();
                        s.shared.borrow().ad_blocker
                    };
                    if ad_block && !uri.is_empty() && content::is_blocked_ad_url(&uri) {
                        decision.ignore();
                        return true;
                    }
                    // NovaShield (3 micro-IA)
                    if !uri.is_empty() && nova_shield_block(&uri) {
                        // Bloqueo sigiloso: ignorar recurso.
                        decision.ignore();
                        return true;
                    }
                    if !response.is_mime_type_supported() {
                        let is_pdf = uri.to_lowercase().contains(".pdf")
                            || response.response().and_then(|r| r.mime_type()).map(|m| m.to_string().to_lowercase().contains("pdf")).unwrap_or(false);
                        if is_pdf && !uri.is_empty() {
                            // Abrir PDF con visor PDF.js local (offline) si existe, o fallback web.
                            let mut viewer = format!("https://mozilla.github.io/pdf.js/web/viewer.html?file={}", gtk::glib::Uri::escape_string(&uri, None, true));
                            let candidates = [
                                std::path::PathBuf::from("/usr/share/cutacuzcat/pdfjs/web/viewer.html"),
                                std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("../share/cutacuzcat/pdfjs/web/viewer.html"))).unwrap_or_default(),
                                std::path::PathBuf::from("assets/pdfjs/web/viewer.html"),
                            ];
                            for c in candidates {
                                if c.is_file() {
                                    let path = c.canonicalize().unwrap_or(c);
                                    let base = format!("file://{}", path.to_string_lossy());
                                    viewer = format!("{}?file={}", base, gtk::glib::Uri::escape_string(&uri, None, true));
                                    break;
                                }
                            }
                            decision.ignore();
                            view.load_uri(&viewer);
                            return true;
                        }
                        decision.ignore();
                        if !uri.is_empty() {
                            view.download_uri(&uri);
                        }
                        return true;
                    }
                }
                false
            }
            PolicyDecisionType::NewWindowAction => {
                let mut uri = String::new();
                if let Some(navigation) = decision.downcast_ref::<NavigationPolicyDecision>() {
                    if let Some(action) = navigation.navigation_action() {
                        if let Some(request) = action.request() {
                            if let Some(value) = request.uri() {
                                uri = value.to_string();
                            }
                        }
                    }
                }
                decision.ignore();
                let ad_block = {
                    let s = st.borrow();
                    s.shared.borrow().ad_blocker
                };
                if !uri.is_empty() && is_allowed_scheme(&uri) && !(ad_block && content::is_blocked_ad_url(&uri)) {
                    create_tab(&st, Some(&uri));
                }
                true
            }
            _ => false,
        });
    }

    {
        let st = state.clone();
        webview.connect_load_changed(move |view, event| match event {
            LoadEvent::Committed => {
                if is_active_tab(&st, tab_id) {
                    sync_address(&st);
                }
            }
            LoadEvent::Finished => {
                let active = is_active_tab(&st, tab_id);
                let uri = view.uri().map(|uri| uri.to_string()).unwrap_or_default();
                let title = view.title().map(|t| t.to_string()).unwrap_or_default();
                if active {
                    sync_ui(&st);
                }
                record_history(&st, &uri, &title);
                // Aplicar ecualizador solo si el usuario lo activó (evita romper audio por CORS/WebAudio)
                let (enabled, preset, extra, gain, bass, mid, treble) = {
                    let s = st.borrow();
                    let sh = s.shared.borrow();
                    (sh.eq_enabled, sh.eq_preset.clone(), sh.eq_extra_volume, sh.eq_gain, sh.eq_bass, sh.eq_mid, sh.eq_treble)
                };
                if enabled {
                    let script = eq_script(&preset, extra, gain, bass, mid, treble);
                    view.run_javascript(&script, None::<&gtk::gio::Cancellable>, |_| {});
                }
                // Anti-anuncios video (YouTube/otros) - salto cosmético silencioso
                let adskip = r#"(function(){ if(window.__ccAdSkip) return; window.__ccAdSkip=true; const clean=()=>{try{document.querySelectorAll('ytd-ad-slot-renderer,ytd-display-ad-renderer,ytd-promoted-sparkles-web-renderer,#player-ads,.ytp-ad-module,.video-ads,ytd-action-companion-ad-renderer').forEach(e=>e.remove());}catch(e){}}; const kill=()=>{try{clean(); const skip=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button,button[class*="skip"],.videoAdUiSkipButton,.ytp-ad-overlay-close-button'); if(skip){try{skip.click();skip.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true}));}catch(e){}} const ad=document.querySelector('.ad-showing,.ytp-ad-player-overlay,.ad-interrupting,[class*="ad-interrupting"]'); const v=document.querySelector('video.html5-main-video,video'); if(ad&&v){try{v.muted=true; v.playbackRate=16; if(isFinite(v.duration)&&v.duration>0){v.currentTime=Math.max(0,v.duration-0.1);} else {v.currentTime=99999;} }catch(e){} const s2=document.querySelector('.ytp-ad-skip-button,.ytp-ad-skip-button-modern,.ytp-skip-ad-button'); if(s2){try{s2.click();}catch(e){}} } if(!ad&&v){ if(v.playbackRate>2) v.playbackRate=1; if(v.muted && !v.dataset.ccUserMuted) v.muted=false; } }catch(e){}}; setInterval(kill,250); try{new MutationObserver(kill).observe(document.documentElement,{childList:true,subtree:true});}catch(e){} })();"#;
                view.run_javascript(adskip, None::<&gtk::gio::Cancellable>, |_| {});
            }
            _ => {}
        });
    }

    {
        let st = state.clone();
        webview.connect_uri_notify(move |_| {
            if is_active_tab(&st, tab_id) {
                sync_address(&st);
            }
        });
    }

    {
        let st = state.clone();
        let label = title_label.clone();
        webview.connect_title_notify(move |view| {
            let raw = view.title().map(|t| t.to_string()).unwrap_or_default();
            let title = raw.trim().to_string();
            label.set_text(if title.is_empty() {
                "Nueva pestaña"
            } else {
                &title
            });
            let active = {
                let mut s = st.borrow_mut();
                if let Some(tab) = s.tabs.iter_mut().find(|t| t.id == tab_id) {
                    tab.title = title.clone();
                }
                s.tabs.get(s.active_tab).map(|t| t.id) == Some(tab_id)
            };
            if active {
                apply_window_title(&st);
            }
            let uri = view.uri().map(|u| u.to_string()).unwrap_or_default();
            update_history_title(&st, &uri, &title);
        });
    }

    webview.connect_load_failed(|view, _event, failing_uri, error| {
        // Las descargas y las navegaciones canceladas por politica (por
        // ejemplo, enlaces que abren una pestana nueva) no son errores reales:
        // no hay que sustituir la pagina por una de error.
        if error.matches(webkit2gtk::NetworkError::Cancelled)
            || error.matches(webkit2gtk::PolicyError::FrameLoadInterruptedByPolicyChange)
            || error.matches(webkit2gtk::PolicyError::CannotShowMimeType)
        {
            return true;
        }
        if failing_uri.starts_with("http://") || failing_uri.starts_with("https://") {
            let page = error_page(failing_uri, &error.message());
            view.load_html(&page, None);
            true
        } else {
            false
        }
    });

    // Buscar en la pagina: contador de coincidencias.
    if let Some(controller) = webview.find_controller() {
        let st = state.clone();
        controller.connect_counted_matches(move |_, count| {
            if !is_active_tab(&st, tab_id) {
                return;
            }
            if let Some(ui) = get_ui(&st) {
                if ui.find_bar.is_visible() {
                    ui.find_label.set_text(&if count == 0 {
                        "Sin resultados".to_string()
                    } else if count == 1 {
                        "1 coincidencia".to_string()
                    } else {
                        format!("{count} coincidencias")
                    });
                }
            }
        });
        let st = state.clone();
        controller.connect_failed_to_find_text(move |_| {
            if !is_active_tab(&st, tab_id) {
                return;
            }
            if let Some(ui) = get_ui(&st) {
                if ui.find_bar.is_visible() {
                    ui.find_label.set_text("Sin resultados");
                }
            }
        });
    }
}

pub fn select_tab(state: &Rc<RefCell<BrowserWindow>>, index: usize) {
    {
        let mut s = state.borrow_mut();
        if index >= s.tabs.len() {
            return;
        }
        s.active_tab = index;
    }
    apply_active_tab(state);
    focus_active_webview(state);
}

pub fn apply_active_tab(state: &Rc<RefCell<BrowserWindow>>) {
    let (ui, active_name, tabs_info) = {
        let s = state.borrow();
        let ui = s.ui.clone();
        let active_name = s.tabs.get(s.active_tab).map(|t| t.stack_name.clone());
        let info: Vec<(GtkBox, bool)> = s
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| (t.tab_box.clone(), i == s.active_tab))
            .collect();
        (ui, active_name, info)
    };
    if let Some(ui) = ui {
        if let Some(name) = active_name {
            ui.stack.set_visible_child_name(&name);
        }
    }
    for (tab_box, is_active) in tabs_info {
        let ctx = tab_box.style_context();
        if is_active {
            ctx.add_class("active");
        } else {
            ctx.remove_class("active");
        }
    }
    sync_ui(state);
    refresh_find_if_visible(state);
}

fn focus_active_webview(state: &Rc<RefCell<BrowserWindow>>) {
    if let Some(webview) = active_webview(state) {
        webview.grab_focus();
    }
}

pub fn close_active_tab(state: &Rc<RefCell<BrowserWindow>>) {
    let id = {
        let s = state.borrow();
        s.tabs.get(s.active_tab).map(|t| t.id)
    };
    if let Some(id) = id {
        close_tab(state, id);
    }
}

pub fn close_tab(state: &Rc<RefCell<BrowserWindow>>, tab_id: u64) {
    let removed;
    let ui;
    {
        let mut s = state.borrow_mut();
        let Some(index) = s.tabs.iter().position(|t| t.id == tab_id) else {
            return;
        };
        if s.tabs.len() <= 1 {
            let window = s.window.clone();
            drop(s);
            if let Some(window) = window {
                window.close();
            }
            return;
        }
        removed = s.tabs.remove(index);
        ui = s.ui.clone();
        if index < s.active_tab {
            s.active_tab -= 1;
        }
        if s.active_tab >= s.tabs.len() {
            s.active_tab = s.tabs.len() - 1;
        }
    }
    if let Some(ui) = ui {
        ui.tab_strip.remove(&removed.tab_box);
        ui.stack.remove(&removed.webview);
    }
    removed.webview.stop_loading();
    apply_active_tab(state);
    focus_active_webview(state);
}

pub fn cycle_tab(state: &Rc<RefCell<BrowserWindow>>, delta: i32) {
    let (len, current) = {
        let s = state.borrow();
        (s.tabs.len(), s.active_tab)
    };
    if len == 0 {
        return;
    }
    let len_i = len as i32;
    let next = ((current as i32 + delta) % len_i + len_i) % len_i;
    select_tab(state, next as usize);
}

// ---------------------------------------------------------------------------
// Navegacion y sincronizacion de la interfaz
// ---------------------------------------------------------------------------

pub fn navigate(state: &Rc<RefCell<BrowserWindow>>, input: &str) {
    if input.trim().is_empty() {
        return;
    }
    let engine = {
        let s = state.borrow();
        s.shared.borrow().search_engine
    };
    let url = normalize_url(input, engine);
    if let Some(webview) = active_webview(state) {
        webview.load_uri(&url);
    }
}

fn compose_title(title: &str, is_private: bool) -> String {
    let title = title.trim();
    if title.is_empty() {
        if is_private {
            "Ventana privada — Cutacuzcat".to_string()
        } else {
            "Cutacuzcat Browser".to_string()
        }
    } else if is_private {
        format!("{title} — Cutacuzcat (Privada)")
    } else {
        format!("{title} — Cutacuzcat")
    }
}

pub fn eq_script(preset: &str, extra: bool, gain: f64, bass: f64, mid: f64, treble: f64) -> String {
    let preset = preset.replace('"', "");
    let extra = if extra { "true" } else { "false" };
    format!(r#"(function(){{
 const preset="{preset}";
 const extra={extra};
 const gain={gain};
 const custom=[{bass},{mid},{treble}];
 const presets={{Flat:[0,0,0],Rock:[4,2,-1],Metal:[5,3,0],Hiphop:[5,-1,3],Pop:[-1,2,4],Jazz:[3,1,-2],Clasica:[2,0,3],Voz:[-1,3,4],Manual:custom}};
 const p=presets[preset]||custom;
 function apply(){{
  document.querySelectorAll('audio,video').forEach(el=>{{
    try{{
      const AC=window.AudioContext||window.webkitAudioContext; if(!AC) return;
      if(!el.__ccEq){{
        const ctx=new AC(); const src=ctx.createMediaElementSource(el);
        const bass=ctx.createBiquadFilter(); bass.type='lowshelf'; bass.frequency.value=200;
        const mid=ctx.createBiquadFilter(); mid.type='peaking'; mid.frequency.value=1000; mid.Q.value=1;
        const treble=ctx.createBiquadFilter(); treble.type='highshelf'; treble.frequency.value=3000;
        const gainN=ctx.createGain();
        src.connect(bass); bass.connect(mid); mid.connect(treble); treble.connect(gainN); gainN.connect(ctx.destination);
        el.__ccEq={{ctx,bass,mid,treble,gainN}};
      }}
      const eq=el.__ccEq; eq.bass.gain.value=p[0]; eq.mid.gain.value=p[1]; eq.treble.gain.value=p[2];
      eq.gainN.gain.value = extra ? gain : Math.min(gain,1.0);
      if(eq.ctx.state==='suspended') eq.ctx.resume().catch(()=>{{}});
    }}catch(e){{}}
  }});
 }}
 apply(); setTimeout(apply,1000); setTimeout(apply,3000);
}})();"#, preset=preset, extra=extra, gain=gain, bass=bass, mid=mid, treble=treble)
}

pub fn apply_equalizer_to_all(shared: &SharedRef) {
    let (enabled, preset, extra, gain, bass, mid, treble) = {
        let s = shared.borrow();
        (s.eq_enabled, s.eq_preset.clone(), s.eq_extra_volume, s.eq_gain, s.eq_bass, s.eq_mid, s.eq_treble)
    };
    let (preset, extra, gain, bass, mid, treble) = if enabled { (preset, extra, gain, bass, mid, treble) } else { ("Flat".to_string(), false, 1.0, 0.0, 0.0, 0.0) };
    let script = eq_script(&preset, extra, gain, bass, mid, treble);
    for win in live_windows(shared) {
        let views: Vec<WebView> = { win.borrow().tabs.iter().map(|t| t.webview.clone()).collect() };
        for webview in views {
            webview.run_javascript(&script, None::<&gtk::gio::Cancellable>, |_| {});
        }
    }
}

pub fn apply_window_title(state: &Rc<RefCell<BrowserWindow>>) {
    let (title, is_private, window) = {
        let s = state.borrow();
        let title = s
            .tabs
            .get(s.active_tab)
            .map(|t| t.title.clone())
            .unwrap_or_default();
        (title, s.is_private, s.window.clone())
    };
    if let Some(window) = window {
        window.set_title(&compose_title(&title, is_private));
    }
}

pub fn sync_ui(state: &Rc<RefCell<BrowserWindow>>) {
    let (webview, ui) = {
        let s = state.borrow();
        (
            s.tabs.get(s.active_tab).map(|t| t.webview.clone()),
            s.ui.clone(),
        )
    };
    let Some(ui) = ui else { return };
    let Some(webview) = webview else { return };

    if let Some(uri) = webview.uri() {
        let uri = uri.to_string();
        if ui.url_entry.text().as_str() != uri {
            ui.url_entry.set_text(&uri);
        }
    } else if !ui.url_entry.text().is_empty() {
        ui.url_entry.set_text("");
    }
    ui.back_button.set_sensitive(webview.can_go_back());
    ui.forward_button.set_sensitive(webview.can_go_forward());

    // Indicador micro-IA/estado de trabajo
    let loading = webview.is_loading();
    let progress = webview.estimated_load_progress();
    if loading {
        if progress > 0.0 && progress < 0.2 {
            ui.ai_indicator.set_markup("<span foreground='#f5c84c'>●</span>");
            ui.ai_indicator.set_tooltip_text(Some("IA: examinando / necesita más tiempo..."));
        } else {
            ui.ai_indicator.set_markup("<span foreground='#ff5d6c'>●</span>");
            ui.ai_indicator.set_tooltip_text(Some("IA: trabajando..."));
        }
    } else {
        ui.ai_indicator.set_markup("<span foreground='#39d98a'>●</span>");
        ui.ai_indicator.set_tooltip_text(Some("IA: lista"));
    }

    let title = webview
        .title()
        .map(|t| t.to_string())
        .unwrap_or_default()
        .trim()
        .to_string();
    {
        let mut s = state.borrow_mut();
        let index = s.active_tab;
        if let Some(tab) = s.tabs.get_mut(index) {
            if tab.title != title {
                tab.title = title.clone();
                tab.title_label.set_text(if title.is_empty() {
                    "Nueva pestaña"
                } else {
                    &title
                });
            }
        }
    }
    update_star(state);
    apply_window_title(state);
}

pub fn sync_address(state: &Rc<RefCell<BrowserWindow>>) {
    let (webview, ui) = {
        let s = state.borrow();
        (
            s.tabs.get(s.active_tab).map(|t| t.webview.clone()),
            s.ui.clone(),
        )
    };
    let Some(ui) = ui else { return };
    let Some(webview) = webview else { return };
    if let Some(uri) = webview.uri() {
        let uri = uri.to_string();
        if ui.url_entry.text().as_str() != uri {
            ui.url_entry.set_text(&uri);
        }
    }
    ui.back_button.set_sensitive(webview.can_go_back());
    ui.forward_button.set_sensitive(webview.can_go_forward());

    // Indicador micro-IA/estado de trabajo
    let loading = webview.is_loading();
    let progress = webview.estimated_load_progress();
    if loading {
        if progress > 0.0 && progress < 0.2 {
            ui.ai_indicator.set_markup("<span foreground='#f5c84c'>●</span>");
            ui.ai_indicator.set_tooltip_text(Some("IA: examinando / necesita más tiempo..."));
        } else {
            ui.ai_indicator.set_markup("<span foreground='#ff5d6c'>●</span>");
            ui.ai_indicator.set_tooltip_text(Some("IA: trabajando..."));
        }
    } else {
        ui.ai_indicator.set_markup("<span foreground='#39d98a'>●</span>");
        ui.ai_indicator.set_tooltip_text(Some("IA: lista"));
    }
    update_star(state);
}

// ---------------------------------------------------------------------------
// Marcadores, perfiles, JavaScript y admin (interfaz)
// ---------------------------------------------------------------------------

pub fn update_star(state: &Rc<RefCell<BrowserWindow>>) {
    let (star_button, marked) = {
        let s = state.borrow();
        let Some(ui) = &s.ui else { return };
        let url = s
            .tabs
            .get(s.active_tab)
            .and_then(|t| t.webview.uri())
            .map(|u| u.to_string())
            .unwrap_or_default();
        let shared = s.shared.borrow();
        let marked = shared
            .profiles
            .get(shared.active_profile)
            .map(|profile| profile.bookmarks.iter().any(|b| b.url == url))
            .unwrap_or(false);
        (ui.star_button.clone(), marked)
    };
    if marked {
        set_button_icon(&star_button, "starred-symbolic", "Quitar marcador");
    } else {
        set_button_icon(&star_button, "non-starred-symbolic", "Anadir marcador");
    }
}

pub fn update_profile_label(state: &Rc<RefCell<BrowserWindow>>) {
    let (ui, is_private, name) = {
        let s = state.borrow();
        let Some(ui) = &s.ui else { return };
        let shared = s.shared.borrow();
        let name = shared
            .profiles
            .get(shared.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Personal".to_string());
        (ui.profile_label.clone(), s.is_private, name)
    };
    if is_private {
        ui.set_text(&format!("Perfil: {name} · Ventana privada"));
    } else {
        ui.set_text(&format!("Perfil: {name}"));
    }
}

pub fn update_js_label(state: &Rc<RefCell<BrowserWindow>>) {
    let (label, enabled) = {
        let s = state.borrow();
        let Some(ui) = &s.ui else { return };
        (ui.js_label.clone(), s.shared.borrow().javascript_enabled)
    };
    label.set_text(if enabled {
        "JavaScript seguro: activado"
    } else {
        "JavaScript seguro: desactivado"
    });
}

/// Vuelve a dibujar los iconos de una ventana con el color del tema actual.
pub fn refresh_window_icons(state: &Rc<RefCell<BrowserWindow>>) {
    let (ui, close_buttons, theme, admin_unlocked) = {
        let s = state.borrow();
        let Some(ui) = s.ui.clone() else { return };
        let sh = s.shared.borrow();
        let close_buttons: Vec<Button> = s.tabs.iter().map(|t| t.close_button.clone()).collect();
        (ui, close_buttons, sh.theme, sh.admin_unlocked)
    };
    set_button_icon(&ui.back_button, "go-previous-symbolic", "Atras (Alt+Izquierda)");
    set_button_icon(&ui.forward_button, "go-next-symbolic", "Adelante (Alt+Derecha)");
    set_button_icon(&ui.reload_button, "view-refresh-symbolic", "Recargar (F5)");
    set_button_icon(&ui.home_button, "go-home-symbolic", "Pagina de inicio");
    set_button_icon(&ui.go_button, "go-jump-symbolic", "Ir");
    set_button_icon(&ui.profiles_button, "system-users-symbolic", "Perfiles de usuario");
    set_button_icon(&ui.theme_button, crate::theme::theme_icon(theme), crate::theme::theme_tooltip(theme));
    set_button_icon(
        &ui.admin_button,
        if admin_unlocked {
            "unlock-symbolic"
        } else {
            "system-lock-screen-symbolic"
        },
        "Administrador",
    );
    set_button_icon(&ui.settings_button, "preferences-system-symbolic", "Configuracion");
    set_button_icon(&ui.hamburger_button, "open-menu-symbolic", "Menu");
    set_button_icon(&ui.new_tab_button, "tab-new-symbolic", "Nueva pestaña (Ctrl+T)");
    let color = icon_color();
    for button in close_buttons {
        button.set_image(Some(&icon_image_colored("window-close-symbolic", 14, color)));
    }
    update_star(state);
}

pub fn update_admin_icons(shared: &SharedRef) {
    let (unlocked, windows) = {
        let s = shared.borrow();
        (s.admin_unlocked, s.windows.clone())
    };
    let icon = if unlocked {
        "unlock-symbolic"
    } else {
        "system-lock-screen-symbolic"
    };
    for window in windows.into_iter().filter_map(|w| w.upgrade()) {
        if let Some(ui) = get_ui(&window) {
            set_button_icon(&ui.admin_button, icon, "Administrador");
        }
    }
}

pub fn rebuild_bookmarks(state: &Rc<RefCell<BrowserWindow>>) {
    let (bar, bookmarks) = {
        let s = state.borrow();
        let Some(ui) = &s.ui else { return };
        let shared = s.shared.borrow();
        let bookmarks = shared
            .profiles
            .get(shared.active_profile)
            .map(|profile| profile.bookmarks.clone())
            .unwrap_or_default();
        (ui.bookmarks_bar.clone(), bookmarks)
    };

    clear_container(&bar);

    if bookmarks.is_empty() {
        let empty = Label::new(Some("Sin marcadores en este perfil"));
        style_class(&empty, "dim");
        empty.set_margin_start(6);
        bar.pack_start(&empty, false, false, 0);
    } else {
        for bookmark in bookmarks {
            let button = Button::new();
            let label = Label::new(Some(&bookmark.name));
            label.set_ellipsize(pango::EllipsizeMode::End);
            label.set_max_width_chars(24);
            button.add(&label);
            button.set_relief(ReliefStyle::None);
            button.set_can_focus(false);
            button.set_tooltip_text(Some(&bookmark.url));
            style_class(&button, "bookmark-btn");

            let state_click = state.clone();
            let url = bookmark.url.clone();
            button.connect_clicked(move |_| {
                navigate(&state_click, &url);
            });
            bar.pack_start(&button, false, false, 0);
        }
    }
    bar.show_all();
}

pub fn toggle_bookmark(state: &Rc<RefCell<BrowserWindow>>) {
    let (shared, url, title) = {
        let s = state.borrow();
        let Some(tab) = s.tabs.get(s.active_tab) else {
            return;
        };
        let url = tab
            .webview
            .uri()
            .map(|u| u.to_string())
            .unwrap_or_default();
        let title = tab
            .webview
            .title()
            .map(|t| t.to_string())
            .unwrap_or_default();
        (s.shared.clone(), url, title)
    };
    if url.is_empty() || url == "about:blank" {
        return;
    }
    {
        let mut sh = shared.borrow_mut();
        let index = sh.active_profile;
        if let Some(profile) = sh.profiles.get_mut(index) {
            if let Some(position) = profile.bookmarks.iter().position(|b| b.url == url) {
                profile.bookmarks.remove(position);
            } else {
                let name = if !title.trim().is_empty() {
                    title.trim().to_string()
                } else {
                    host_from_url(&url)
                };
                profile.bookmarks.push(Bookmark { name, url });
            }
        }
        persist_shared(&sh);
    }
    for window in live_windows(&shared) {
        rebuild_bookmarks(&window);
        update_star(&window);
    }
}

pub fn refresh_profile_ui_all(shared: &SharedRef) {
    for window in live_windows(shared) {
        rebuild_bookmarks(&window);
        update_profile_label(&window);
        update_star(&window);
    }
}

pub fn switch_profile(shared: &SharedRef, index: usize) {
    {
        let mut s = shared.borrow_mut();
        if index >= s.profiles.len() {
            return;
        }
        s.active_profile = index;
        persist_shared(&s);
    }
    refresh_profile_ui_all(shared);
}

pub fn set_javascript_enabled(shared: &SharedRef, enabled: bool) {
    let windows = {
        let mut s = shared.borrow_mut();
        if s.javascript_enabled == enabled {
            return;
        }
        s.javascript_enabled = enabled;
        persist_shared(&s);
        s.windows.clone()
    };
    for window in windows.into_iter().filter_map(|w| w.upgrade()) {
        {
            let s = window.borrow();
            for tab in &s.tabs {
                tab.settings.set_enable_javascript(enabled);
                tab.settings.set_enable_javascript_markup(enabled);
            }
        }
        update_js_label(&window);
    }
}

// ---------------------------------------------------------------------------
// Historial
// ---------------------------------------------------------------------------

fn record_history(state: &Rc<RefCell<BrowserWindow>>, uri: &str, title: &str) {
    let (shared, is_private) = {
        let s = state.borrow();
        (s.shared.clone(), s.is_private)
    };
    if is_private || !(uri.starts_with("http://") || uri.starts_with("https://")) {
        return;
    }
    let display_title = if title.trim().is_empty() {
        host_from_url(uri)
    } else {
        title.trim().to_string()
    };
    let mut sh = shared.borrow_mut();
    let profile = sh
        .profiles
        .get(sh.active_profile)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    sh.history
        .retain(|entry| !(entry.profile == profile && entry.url == uri));
    sh.history.push(HistoryEntry {
        title: display_title,
        url: uri.to_string(),
        time: now_unix(),
        profile,
    });
    if sh.history.len() > MAX_HISTORY {
        let excess = sh.history.len() - MAX_HISTORY;
        sh.history.drain(0..excess);
    }
    persist_shared(&sh);
}

fn update_history_title(state: &Rc<RefCell<BrowserWindow>>, uri: &str, title: &str) {
    let (shared, is_private) = {
        let s = state.borrow();
        (s.shared.clone(), s.is_private)
    };
    if is_private
        || title.trim().is_empty()
        || !(uri.starts_with("http://") || uri.starts_with("https://"))
    {
        return;
    }
    let mut sh = shared.borrow_mut();
    let profile = sh
        .profiles
        .get(sh.active_profile)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    let mut changed = false;
    if let Some(entry) = sh
        .history
        .iter_mut()
        .rev()
        .find(|entry| entry.profile == profile && entry.url == uri)
    {
        if entry.title != title.trim() {
            entry.title = title.trim().to_string();
            changed = true;
        }
    }
    if changed {
        persist_shared(&sh);
    }
}

// ---------------------------------------------------------------------------
// Buscar en la pagina
// ---------------------------------------------------------------------------

pub fn show_find_bar(state: &Rc<RefCell<BrowserWindow>>) {
    let Some(ui) = get_ui(state) else { return };
    for child in ui.find_bar.children() {
        child.show();
    }
    ui.find_bar.show();
    ui.find_entry.grab_focus();
    ui.find_entry.select_region(0, -1);
    if !ui.find_entry.text().is_empty() {
        find_run(state);
    }
}

pub fn hide_find_bar(state: &Rc<RefCell<BrowserWindow>>) -> bool {
    let Some(ui) = get_ui(state) else {
        return false;
    };
    if !ui.find_bar.is_visible() {
        return false;
    }
    if let Some(webview) = active_webview(state) {
        if let Some(controller) = webview.find_controller() {
            controller.search_finish();
        }
    }
    ui.find_label.set_text("");
    ui.find_bar.hide();
    true
}

pub fn find_run(state: &Rc<RefCell<BrowserWindow>>) {
    let (webview, ui) = {
        let s = state.borrow();
        (
            s.tabs.get(s.active_tab).map(|t| t.webview.clone()),
            s.ui.clone(),
        )
    };
    let Some(ui) = ui else { return };
    if !ui.find_bar.is_visible() {
        return;
    }
    let Some(webview) = webview else { return };
    let Some(controller) = webview.find_controller() else {
        return;
    };
    let text = ui.find_entry.text().to_string();
    if text.is_empty() {
        controller.search_finish();
        ui.find_label.set_text("");
        return;
    }
    let options = (FindOptions::CASE_INSENSITIVE | FindOptions::WRAP_AROUND).bits();
    ui.find_label.set_text("…");
    controller.count_matches(&text, options, 1000);
    controller.search(&text, options, 1000);
}

pub fn find_step(state: &Rc<RefCell<BrowserWindow>>, backwards: bool) {
    let (webview, ui) = {
        let s = state.borrow();
        (
            s.tabs.get(s.active_tab).map(|t| t.webview.clone()),
            s.ui.clone(),
        )
    };
    let (Some(ui), Some(webview)) = (ui, webview) else {
        return;
    };
    if ui.find_entry.text().is_empty() {
        return;
    }
    if let Some(controller) = webview.find_controller() {
        if backwards {
            controller.search_previous();
        } else {
            controller.search_next();
        }
    }
}

fn refresh_find_if_visible(state: &Rc<RefCell<BrowserWindow>>) {
    if let Some(ui) = get_ui(state) {
        if ui.find_bar.is_visible() && !ui.find_entry.text().is_empty() {
            find_run(state);
        }
    }
}

// ---------------------------------------------------------------------------
// Tamano (zoom) e impresion
// ---------------------------------------------------------------------------

pub fn active_zoom(state: &Rc<RefCell<BrowserWindow>>) -> f64 {
    active_webview(state)
        .map(|webview| webview.zoom_level())
        .unwrap_or(1.0)
}

fn zoom_by(state: &Rc<RefCell<BrowserWindow>>, factor: f64) {
    if let Some(webview) = active_webview(state) {
        let next = (webview.zoom_level() * factor).clamp(0.3, 5.0);
        webview.set_zoom_level(next);
    }
}

pub fn zoom_in(state: &Rc<RefCell<BrowserWindow>>) {
    zoom_by(state, 1.1);
}

pub fn zoom_out(state: &Rc<RefCell<BrowserWindow>>) {
    zoom_by(state, 1.0 / 1.1);
}

pub fn zoom_reset(state: &Rc<RefCell<BrowserWindow>>) {
    if let Some(webview) = active_webview(state) {
        webview.set_zoom_level(1.0);
    }
}

pub fn print_active(state: &Rc<RefCell<BrowserWindow>>) {
    let (webview, window) = {
        let s = state.borrow();
        (
            s.tabs.get(s.active_tab).map(|t| t.webview.clone()),
            s.window.clone(),
        )
    };
    let Some(webview) = webview else { return };
    let operation = PrintOperation::new(&webview);
    operation.run_dialog(window.as_ref());
}

pub fn show_inspector(state: &Rc<RefCell<BrowserWindow>>) {
    let Some(webview) = active_webview(state) else { return; };
    if let Some(settings) = WebViewExt::settings(&webview) {
        settings.set_enable_developer_extras(true);
    }
    if let Some(inspector) = webview.inspector() {
        inspector.show();
    }
}

pub fn set_responsive_mode(state: &Rc<RefCell<BrowserWindow>>, mode: &str) {
    let window = { state.borrow().window.clone() };
    let Some(window) = window else { return; };
    match mode {
        "desktop" => {
            window.unmaximize();
            window.resize(1240, 740);
        }
        "tablet" => {
            window.unmaximize();
            window.resize(820, 900);
        }
        "phone" => {
            window.unmaximize();
            window.resize(430, 820);
        }
        _ => {}
    }
    // Ajusta el zoom para simular mejor el viewport de dispositivo.
    if let Some(webview) = active_webview(state) {
        let zoom = match mode {
            "tablet" => 0.9,
            "phone" => 0.85,
            _ => 1.0,
        };
        webview.set_zoom_level(zoom);
    }
}
