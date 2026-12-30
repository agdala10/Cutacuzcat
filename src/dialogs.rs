use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, CheckButton, Dialog, Entry, IconSize, Image, Label, Orientation,
    ReliefStyle, ResponseType, ScrolledWindow, Window,
};

use crate::model::*;
use crate::theme::*;
use crate::webview::*;
use webkit2gtk::WebViewExt;

fn create_profile(shared: &SharedRef, name: &str) -> Result<usize, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Escribe un nombre para el perfil");
    }
    let mut s = shared.borrow_mut();
    if s.profiles
        .iter()
        .any(|profile| profile.name.eq_ignore_ascii_case(name))
    {
        return Err("Ya existe un perfil con ese nombre");
    }
    s.profiles.push(Profile {
        name: name.to_string(),
        bookmarks: vec![],
        passwords: vec![],
        form_data: FormData::default(),
    });
    let index = s.profiles.len() - 1;
    s.active_profile = index;
    persist_shared(&s);
    Ok(index)
}

// ---------------------------------------------------------------------------
// Perfiles
// ---------------------------------------------------------------------------

pub fn open_profiles_dialog(shared: &SharedRef, window: &Window) {
    let (profiles, active) = {
        let s = shared.borrow();
        (s.profiles.clone(), s.active_profile)
    };

    let dialog = Dialog::new();
    dialog.set_title("Perfiles de usuario");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.set_default_size(380, -1);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.connect_response(|dialog, _| dialog.close());

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(18);

    let title = Label::new(Some("Elige un perfil"));
    title.set_halign(Align::Start);
    style_class(&title, "section-title");
    area.pack_start(&title, false, false, 0);

    for (index, profile) in profiles.iter().enumerate() {
        let label = if index == active {
            format!("{}  (activo)", profile.name)
        } else {
            profile.name.clone()
        };
        let button = Button::with_label(&label);
        button.set_relief(ReliefStyle::None);
        style_class(&button, "list-button");
        let shared_click = shared.clone();
        let dialog_click = dialog.clone();
        button.connect_clicked(move |_| {
            switch_profile(&shared_click, index);
            dialog_click.close();
        });
        area.pack_start(&button, false, false, 0);
    }

    let separator = gtk::Separator::new(Orientation::Horizontal);
    area.pack_start(&separator, false, false, 6);

    let create_label = Label::new(Some("Crear nuevo perfil"));
    create_label.set_halign(Align::Start);
    style_class(&create_label, "section-title");
    area.pack_start(&create_label, false, false, 0);

    let new_row = GtkBox::new(Orientation::Horizontal, 8);
    let name_entry = Entry::new();
    name_entry.set_placeholder_text(Some("Nombre del perfil"));
    name_entry.set_hexpand(true);
    new_row.pack_start(&name_entry, true, true, 0);

    let create_button = Button::with_label("Crear");
    create_button.set_relief(ReliefStyle::None);
    style_class(&create_button, "text-button");
    new_row.pack_start(&create_button, false, false, 0);
    area.pack_start(&new_row, false, false, 0);

    let error_label = Label::new(Some(""));
    error_label.set_halign(Align::Start);
    error_label.style_context().add_class("danger");
    area.pack_start(&error_label, false, false, 0);

    {
        let shared_click = shared.clone();
        let entry = name_entry.clone();
        let error = error_label.clone();
        let dialog_click = dialog.clone();
        let create = move || match create_profile(&shared_click, &entry.text()) {
            Ok(_) => {
                refresh_profile_ui_all(&shared_click);
                dialog_click.close();
            }
            Err(message) => error.set_text(message),
        };
        let create_for_button = create.clone();
        create_button.connect_clicked(move |_| create_for_button());
        let create_for_entry = create.clone();
        name_entry.connect_activate(move |_| {
            create_for_entry();
        });
    }

    dialog.show_all();
    dialog.present();
    name_entry.grab_focus();
}

pub fn open_new_profile_dialog(shared: &SharedRef, window: &Window) {
    let dialog = Dialog::new();
    dialog.set_title("Nuevo perfil");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.set_default_size(380, -1);
    dialog.add_button("Cancelar", ResponseType::Cancel);
    dialog.add_button("Crear", ResponseType::Ok);
    dialog.set_default_response(ResponseType::Ok);

    let area = dialog.content_area();
    area.set_spacing(10);
    area.set_border_width(18);

    let title = Label::new(Some("Crear un perfil nuevo"));
    title.set_halign(Align::Start);
    style_class(&title, "section-title");
    area.pack_start(&title, false, false, 0);

    let hint = Label::new(Some("Escribe un nombre. El perfil nuevo pasara a estar activo."));
    hint.set_halign(Align::Start);
    hint.set_xalign(0.0);
    hint.set_line_wrap(true);
    style_class(&hint, "dim");
    area.pack_start(&hint, false, false, 0);

    let name_entry = Entry::new();
    name_entry.set_placeholder_text(Some("Nombre del perfil"));
    name_entry.set_activates_default(true);
    area.pack_start(&name_entry, false, false, 0);

    let error_label = Label::new(Some(""));
    error_label.set_halign(Align::Start);
    error_label.style_context().add_class("danger");
    area.pack_start(&error_label, false, false, 0);

    {
        let shared_click = shared.clone();
        let entry = name_entry.clone();
        let error = error_label.clone();
        dialog.connect_response(move |dialog, response| {
            if response == ResponseType::Ok {
                match create_profile(&shared_click, &entry.text()) {
                    Ok(_) => {
                        refresh_profile_ui_all(&shared_click);
                        dialog.close();
                    }
                    Err(message) => {
                        error.set_text(message);
                        entry.grab_focus();
                    }
                }
            } else {
                dialog.close();
            }
        });
    }

    dialog.show_all();
    dialog.present();
    name_entry.grab_focus();
}

// ---------------------------------------------------------------------------
// Configuracion (Settings)
// ---------------------------------------------------------------------------

fn clear_site_data(shared: &SharedRef, status: &Label) {
    use webkit2gtk::{WebContextExt, WebsiteDataManagerExtManual, WebsiteDataTypes};

    let ctx = shared.borrow().default_context.clone();
    let Some(manager) = ctx.website_data_manager() else {
        status.set_text("No se pudo acceder al almacenamiento web.");
        return;
    };
    status.set_text("Borrando datos del sitio...");
    let (sender, receiver) = std::sync::mpsc::channel::<Result<(), String>>();
    manager.clear(
        WebsiteDataTypes::ALL,
        glib::TimeSpan::from_seconds(0),
        None::<&webkit2gtk::gio::Cancellable>,
        move |result| {
            let _ = sender.send(result.map(|_| ()).map_err(|e| e.message().to_string()));
        },
    );
    let status_done = status.clone();
    glib::timeout_add_local(Duration::from_millis(100), move || match receiver.try_recv() {
        Ok(Ok(())) => {
            status_done.set_text("Cookies y datos del sitio borrados.");
            glib::ControlFlow::Break
        }
        Ok(Err(error)) => {
            status_done.set_text(&format!("No se pudieron borrar: {error}"));
            glib::ControlFlow::Break
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
            status_done.set_text("No se pudo completar la limpieza.");
            glib::ControlFlow::Break
        }
    });
}

fn rebuild_passwords_list(shared: &SharedRef, list: &GtkBox) {
    clear_container(list);
    let passwords = {
        let s = shared.borrow();
        s.profiles
            .get(s.active_profile)
            .map(|p| p.passwords.clone())
            .unwrap_or_default()
    };
    if passwords.is_empty() {
        let empty = Label::new(Some("No hay contraseñas guardadas para este perfil."));
        empty.set_halign(Align::Start);
        style_class(&empty, "dim");
        list.pack_start(&empty, false, false, 0);
    } else {
        for (index, entry) in passwords.iter().enumerate() {
            let row = GtkBox::new(Orientation::Horizontal, 8);
            style_class(&row, "settings-card");

            let col = GtkBox::new(Orientation::Vertical, 2);
            col.set_hexpand(true);
            let site = Label::new(Some(&entry.site));
            site.set_halign(Align::Start);
            site.set_xalign(0.0);
            site.set_ellipsize(gtk::pango::EllipsizeMode::End);
            col.pack_start(&site, false, false, 0);
            let user = if entry.username.trim().is_empty() {
                "(sin usuario)".to_string()
            } else {
                entry.username.clone()
            };
            let user_label = Label::new(Some(&format!("Usuario: {user}")));
            user_label.set_halign(Align::Start);
            style_class(&user_label, "dim");
            col.pack_start(&user_label, false, false, 0);
            let pass_label = Label::new(Some("••••••••"));
            pass_label.set_halign(Align::Start);
            style_class(&pass_label, "password-mask");
            col.pack_start(&pass_label, false, false, 0);

            let remove = icon_button("list-remove-symbolic", "Borrar esta contraseña");
            let shared_click = shared.clone();
            let list_click = list.clone();
            let site_key = entry.site.clone();
            let user_key = entry.username.clone();
            remove.connect_clicked(move |_| {
                {
                    let mut s = shared_click.borrow_mut();
                    let active = s.active_profile;
                    if let Some(profile) = s.profiles.get_mut(active) {
                        // Borra por sitio+usuario; si hay duplicados, borra la coincidencia.
                        if let Some(pos) = profile.passwords.iter().position(|p| p.site == site_key && p.username == user_key) {
                            profile.passwords.remove(pos);
                        } else if index < profile.passwords.len() {
                            profile.passwords.remove(index);
                        }
                    }
                    persist_shared(&s);
                }
                rebuild_passwords_list(&shared_click, &list_click);
            });

            row.pack_start(&col, true, true, 0);
            row.pack_start(&remove, false, false, 0);
            list.pack_start(&row, false, false, 0);
        }
    }
    list.show_all();
}

pub fn open_settings_dialog(shared: &SharedRef, window: &Window) {
    let (theme, home, javascript_enabled, search_engine, ad_blocker, form_autofill, password_manager, profile_name) = {
        let s = shared.borrow();
        let profile_name = s
            .profiles
            .get(s.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        (
            s.theme,
            s.home_page.clone(),
            s.javascript_enabled,
            s.search_engine,
            s.ad_blocker,
            s.form_autofill,
            s.password_manager,
            profile_name,
        )
    };
    let form_data = {
        let s = shared.borrow();
        s.profiles
            .get(s.active_profile)
            .map(|p| p.form_data.clone())
            .unwrap_or_default()
    };

    let dialog = Dialog::new();
    dialog.set_title("Configuración");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.set_default_size(860, 600);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.connect_response(|dialog, _| dialog.close());

    let area = dialog.content_area();
    area.set_spacing(0);
    area.set_border_width(0);

    let root = GtkBox::new(Orientation::Horizontal, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);

    let sidebar = GtkBox::new(Orientation::Vertical, 4);
    style_class(&sidebar, "settings-sidebar");
    sidebar.set_size_request(220, -1);

    let sidebar_title = Label::new(Some("Configuración"));
    sidebar_title.set_halign(Align::Start);
    style_class(&sidebar_title, "section-title");
    sidebar_title.set_margin_start(10);
    sidebar_title.set_margin_bottom(10);
    sidebar.pack_start(&sidebar_title, false, false, 0);

    let stack = gtk::Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);

    let stack_scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    stack_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    stack_scroll.set_hexpand(true);
    stack_scroll.set_vexpand(true);
    stack_scroll.add(&stack);

    let pages: [(&str, &str, &str); 4] = [
        ("inicio", "Inicio", "go-home-symbolic"),
        ("buscar", "Buscar", "edit-find-symbolic"),
        ("privacidad", "Privacidad y seguridad", "security-high-symbolic"),
        ("autocompletado", "Contraseñas y autocompletado", "dialog-password-symbolic"),
    ];

    let mut nav_buttons: Vec<Button> = Vec::new();
    for (name, label_text, icon) in &pages {
        let btn = Button::new();
        btn.set_relief(ReliefStyle::None);
        let row = GtkBox::new(Orientation::Horizontal, 10);
        row.pack_start(&icon_image(icon, 16), false, false, 0);
        let label = Label::new(Some(label_text));
        label.set_halign(Align::Start);
        label.set_xalign(0.0);
        row.pack_start(&label, true, true, 0);
        btn.add(&row);
        style_class(&btn, "settings-nav");
        let stack_ref = stack.clone();
        let page_name = (*name).to_string();
        btn.connect_clicked(move |_| {
            stack_ref.set_visible_child_name(&page_name);
        });
        sidebar.pack_start(&btn, false, false, 0);
        nav_buttons.push(btn);
    }

    // Marca visualmente el boton activo segun la pagina visible.
    {
        let buttons = nav_buttons.clone();
        let names = pages.iter().map(|p| p.0.to_string()).collect::<Vec<_>>();
        stack.connect_visible_child_name_notify(move |stack| {
            let current = stack.visible_child_name().map(|s| s.to_string()).unwrap_or_default();
            for (i, btn) in buttons.iter().enumerate() {
                let ctx = btn.style_context();
                if names.get(i).map(|n| n.as_str()) == Some(current.as_str()) {
                    ctx.add_class("active");
                } else {
                    ctx.remove_class("active");
                }
            }
        });
    }

    // ---------------------- Inicio ----------------------
    let inicio = GtkBox::new(Orientation::Vertical, 12);
    style_class(&inicio, "settings-page");
    let h = Label::new(Some("Inicio"));
    h.set_halign(Align::Start);
    style_class(&h, "settings-heading");
    inicio.pack_start(&h, false, false, 0);

    let appearance = Label::new(Some("Apariencia"));
    appearance.set_halign(Align::Start);
    style_class(&appearance, "section-title");
    inicio.pack_start(&appearance, false, false, 4);

    let dark_check = CheckButton::with_label("Modo oscuro (azul oscuro)");
    dark_check.set_active(theme == ThemeMode::Dark);
    {
        let shared_click = shared.clone();
        dark_check.connect_toggled(move |check| {
            let mode = if check.is_active() { ThemeMode::Dark } else { ThemeMode::Light };
            set_theme(&shared_click, mode);
        });
    }
    inicio.pack_start(&dark_check, false, false, 0);

    let home_title = Label::new(Some("Página de inicio"));
    home_title.set_halign(Align::Start);
    style_class(&home_title, "section-title");
    inicio.pack_start(&home_title, false, false, 8);

    let home_hint = Label::new(Some("Esta es la página que se abre al iniciar o al pulsar Inicio."));
    home_hint.set_halign(Align::Start);
    home_hint.set_xalign(0.0);
    home_hint.set_line_wrap(true);
    style_class(&home_hint, "dim");
    inicio.pack_start(&home_hint, false, false, 0);

    let home_row = GtkBox::new(Orientation::Horizontal, 8);
    let home_entry = Entry::new();
    home_entry.set_text(&home);
    home_entry.set_hexpand(true);
    home_row.pack_start(&home_entry, true, true, 0);
    let save_home = Button::with_label("Guardar");
    save_home.set_relief(ReliefStyle::None);
    style_class(&save_home, "text-button");
    home_row.pack_start(&save_home, false, false, 0);
    inicio.pack_start(&home_row, false, false, 0);

    let saved_label = Label::new(Some(""));
    saved_label.set_halign(Align::Start);
    style_class(&saved_label, "dim");
    inicio.pack_start(&saved_label, false, false, 0);

    {
        let shared_click = shared.clone();
        let entry = home_entry.clone();
        let saved = saved_label.clone();
        let save = move || {
            let value = entry.text().trim().to_string();
            if value.is_empty() {
                saved.set_text("Escribe una dirección válida.");
                return;
            }
            let engine = { shared_click.borrow().search_engine };
            let normalized = normalize_url(&value, engine);
            {
                let mut s = shared_click.borrow_mut();
                s.home_page = normalized.clone();
                persist_shared(&s);
            }
            entry.set_text(&normalized);
            saved.set_text("Página de inicio guardada.");
        };
        let save_button = save.clone();
        save_home.connect_clicked(move |_| save_button());
        home_entry.connect_activate(move |_| save());
    }

    stack.add_named(&inicio, "inicio");

    // ---------------------- Buscar ----------------------
    let buscar = GtkBox::new(Orientation::Vertical, 12);
    style_class(&buscar, "settings-page");
    let h = Label::new(Some("Buscar"));
    h.set_halign(Align::Start);
    style_class(&h, "settings-heading");
    buscar.pack_start(&h, false, false, 0);

    let search_hint = Label::new(Some("Elige el buscador que se usa cuando escribes algo que no es una dirección web."));
    search_hint.set_halign(Align::Start);
    search_hint.set_xalign(0.0);
    search_hint.set_line_wrap(true);
    style_class(&search_hint, "dim");
    buscar.pack_start(&search_hint, false, false, 0);

    let search_list = GtkBox::new(Orientation::Vertical, 6);
    let mut search_buttons: Vec<(SearchEngine, Button)> = Vec::new();
    for engine in SearchEngine::all() {
        let btn = Button::new();
        btn.set_relief(ReliefStyle::None);
        let col = GtkBox::new(Orientation::Vertical, 2);
        let name = Label::new(Some(engine.label()));
        name.set_halign(Align::Start);
        name.set_xalign(0.0);
        col.pack_start(&name, false, false, 0);
        let desc = Label::new(Some(engine.description()));
        desc.set_halign(Align::Start);
        desc.set_xalign(0.0);
        style_class(&desc, "dim");
        col.pack_start(&desc, false, false, 0);
        btn.add(&col);
        style_class(&btn, "settings-choice");
        if engine == search_engine {
            btn.style_context().add_class("active");
        }
        search_list.pack_start(&btn, false, false, 0);
        search_buttons.push((engine, btn));
    }
    // Wire clicks with access to all buttons.
    let search_buttons_rc = Rc::new(search_buttons);
    for (engine, btn) in search_buttons_rc.iter() {
        let engine_value = *engine;
        let shared_click = shared.clone();
        let all = search_buttons_rc.clone();
        btn.connect_clicked(move |_| {
            crate::content::set_search_engine(&shared_click, engine_value);
            for (e, b) in all.iter() {
                let ctx = b.style_context();
                if *e == engine_value { ctx.add_class("active"); } else { ctx.remove_class("active"); }
            }
        });
    }
    buscar.pack_start(&search_list, false, false, 0);
    stack.add_named(&buscar, "buscar");

    // ---------------------- Privacidad y seguridad ----------------------
    let priv_box = GtkBox::new(Orientation::Vertical, 12);
    style_class(&priv_box, "settings-page");
    let h = Label::new(Some("Privacidad y seguridad"));
    h.set_halign(Align::Start);
    style_class(&h, "settings-heading");
    priv_box.pack_start(&h, false, false, 0);

    // JavaScript
    let js_title = Label::new(Some("JavaScript"));
    js_title.set_halign(Align::Start);
    style_class(&js_title, "section-title");
    priv_box.pack_start(&js_title, false, false, 0);
    let js_check = CheckButton::with_label("JavaScript seguro (sandbox de WebKit, permisos denegados)");
    js_check.set_active(javascript_enabled);
    {
        let shared_click = shared.clone();
        js_check.connect_toggled(move |check| {
            set_javascript_enabled(&shared_click, check.is_active());
        });
    }
    priv_box.pack_start(&js_check, false, false, 0);
    let js_note = Label::new(Some("WebGL, WebAudio, cámara, micrófono, ubicación y ventanas automáticas siguen bloqueados."));
    js_note.set_halign(Align::Start);
    js_note.set_xalign(0.0);
    js_note.set_line_wrap(true);
    style_class(&js_note, "dim");
    priv_box.pack_start(&js_note, false, false, 0);

    // Bloqueador de anuncios
    let ad_title = Label::new(Some("Bloqueador de anuncios"));
    ad_title.set_halign(Align::Start);
    style_class(&ad_title, "section-title");
    priv_box.pack_start(&ad_title, false, false, 8);
    let ad_check = CheckButton::with_label("Bloquear anuncios y rastreadores (desactivado por defecto)");
    ad_check.set_active(ad_blocker);
    {
        let shared_click = shared.clone();
        ad_check.connect_toggled(move |check| {
            crate::content::set_ad_blocker(&shared_click, check.is_active());
        });
    }
    priv_box.pack_start(&ad_check, false, false, 0);
    let ad_note = Label::new(Some("Cuando está activo, bloquea dominios de anuncios/rastreadores, ventanas emergentes, peticiones de red y oculta anuncios (banners, video, nativos, flotantes, pop-ups). Algunas páginas pueden verse distintas."));
    ad_note.set_halign(Align::Start);
    ad_note.set_xalign(0.0);
    ad_note.set_line_wrap(true);
    style_class(&ad_note, "dim");
    priv_box.pack_start(&ad_note, false, false, 0);

    // Cookies y datos
    let data_title = Label::new(Some("Cookies y datos del sitio"));
    data_title.set_halign(Align::Start);
    style_class(&data_title, "section-title");
    priv_box.pack_start(&data_title, false, false, 8);
    let data_row = GtkBox::new(Orientation::Horizontal, 8);
    let clear_data_btn = Button::with_label("Borrar cookies y datos");
    clear_data_btn.set_relief(ReliefStyle::None);
    style_class(&clear_data_btn, "text-button");
    let data_status = Label::new(Some(""));
    data_status.set_halign(Align::Start);
    style_class(&data_status, "dim");
    {
        let shared_click = shared.clone();
        let status = data_status.clone();
        clear_data_btn.connect_clicked(move |_| {
            clear_site_data(&shared_click, &status);
        });
    }
    data_row.pack_start(&clear_data_btn, false, false, 0);
    data_row.pack_start(&data_status, false, false, 0);
    priv_box.pack_start(&data_row, false, false, 0);

    // Historial
    let hist_title = Label::new(Some("Historial"));
    hist_title.set_halign(Align::Start);
    style_class(&hist_title, "section-title");
    priv_box.pack_start(&hist_title, false, false, 8);
    let hist_row = GtkBox::new(Orientation::Horizontal, 8);
    let clear_hist_btn = Button::with_label("Borrar historial de este perfil");
    clear_hist_btn.set_relief(ReliefStyle::None);
    style_class(&clear_hist_btn, "text-button");
    let clear_all_hist_btn = Button::with_label("Borrar todo el historial");
    clear_all_hist_btn.set_relief(ReliefStyle::None);
    style_class(&clear_all_hist_btn, "text-button");
    let hist_status = Label::new(Some(&format!("Perfil actual: {profile_name}")));
    hist_status.set_halign(Align::Start);
    style_class(&hist_status, "dim");
    {
        let shared_click = shared.clone();
        let status = hist_status.clone();
        clear_hist_btn.connect_clicked(move |_| {
            let name = {
                let mut s = shared_click.borrow_mut();
                let name = s.profiles.get(s.active_profile).map(|p| p.name.clone()).unwrap_or_default();
                s.history.retain(|e| e.profile != name);
                persist_shared(&s);
                name
            };
            status.set_text(&format!("Historial borrado para el perfil {name}."));
        });
    }
    {
        let shared_click = shared.clone();
        let status = hist_status.clone();
        clear_all_hist_btn.connect_clicked(move |_| {
            let mut s = shared_click.borrow_mut();
            s.history.clear();
            persist_shared(&s);
            status.set_text("Se borró el historial de todos los perfiles.");
        });
    }
    hist_row.pack_start(&clear_hist_btn, false, false, 0);
    hist_row.pack_start(&clear_all_hist_btn, false, false, 0);
    priv_box.pack_start(&hist_row, false, false, 0);
    priv_box.pack_start(&hist_status, false, false, 0);

    stack.add_named(&priv_box, "privacidad");

    // ---------------------- Contraseñas y autocompletado ----------------------
    let auto_box = GtkBox::new(Orientation::Vertical, 12);
    style_class(&auto_box, "settings-page");

    let h = Label::new(Some("Contraseñas y autocompletado"));
    h.set_halign(Align::Start);
    style_class(&h, "settings-heading");
    auto_box.pack_start(&h, false, false, 0);

    let pm_check = CheckButton::with_label("Guardar contraseñas de las páginas (en este perfil)");
    pm_check.set_active(password_manager);
    {
        let shared_click = shared.clone();
        pm_check.connect_toggled(move |check| {
            crate::content::set_password_manager(&shared_click, check.is_active());
        });
    }
    auto_box.pack_start(&pm_check, false, false, 0);

    let af_check = CheckButton::with_label("Autocompletar formularios con mis datos guardados");
    af_check.set_active(form_autofill);
    {
        let shared_click = shared.clone();
        af_check.connect_toggled(move |check| {
            crate::content::set_form_autofill(&shared_click, check.is_active());
        });
    }
    auto_box.pack_start(&af_check, false, false, 0);

    let note = Label::new(Some("Las contraseñas y datos se guardan localmente en ~/.config/cutacuscat/config.json para el perfil activo. Las contraseñas se guardan en texto local (sin cifrado del sistema)."));
    note.set_halign(Align::Start);
    note.set_xalign(0.0);
    note.set_line_wrap(true);
    style_class(&note, "dim");
    auto_box.pack_start(&note, false, false, 0);

    // Datos de formulario
    let form_title = Label::new(Some("Datos para autocompletar formularios"));
    form_title.set_halign(Align::Start);
    style_class(&form_title, "section-title");
    auto_box.pack_start(&form_title, false, false, 8);

    let form_grid = gtk::Grid::new();
    form_grid.set_row_spacing(8);
    form_grid.set_column_spacing(10);

    fn labeled_entry(grid: &gtk::Grid, row: i32, label: &str, value: &str) -> Entry {
        let l = Label::new(Some(label));
        l.set_halign(Align::Start);
        grid.attach(&l, 0, row, 1, 1);
        let e = Entry::new();
        e.set_text(value);
        e.set_hexpand(true);
        grid.attach(&e, 1, row, 1, 1);
        e
    }
    let name_entry = labeled_entry(&form_grid, 0, "Nombre completo", &form_data.full_name);
    let email_entry = labeled_entry(&form_grid, 1, "Correo", &form_data.email);
    let phone_entry = labeled_entry(&form_grid, 2, "Teléfono", &form_data.phone);
    let address_entry = labeled_entry(&form_grid, 3, "Dirección", &form_data.address);
    let city_entry = labeled_entry(&form_grid, 4, "Ciudad", &form_data.city);
    let country_entry = labeled_entry(&form_grid, 5, "País", &form_data.country);
    let zip_entry = labeled_entry(&form_grid, 6, "Código postal", &form_data.zip);
    auto_box.pack_start(&form_grid, false, false, 0);

    let form_actions = GtkBox::new(Orientation::Horizontal, 8);
    let save_form = Button::with_label("Guardar datos de formulario");
    save_form.set_relief(ReliefStyle::None);
    style_class(&save_form, "text-button");
    let form_status = Label::new(Some(""));
    form_status.set_halign(Align::Start);
    style_class(&form_status, "dim");
    {
        let shared_click = shared.clone();
        let status = form_status.clone();
        let ne = name_entry.clone();
        let ee = email_entry.clone();
        let pe = phone_entry.clone();
        let ae = address_entry.clone();
        let ce = city_entry.clone();
        let coe = country_entry.clone();
        let ze = zip_entry.clone();
        save_form.connect_clicked(move |_| {
            let mut s = shared_click.borrow_mut();
            let active = s.active_profile;
            if let Some(profile) = s.profiles.get_mut(active) {
                profile.form_data = FormData {
                    full_name: ne.text().trim().to_string(),
                    email: ee.text().trim().to_string(),
                    phone: pe.text().trim().to_string(),
                    address: ae.text().trim().to_string(),
                    city: ce.text().trim().to_string(),
                    country: coe.text().trim().to_string(),
                    zip: ze.text().trim().to_string(),
                };
            }
            persist_shared(&s);
            status.set_text("Datos de formulario guardados.");
        });
    }
    form_actions.pack_start(&save_form, false, false, 0);
    form_actions.pack_start(&form_status, false, false, 0);
    auto_box.pack_start(&form_actions, false, false, 0);

    // Contraseñas guardadas
    let pw_title = Label::new(Some("Contraseñas guardadas"));
    pw_title.set_halign(Align::Start);
    style_class(&pw_title, "section-title");
    auto_box.pack_start(&pw_title, false, false, 8);

    let (pw_scroll, pw_list) = make_list_scroller();
    pw_scroll.set_min_content_height(180);
    auto_box.pack_start(&pw_scroll, true, true, 0);
    rebuild_passwords_list(shared, &pw_list);

    stack.add_named(&auto_box, "autocompletado");

    stack.set_visible_child_name("inicio");
    // marcar inicio activo
    if let Some(first) = nav_buttons.first() {
        first.style_context().add_class("active");
    }

    root.pack_start(&sidebar, false, false, 0);
    root.pack_start(&gtk::Separator::new(Orientation::Vertical), false, false, 0);
    root.pack_start(&stack_scroll, true, true, 0);
    area.pack_start(&root, true, true, 0);

    dialog.show_all();
    dialog.present();
}

// ---------------------------------------------------------------------------
// Administrador (contrasena: kiwi)
// ---------------------------------------------------------------------------

pub fn open_admin_dialog(shared: &SharedRef, window: &Window) {
    let unlocked = shared.borrow().admin_unlocked;

    if unlocked {
        let dialog = Dialog::new();
        dialog.set_title("Administrador");
        dialog.set_transient_for(Some(window));
        dialog.set_modal(true);
        dialog.add_button("Cerrar", ResponseType::Close);
        dialog.add_button("Bloquear", ResponseType::Yes);
        dialog.set_default_response(ResponseType::Close);

        let area = dialog.content_area();
        area.set_spacing(10);
        area.set_border_width(18);
        let message = Label::new(Some(
            "Panel de administrador.\nLos permisos especiales estan activos.",
        ));
        message.set_halign(Align::Start);
        area.pack_start(&message, false, false, 0);

        let shared_click = shared.clone();
        dialog.connect_response(move |dialog, response| {
            if response == ResponseType::Yes {
                shared_click.borrow_mut().admin_unlocked = false;
                update_admin_icons(&shared_click);
            }
            dialog.close();
        });
        dialog.show_all();
        dialog.present();
        return;
    }

    let dialog = Dialog::new();
    dialog.set_title("Administrador");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.add_button("Cancelar", ResponseType::Cancel);
    dialog.add_button("Desbloquear", ResponseType::Ok);
    dialog.set_default_response(ResponseType::Ok);

    let area = dialog.content_area();
    area.set_spacing(10);
    area.set_border_width(18);

    let intro = Label::new(Some("Introduce la contrasena de administrador:"));
    intro.set_halign(Align::Start);
    area.pack_start(&intro, false, false, 0);

    let password_entry = Entry::new();
    password_entry.set_visibility(false);
    password_entry.set_input_purpose(gtk::InputPurpose::Password);
    password_entry.set_activates_default(true);
    password_entry.set_placeholder_text(Some("Contrasena"));
    area.pack_start(&password_entry, false, false, 0);

    let error_label = Label::new(Some(""));
    error_label.set_halign(Align::Start);
    error_label.style_context().add_class("danger");
    area.pack_start(&error_label, false, false, 0);

    {
        let shared_click = shared.clone();
        let entry = password_entry.clone();
        let error = error_label.clone();
        let window_click = window.clone();
        dialog.connect_response(move |dialog, response| {
            if response == ResponseType::Ok {
                if entry.text().as_str() == ADMIN_PASSWORD {
                    shared_click.borrow_mut().admin_unlocked = true;
                    update_admin_icons(&shared_click);
                    dialog.close();
                    show_info(
                        &window_click,
                        "Administrador",
                        "Acceso de administrador concedido.",
                    );
                } else {
                    error.set_text("Contrasena incorrecta");
                    entry.set_text("");
                    entry.grab_focus();
                }
            } else {
                dialog.close();
            }
        });
    }

    dialog.show_all();
    dialog.present();
    password_entry.grab_focus();
}

pub fn show_info(parent: &Window, title: &str, text: &str) {
    let dialog = Dialog::new();
    dialog.set_title(title);
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);
    dialog.add_button("Aceptar", ResponseType::Close);
    dialog.set_default_response(ResponseType::Close);
    dialog.connect_response(|dialog, _| dialog.close());

    let area = dialog.content_area();
    area.set_spacing(10);
    area.set_border_width(18);
    let message = Label::new(Some(text));
    message.set_halign(Align::Start);
    area.pack_start(&message, false, false, 0);

    dialog.show_all();
    dialog.present();
}

pub fn open_about_dialog(window: &Window) {
    let dialog = Dialog::new();
    dialog.set_title("Acerca de Cutacuzcat");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.set_default_size(420, -1);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.connect_response(|dialog, _| dialog.close());

    let area = dialog.content_area();
    area.set_spacing(10);
    area.set_border_width(22);

    let logo = pixbuf_from_bytes(include_bytes!("../assets/logo.png"));
    let logo = logo.scale_simple(96, 96, gtk::gdk_pixbuf::InterpType::Bilinear);
    let image = Image::from_pixbuf(logo.as_ref());
    image.set_halign(Align::Center);
    area.pack_start(&image, false, false, 0);

    let name = Label::new(Some("Cutacuzcat"));
    name.set_halign(Align::Center);
    style_class(&name, "settings-heading");
    area.pack_start(&name, false, false, 0);

    let version = Label::new(Some("Navegador web liviano y seguro (Linux/Android)"));
    version.set_halign(Align::Center);
    style_class(&version, "dim");
    area.pack_start(&version, false, false, 0);

    let engine = Label::new(Some("Motor: Nova Motor\nCreado desde cero para optimizar todo a un 100%.\nPowered by Agdala."));
    engine.set_halign(Align::Center);
    engine.set_wrap(true);
    engine.set_justify(gtk::Justification::Center);
    area.pack_start(&engine, false, false, 4);

    let detail = Label::new(Some("Cómo funciona: Nova usa un broker seguro + renderer aislado por procesos/IPC, con límites de RAM, parseo/renderizado ligero y módulos de red/JS/seguridad (NovaShield) para cargar más rápido y con menos consumo."));
    detail.set_halign(Align::Center);
    detail.set_wrap(true);
    detail.set_justify(gtk::Justification::Center);
    style_class(&detail, "dim");
    area.pack_start(&detail, false, false, 4);

    let author = Label::new(Some("Este browser fue diseñado por Agdala 2026  🇸🇻"));
    author.set_halign(Align::Center);
    author.set_wrap(true);
    author.set_justify(gtk::Justification::Center);
    area.pack_start(&author, false, false, 4);

    let country = Label::new(Some("El Salvador"));
    country.set_halign(Align::Center);
    style_class(&country, "dim");
    area.pack_start(&country, false, false, 0);

    let mail = Label::new(Some("Envíale comentarios a: agdala.sv@gmail.com"));
    mail.set_halign(Align::Center);
    mail.set_selectable(true);
    area.pack_start(&mail, false, false, 4);

    dialog.show_all();
    dialog.present();
}


// ---------------------------------------------------------------------------
// Notas
// ---------------------------------------------------------------------------

pub fn open_notes_dialog(state: &Rc<RefCell<BrowserWindow>>) {
    let (shared, window, current_url) = {
        let s = state.borrow();
        let url = s.tabs.get(s.active_tab)
            .and_then(|t| t.webview.uri())
            .map(|u| u.to_string()).unwrap_or_default();
        (s.shared.clone(), s.window.clone(), url)
    };
    let Some(window) = window else { return };

    let dialog = Dialog::new();
    dialog.set_title("Notas");
    dialog.set_transient_for(Some(&window));
    dialog.set_modal(true);
    dialog.set_default_size(760, 520);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.connect_response(|d, _| d.close());

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(12);

    let root = GtkBox::new(Orientation::Horizontal, 10);

    let left = GtkBox::new(Orientation::Vertical, 6);
    left.set_size_request(260, -1);
    let list_title = Label::new(Some("Notas guardadas"));
    list_title.set_halign(Align::Start);
    style_class(&list_title, "section-title");
    left.pack_start(&list_title, false, false, 0);
    let (scroll, list) = make_list_scroller();
    scroll.set_min_content_height(360);
    left.pack_start(&scroll, true, true, 0);
    let new_btn = Button::with_label("Nueva nota");
    new_btn.set_relief(ReliefStyle::None);
    style_class(&new_btn, "text-button");
    left.pack_start(&new_btn, false, false, 0);

    let right = GtkBox::new(Orientation::Vertical, 6);
    right.set_hexpand(true);
    let form_title = Label::new(Some("Nota / instrucción"));
    form_title.set_halign(Align::Start);
    style_class(&form_title, "section-title");
    right.pack_start(&form_title, false, false, 0);

    let title_entry = Entry::new();
    title_entry.set_placeholder_text(Some("Título de la nota"));
    right.pack_start(&title_entry, false, false, 0);

    let url_entry = Entry::new();
    url_entry.set_placeholder_text(Some("Sitio o URL (opcional)"));
    url_entry.set_text(&current_url);
    right.pack_start(&url_entry, false, false, 0);

    let text_view = gtk::TextView::new();
    text_view.set_wrap_mode(gtk::WrapMode::WordChar);
    text_view.set_left_margin(8);
    text_view.set_right_margin(8);
    text_view.set_top_margin(8);
    text_view.set_bottom_margin(8);
    let text_scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    text_scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Automatic);
    text_scroll.set_min_content_height(260);
    text_scroll.set_hexpand(true);
    text_scroll.set_vexpand(true);
    text_scroll.add(&text_view);
    right.pack_start(&text_scroll, true, true, 0);

    let actions = GtkBox::new(Orientation::Horizontal, 8);
    let save_btn = Button::with_label("Guardar nota");
    save_btn.set_relief(ReliefStyle::None);
    style_class(&save_btn, "text-button");
    let delete_btn = Button::with_label("Borrar nota");
    delete_btn.set_relief(ReliefStyle::None);
    style_class(&delete_btn, "text-button");
    let status = Label::new(Some(""));
    style_class(&status, "dim");
    actions.pack_start(&save_btn, false, false, 0);
    actions.pack_start(&delete_btn, false, false, 0);
    actions.pack_start(&status, false, false, 0);
    right.pack_start(&actions, false, false, 0);

    root.pack_start(&left, false, false, 0);
    root.pack_start(&gtk::Separator::new(Orientation::Vertical), false, false, 0);
    root.pack_start(&right, true, true, 0);
    area.pack_start(&root, true, true, 0);

    let selected_index: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));

    fn load_note_into_form(note: &Note, title_entry: &Entry, url_entry: &Entry, text_view: &gtk::TextView) {
        title_entry.set_text(&note.title);
        url_entry.set_text(&note.url);
        if let Some(buf) = text_view.buffer() {
            buf.set_text(&note.content);
        }
    }

    fn refresh_notes_list(shared: &SharedRef, list: &GtkBox, selected: &Rc<RefCell<Option<usize>>>, title_entry: &Entry, url_entry: &Entry, text_view: &gtk::TextView) {
        clear_container(list);
        let notes = shared.borrow().notes.clone();
        if notes.is_empty() {
            let empty = Label::new(Some("Sin notas guardadas."));
            empty.set_halign(Align::Start);
            style_class(&empty, "dim");
            list.pack_start(&empty, false, false, 0);
        } else {
            for (i, note) in notes.iter().enumerate().rev() {
                let btn = Button::new();
                btn.set_relief(ReliefStyle::None);
                style_class(&btn, "list-button");
                let col = GtkBox::new(Orientation::Vertical, 2);
                let t = if note.title.trim().is_empty() { "(Sin título)".to_string() } else { note.title.clone() };
                let tl = Label::new(Some(&t));
                tl.set_halign(Align::Start); tl.set_xalign(0.0);
                tl.set_ellipsize(gtk::pango::EllipsizeMode::End);
                col.pack_start(&tl, false, false, 0);
                let sub = if note.url.trim().is_empty() { "Nota general".to_string() } else { note.url.clone() };
                let sl = Label::new(Some(&sub));
                sl.set_halign(Align::Start); sl.set_xalign(0.0);
                sl.set_ellipsize(gtk::pango::EllipsizeMode::End);
                style_class(&sl, "dim");
                col.pack_start(&sl, false, false, 0);
                btn.add(&col);
                let shared_c = shared.clone();
                let sel = selected.clone();
                let te = title_entry.clone();
                let ue = url_entry.clone();
                let tv = text_view.clone();
                let list_c = list.clone();
                btn.connect_clicked(move |_| {
                    *sel.borrow_mut() = Some(i);
                    let notes = shared_c.borrow().notes.clone();
                    if let Some(note) = notes.get(i) {
                        load_note_into_form(note, &te, &ue, &tv);
                    }
                    refresh_notes_list(&shared_c, &list_c, &sel, &te, &ue, &tv);
                });
                // highlight selected
                if *selected.borrow() == Some(i) {
                    btn.style_context().add_class("active");
                }
                list.pack_start(&btn, false, false, 0);
            }
        }
        list.show_all();
    }

    refresh_notes_list(&shared, &list, &selected_index, &title_entry, &url_entry, &text_view);

    {
        let te = title_entry.clone(); let ue = url_entry.clone(); let tv = text_view.clone();
        let sel = selected_index.clone(); let status_c = status.clone();
        new_btn.connect_clicked(move |_| {
            *sel.borrow_mut() = None;
            te.set_text("");
            ue.set_text("");
            if let Some(buf) = tv.buffer() { buf.set_text(""); }
            status_c.set_text("Nueva nota.");
        });
    }
    {
        let shared_c = shared.clone(); let sel = selected_index.clone();
        let te = title_entry.clone(); let ue = url_entry.clone(); let tv = text_view.clone();
        let status_c = status.clone(); let list_c = list.clone();
        save_btn.connect_clicked(move |_| {
            let title = te.text().trim().to_string();
            let url = ue.text().trim().to_string();
            let content = tv.buffer().map(|b| {
                let (start, end) = b.bounds();
                b.text(&start, &end, false).map(|t| t.to_string()).unwrap_or_default()
            }).unwrap_or_default();
            if title.is_empty() && content.trim().is_empty() {
                status_c.set_text("Escribe un título o contenido.");
                return;
            }
            let mut s = shared_c.borrow_mut();
            let note = Note { title, url, content, created_at: now_unix() };
            if let Some(i) = *sel.borrow() {
                if let Some(existing) = s.notes.get_mut(i) {
                    let created = existing.created_at;
                    *existing = note;
                    existing.created_at = created;
                    status_c.set_text("Nota actualizada.");
                }
            } else {
                s.notes.push(note);
                *sel.borrow_mut() = Some(s.notes.len() - 1);
                status_c.set_text("Nota guardada.");
            }
            persist_shared(&s);
            drop(s);
            refresh_notes_list(&shared_c, &list_c, &sel, &te, &ue, &tv);
        });
    }
    {
        let shared_c = shared.clone(); let sel = selected_index.clone();
        let te = title_entry.clone(); let ue = url_entry.clone(); let tv = text_view.clone();
        let status_c = status.clone(); let list_c = list.clone();
        delete_btn.connect_clicked(move |_| {
            let mut s = shared_c.borrow_mut();
            if let Some(i) = *sel.borrow() {
                if i < s.notes.len() {
                    s.notes.remove(i);
                    *sel.borrow_mut() = None;
                    persist_shared(&s);
                    te.set_text(""); ue.set_text(""); if let Some(buf) = tv.buffer() { buf.set_text(""); }
                    status_c.set_text("Nota borrada.");
                }
            } else {
                status_c.set_text("Selecciona una nota para borrar.");
            }
            drop(s);
            refresh_notes_list(&shared_c, &list_c, &sel, &te, &ue, &tv);
        });
    }

    dialog.show_all();
    dialog.present();
}

// ---------------------------------------------------------------------------
// Complementos (add-ons) - gestor local de scripts/estilos de usuario
// ---------------------------------------------------------------------------

pub fn open_addons_dialog(shared: &SharedRef, window: &Window) {
    let dialog = Dialog::new();
    dialog.set_title("Complementos");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.set_default_size(760, 520);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.connect_response(|d, _| d.close());

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(12);

    let info = Label::new(Some("Complementos (modo compatible): puedes instalar scripts/estilos desde archivo local o URL (.js/.css). Para paquetes Chrome/Firefox (.crx/.xpi) se intenta extraer código compatible, pero las WebExtensions completas no son 100% compatibles en WebKitGTK. Usa el botón Activar/Desactivar en cada complemento."));
    info.set_halign(Align::Start);
    info.set_xalign(0.0);
    info.set_line_wrap(true);
    style_class(&info, "dim");
    area.pack_start(&info, false, false, 0);

    let (scroll, list) = make_list_scroller();
    scroll.set_min_content_height(220);
    area.pack_start(&scroll, true, true, 0);

    let form = GtkBox::new(Orientation::Vertical, 6);
    let name_entry = Entry::new(); name_entry.set_placeholder_text(Some("Nombre del complemento"));
    form.pack_start(&name_entry, false, false, 0);
    let kind_row = GtkBox::new(Orientation::Horizontal, 8);
    let kind_entry = Entry::new(); kind_entry.set_placeholder_text(Some("Tipo: userscript o userstyle"));
    kind_entry.set_hexpand(true);
    kind_row.pack_start(&kind_entry, true, true, 0);
    let chrome_check = CheckButton::with_label("Marcado como compatible Chrome");
    let firefox_check = CheckButton::with_label("Marcado como compatible Firefox");
    kind_row.pack_start(&chrome_check, false, false, 0);
    kind_row.pack_start(&firefox_check, false, false, 0);
    form.pack_start(&kind_row, false, false, 0);
    let source_view = gtk::TextView::new();
    source_view.set_wrap_mode(gtk::WrapMode::WordChar);
    let src_scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    src_scroll.set_min_content_height(120);
    src_scroll.add(&source_view);
    form.pack_start(&src_scroll, true, true, 0);

    let actions = GtkBox::new(Orientation::Horizontal, 8);
    let add_btn = Button::with_label("Agregar");
    add_btn.set_relief(ReliefStyle::None); style_class(&add_btn, "text-button");
    let file_btn = Button::with_label("Desde archivo local...");
    file_btn.set_relief(ReliefStyle::None); style_class(&file_btn, "text-button");
    let url_btn = Button::with_label("Desde internet (URL)...");
    url_btn.set_relief(ReliefStyle::None); style_class(&url_btn, "text-button");
    let status = Label::new(Some("")); style_class(&status, "dim");
    actions.pack_start(&add_btn, false, false, 0);
    actions.pack_start(&file_btn, false, false, 0);
    actions.pack_start(&url_btn, false, false, 0);
    actions.pack_start(&status, false, false, 0);
    form.pack_start(&actions, false, false, 0);
    area.pack_start(&form, false, false, 0);

    fn refresh_addons(shared: &SharedRef, list: &GtkBox) {
        clear_container(list);
        let addons = shared.borrow().addons.clone();
        if addons.is_empty() {
            let empty = Label::new(Some("No hay complementos instalados."));
            empty.set_halign(Align::Start); style_class(&empty, "dim");
            list.pack_start(&empty, false, false, 0);
        } else {
            for (i, addon) in addons.iter().enumerate() {
                let row = GtkBox::new(Orientation::Horizontal, 8);
                let col = GtkBox::new(Orientation::Vertical, 2); col.set_hexpand(true);
                let name = Label::new(Some(&addon.name)); name.set_halign(Align::Start);
                col.pack_start(&name, false, false, 0);
                let meta = format!("Tipo: {} · {} · Chrome: {} · Firefox: {}",
                    addon.kind,
                    if addon.enabled { "activado" } else { "desactivado" },
                    if addon.compatible_chrome { "sí" } else { "no" },
                    if addon.compatible_firefox { "sí" } else { "no" });
                let ml = Label::new(Some(&meta)); ml.set_halign(Align::Start); style_class(&ml, "dim");
                col.pack_start(&ml, false, false, 0);
                row.pack_start(&col, true, true, 0);
                let toggle = Button::with_label(if addon.enabled { "Desactivar" } else { "Activar" });
                toggle.set_relief(ReliefStyle::None); style_class(&toggle, "text-button");
                let remove = Button::with_label("Quitar");
                remove.set_relief(ReliefStyle::None); style_class(&remove, "text-button");
                let shared_c = shared.clone(); let list_c = list.clone();
                toggle.connect_clicked(move |_| {
                    let mut s = shared_c.borrow_mut();
                    if let Some(a) = s.addons.get_mut(i) { a.enabled = !a.enabled; }
                    persist_shared(&s); drop(s);
                    crate::content::refresh_all_content(&shared_c, true);
                    refresh_addons(&shared_c, &list_c);
                });
                let shared_c2 = shared.clone(); let list_c2 = list.clone();
                remove.connect_clicked(move |_| {
                    let mut s = shared_c2.borrow_mut();
                    if i < s.addons.len() { s.addons.remove(i); }
                    persist_shared(&s); drop(s);
                    crate::content::refresh_all_content(&shared_c2, true);
                    refresh_addons(&shared_c2, &list_c2);
                });
                row.pack_start(&toggle, false, false, 0);
                row.pack_start(&remove, false, false, 0);
                list.pack_start(&row, false, false, 0);
            }
        }
        list.show_all();
    }

    refresh_addons(shared, &list);

    {
        let shared_c = shared.clone(); let list_c = list.clone(); let status_c = status.clone();
        let ne = name_entry.clone(); let ke = kind_entry.clone(); let sv = source_view.clone();
        let cc = chrome_check.clone(); let fc = firefox_check.clone();
        add_btn.connect_clicked(move |_| {
            let name = ne.text().trim().to_string();
            let kind = ke.text().trim().to_lowercase();
            let source = sv.buffer().map(|b| { let (s,e)=b.bounds(); b.text(&s,&e,false).map(|t|t.to_string()).unwrap_or_default() }).unwrap_or_default();
            if name.is_empty() || source.trim().is_empty() {
                status_c.set_text("Nombre y código/contenido son obligatorios.");
                return;
            }
            let kind = if kind.contains("style") || kind == "css" || kind == "userstyle" { "userstyle".to_string() } else { "userscript".to_string() };
            let mut s = shared_c.borrow_mut();
            s.addons.push(Addon { name, kind, source, enabled: true, compatible_chrome: cc.is_active(), compatible_firefox: fc.is_active() });
            persist_shared(&s); drop(s);
            crate::content::refresh_all_content(&shared_c, true);
            ne.set_text(""); ke.set_text(""); if let Some(b)=sv.buffer(){b.set_text("");}
            status_c.set_text("Complemento guardado (modo compatible básico).");
            refresh_addons(&shared_c, &list_c);
        });
    }

    // Agregar desde archivo local
    {
        let shared_c = shared.clone();
        let list_c = list.clone();
        let status_c = status.clone();
        let win = window.clone();
        file_btn.connect_clicked(move |_| {
            let chooser = gtk::FileChooserNative::new(
                Some("Seleccionar complemento (.js, .css, .xpi, .crx, .zip)"),
                Some(&win),
                gtk::FileChooserAction::Open,
                Some("Agregar"),
                Some("Cancelar"),
            );
            let filter = gtk::FileFilter::new();
            filter.set_name(Some("Complementos"));
            filter.add_pattern("*.js");
            filter.add_pattern("*.css");
            filter.add_pattern("*.xpi");
            filter.add_pattern("*.crx");
            filter.add_pattern("*.zip");
            gtk::prelude::FileChooserExt::add_filter(&chooser, filter);
            let response = chooser.run();
            if response == gtk::ResponseType::Accept {
                if let Some(path) = chooser.filename() {
                    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Complemento").to_string();
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                    let (kind, source) = if ext == "css" {
                        ("userstyle".to_string(), std::fs::read_to_string(&path).unwrap_or_default())
                    } else if ext == "js" {
                        ("userscript".to_string(), std::fs::read_to_string(&path).unwrap_or_default())
                    } else {
                        // .xpi/.crx/.zip: best-effort extract js/css via python
                        let out = std::process::Command::new("python3")
                            .arg("-c")
                            .arg("import sys,zipfile,os\np=sys.argv[1]\ntry:\n z=zipfile.ZipFile(p)\n names=z.namelist()\n js=[n for n in names if n.endswith('.js') and not n.endswith('.min.js')]\n css=[n for n in names if n.endswith('.css')]\n pick=(js+css+ [n for n in names if n.endswith('.js')])[:1]\n if not pick:\n  print(''); sys.exit(0)\n data=z.read(pick[0]).decode('utf-8','ignore')\n print(pick[0]+'\\n---CUTACUZCAT---\\n'+data)\nexcept Exception:\n print('')")
                            .arg(&path)
                            .output();
                        let text = out.ok().and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
                        if text.contains("---CUTACUZCAT---") {
                            let mut parts = text.splitn(2, "\n---CUTACUZCAT---\n");
                            let picked = parts.next().unwrap_or("").to_string();
                            let data = parts.next().unwrap_or("").to_string();
                            let kind = if picked.ends_with(".css") { "userstyle" } else { "userscript" };
                            (kind.to_string(), data)
                        } else {
                            ("userscript".to_string(), String::new())
                        }
                    };
                    if source.trim().is_empty() {
                        status_c.set_text("No se pudo leer el complemento. Para Chrome/Firefox usa .js/.css o un paquete con scripts.");
                    } else {
                        let mut s = shared_c.borrow_mut();
                        s.addons.push(Addon { name: name.clone(), kind, source, enabled: true, compatible_chrome: true, compatible_firefox: true });
                        persist_shared(&s); drop(s);
                        crate::content::refresh_all_content(&shared_c, true);
                        status_c.set_text(&format!("Complemento agregado: {name}"));
                        refresh_addons(&shared_c, &list_c);
                    }
                }
            }
        });
    }

    // Agregar desde internet (URL)
    {
        let shared_c = shared.clone();
        let list_c = list.clone();
        let status_c = status.clone();
        let win = window.clone();
        url_btn.connect_clicked(move |_| {
            let d = Dialog::new();
            d.set_title("Agregar complemento desde internet");
            d.set_transient_for(Some(&win));
            d.set_modal(true);
            d.add_button("Cancelar", ResponseType::Cancel);
            d.add_button("Descargar", ResponseType::Ok);
            let area = d.content_area(); area.set_spacing(8); area.set_border_width(12);
            let e = Entry::new();
            e.set_placeholder_text(Some("https://.../script.user.js o .css o .xpi/.crx"));
            e.set_width_chars(60);
            area.pack_start(&e, false, false, 0);
            let hint = Label::new(Some("Compatible básico: scripts/estilos directos (.js/.css). Para extensiones Chrome/Firefox se intenta extraer script/estilo del paquete."));
            hint.set_line_wrap(true); hint.set_halign(Align::Start); hint.set_xalign(0.0); style_class(&hint, "dim");
            area.pack_start(&hint, false, false, 0);
            d.show_all();
            let resp = d.run();
            let url = e.text().trim().to_string();
            d.close();
            if resp != ResponseType::Ok || url.is_empty() { return; }
            // download
            let tmp = std::env::temp_dir().join(format!("cutacuzcat-addon-{}", now_unix()));
            let out = std::process::Command::new("curl").arg("-L").arg("-sS").arg("-o").arg(&tmp).arg(&url).output();
            if out.is_err() {
                status_c.set_text("No se pudo descargar (requiere curl).");
                return;
            }
            let lower = url.to_lowercase();
            let (kind, source) = if lower.ends_with(".css") {
                ("userstyle".to_string(), std::fs::read_to_string(&tmp).unwrap_or_default())
            } else if lower.ends_with(".js") || lower.contains(".user.js") {
                ("userscript".to_string(), std::fs::read_to_string(&tmp).unwrap_or_default())
            } else if lower.ends_with(".xpi") || lower.ends_with(".crx") || lower.ends_with(".zip") {
                let out2 = std::process::Command::new("python3")
                    .arg("-c")
                    .arg("import sys,zipfile\np=sys.argv[1]\ntry:\n z=zipfile.ZipFile(p)\n names=z.namelist()\n js=[n for n in names if n.endswith('.js') and not n.endswith('.min.js')]\n css=[n for n in names if n.endswith('.css')]\n pick=(js+css+ [n for n in names if n.endswith('.js')])[:1]\n if not pick:\n  print(''); sys.exit(0)\n data=z.read(pick[0]).decode('utf-8','ignore')\n print(pick[0]+'\\n---CUTACUZCAT---\\n'+data)\nexcept Exception:\n print('')")
                    .arg(&tmp)
                    .output();
                let text = out2.ok().and_then(|o| String::from_utf8(o.stdout).ok()).unwrap_or_default();
                if text.contains("---CUTACUZCAT---") {
                    let mut parts = text.splitn(2, "\n---CUTACUZCAT---\n");
                    let picked = parts.next().unwrap_or("").to_string();
                    let data = parts.next().unwrap_or("").to_string();
                    let kind = if picked.ends_with(".css") { "userstyle" } else { "userscript" };
                    (kind.to_string(), data)
                } else {
                    ("userscript".to_string(), String::new())
                }
            } else {
                // try as script
                ("userscript".to_string(), std::fs::read_to_string(&tmp).unwrap_or_default())
            };
            let _ = std::fs::remove_file(&tmp);
            if source.trim().is_empty() {
                status_c.set_text("No se pudo extraer un script/estilo compatible desde esa URL.");
                return;
            }
            let name = url.rsplit('/').next().unwrap_or("Complemento").split('?').next().unwrap_or("Complemento").to_string();
            let mut s = shared_c.borrow_mut();
            s.addons.push(Addon { name: name.clone(), kind, source, enabled: true, compatible_chrome: lower.contains("chrome") || lower.ends_with(".crx"), compatible_firefox: lower.contains("mozilla") || lower.ends_with(".xpi") });
            persist_shared(&s); drop(s);
            crate::content::refresh_all_content(&shared_c, true);
            status_c.set_text(&format!("Complemento descargado: {name}"));
            refresh_addons(&shared_c, &list_c);
        });
    }

    dialog.show_all();
    dialog.present();
}

// ---------------------------------------------------------------------------
// Cookies / Historial en gráfico (estilo Obsidian) por día/semana/mes
// ---------------------------------------------------------------------------

fn period_key(ts: i64, mode: &str) -> String {
    // ts is unix seconds
    let days = ts / 86400;
    match mode {
        "day" => format!("Día {}", days),
        "week" => format!("Semana {}", days / 7),
        "month" => format!("Mes {}", days / 30),
        _ => format!("Día {}", days),
    }
}

#[derive(Clone, Debug)]
struct GraphNode {
    site: String,
    x: f64,
    y: f64,
    r: f64,
}

pub fn open_cookies_graph_dialog(state: &Rc<RefCell<BrowserWindow>>) {
    let (shared, window) = {
        let s = state.borrow();
        (s.shared.clone(), s.window.clone())
    };
    let Some(window) = window else { return };

    let dialog = Dialog::new();
    dialog.set_title("Cookies e historial (gráfico)");
    dialog.set_transient_for(Some(&window));
    dialog.set_modal(true);
    dialog.set_default_size(980, 700);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.connect_response(|d,_| d.close());

    let area = dialog.content_area();
    area.set_spacing(8); area.set_border_width(12);

    let top = GtkBox::new(Orientation::Horizontal, 8);
    let title = Label::new(Some("Gráfico de sitios navegados (historial)"));
    title.set_halign(Align::Start); style_class(&title, "section-title");
    top.pack_start(&title, false, false, 0);
    let mode_combo = gtk::ComboBoxText::new();
    mode_combo.append(Some("day"), "Por día");
    mode_combo.append(Some("week"), "Por semana");
    mode_combo.append(Some("month"), "Por mes");
    mode_combo.set_active_id(Some("day"));
    top.pack_end(&mode_combo, false, false, 0);
    let mode_label = Label::new(Some("Agrupar:")); style_class(&mode_label, "dim");
    top.pack_end(&mode_label, false, false, 0);
    area.pack_start(&top, false, false, 0);

    let info = Label::new(Some("Vista gráfica estilo mapa (nodos): periodos y sitios visitados. 1 clic: ver pestañas/páginas visitadas del sitio. 2 clic: abrir esa página."));
    info.set_halign(Align::Start); info.set_xalign(0.0); info.set_line_wrap(true); style_class(&info, "dim");
    area.pack_start(&info, false, false, 0);

    let drawing = gtk::DrawingArea::new();
    drawing.set_hexpand(true); drawing.set_vexpand(true);
    drawing.set_size_request(900, 420);
    drawing.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_hexpand(true); scroll.set_vexpand(true);
    scroll.set_min_content_height(320);
    scroll.add(&drawing);
    area.pack_start(&scroll, true, true, 0);

    let legend = Label::new(Some("Haz clic en un sitio (nodo verde) para ver sus páginas visitadas."));
    legend.set_halign(Align::Start); style_class(&legend, "dim");
    area.pack_start(&legend, false, false, 0);

    let detail_title = Label::new(Some("Páginas/pestañas visitadas en el sitio seleccionado"));
    detail_title.set_halign(Align::Start); style_class(&detail_title, "section-title");
    area.pack_start(&detail_title, false, false, 0);

    let (detail_scroll, detail_list) = make_list_scroller();
    detail_scroll.set_min_content_height(140);
    area.pack_start(&detail_scroll, false, true, 0);

    let nodes: Rc<RefCell<Vec<GraphNode>>> = Rc::new(RefCell::new(Vec::new()));
    let selected_site: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    fn fill_site_entries(state: &Rc<RefCell<BrowserWindow>>, dialog: &Dialog, list: &GtkBox, site: &str) {
        clear_container(list);
        let (shared, profile_name) = {
            let s = state.borrow();
            let sh = s.shared.clone();
            let profile = sh.borrow().profiles.get(sh.borrow().active_profile).map(|p| p.name.clone()).unwrap_or_default();
            (sh, profile)
        };
        let mut entries: Vec<HistoryEntry> = shared.borrow().history.iter()
            .filter(|e| e.profile == profile_name && host_from_url(&e.url) == site)
            .cloned().collect();
        entries.reverse();
        if entries.is_empty() {
            let empty = Label::new(Some("No hay páginas para este sitio."));
            empty.set_halign(Align::Start); style_class(&empty, "dim");
            list.pack_start(&empty, false, false, 0);
        } else {
            for entry in entries.into_iter().take(80) {
                let btn = Button::new();
                btn.set_relief(ReliefStyle::None);
                style_class(&btn, "list-button");
                btn.set_tooltip_text(Some(&entry.url));
                let col = GtkBox::new(Orientation::Vertical, 2);
                let t = if entry.title.trim().is_empty() { host_from_url(&entry.url) } else { entry.title.clone() };
                let tl = Label::new(Some(&t));
                tl.set_halign(Align::Start); tl.set_xalign(0.0); tl.set_ellipsize(gtk::pango::EllipsizeMode::End); tl.set_max_width_chars(80);
                col.pack_start(&tl, false, false, 0);
                let sl = Label::new(Some(&entry.url));
                sl.set_halign(Align::Start); sl.set_xalign(0.0); sl.set_ellipsize(gtk::pango::EllipsizeMode::End); sl.set_max_width_chars(90);
                style_class(&sl, "dim");
                col.pack_start(&sl, false, false, 0);
                btn.add(&col);
                let st = state.clone();
                let dlg = dialog.clone();
                let url = entry.url.clone();
                btn.connect_clicked(move |_| {
                    navigate(&st, &url);
                    dlg.close();
                });
                list.pack_start(&btn, false, false, 0);
            }
        }
        list.show_all();
    }

    let shared_draw = shared.clone();
    let mode_combo_draw = mode_combo.clone();
    let legend_draw = legend.clone();
    let nodes_draw = nodes.clone();
    let selected_draw = selected_site.clone();
    drawing.connect_draw(move |_, cr| {
        let mode = mode_combo_draw.active_id().map(|s| s.to_string()).unwrap_or_else(||"day".to_string());
        let history = shared_draw.borrow().history.clone();
        let mut buckets: std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>> = std::collections::BTreeMap::new();
        for entry in &history {
            let bucket = period_key(entry.time, &mode);
            let host = host_from_url(&entry.url);
            let host = if host.is_empty() { "(desconocido)".to_string() } else { host };
            *buckets.entry(bucket).or_default().entry(host).or_insert(0) += 1;
        }
        let max_buckets = 12usize;
        let bucket_keys: Vec<String> = buckets.keys().cloned().rev().take(max_buckets).collect::<Vec<_>>().into_iter().rev().collect();
        let mut site_counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for b in &bucket_keys {
            if let Some(m) = buckets.get(b) {
                for (site, c) in m { *site_counts.entry(site.clone()).or_insert(0) += c; }
            }
        }
        let mut sites: Vec<(String, usize)> = site_counts.into_iter().collect();
        sites.sort_by(|a,b| b.1.cmp(&a.1));
        sites.truncate(30);

        let width = 920.0_f64;
        let height = 420.0_f64;
        cr.set_source_rgb(0.06, 0.10, 0.18);
        cr.rectangle(0.0,0.0,width,height);
        let _ = cr.fill();

        nodes_draw.borrow_mut().clear();

        if bucket_keys.is_empty() || sites.is_empty() {
            cr.set_source_rgb(0.8,0.86,0.95);
            cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Normal);
            cr.set_font_size(16.0);
            cr.move_to(40.0, 60.0);
            let _ = cr.show_text("No hay historial para mostrar todavía.");
            legend_draw.set_text("Visita sitios para ver el gráfico.");
            return glib::Propagation::Proceed;
        }

        let left_x = 130.0;
        let right_x = 620.0;
        let top_y = 45.0;
        let bottom_y = 390.0;
        let bcount = bucket_keys.len().max(1) as f64;
        let scount = sites.len().max(1) as f64;
        let selected = selected_draw.borrow().clone();

        cr.set_source_rgba(0.35, 0.62, 1.0, 0.25);
        cr.set_line_width(1.0);
        for (bi, b) in bucket_keys.iter().enumerate() {
            let by = top_y + (bi as f64 + 0.5) * ((bottom_y-top_y)/bcount);
            if let Some(m) = buckets.get(b) {
                for (si, (site,_)) in sites.iter().enumerate() {
                    if m.get(site).is_some() {
                        let sy = top_y + (si as f64 + 0.5) * ((bottom_y-top_y)/scount);
                        if selected.as_ref() == Some(site) {
                            cr.set_source_rgba(0.95, 0.75, 0.25, 0.55);
                            cr.set_line_width(2.0);
                        } else {
                            cr.set_source_rgba(0.35, 0.62, 1.0, 0.20);
                            cr.set_line_width(1.0);
                        }
                        cr.move_to(left_x+35.0, by);
                        cr.curve_to(320.0, by, 420.0, sy, right_x-20.0, sy);
                        let _ = cr.stroke();
                    }
                }
            }
        }

        for (bi, b) in bucket_keys.iter().enumerate() {
            let by = top_y + (bi as f64 + 0.5) * ((bottom_y-top_y)/bcount);
            cr.set_source_rgb(0.23, 0.51, 0.96);
            cr.arc(left_x, by, 10.0, 0.0, std::f64::consts::PI*2.0);
            let _ = cr.fill();
            cr.set_source_rgb(0.90,0.94,1.0);
            cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Normal);
            cr.set_font_size(11.0);
            cr.move_to(15.0, by+4.0);
            let _ = cr.show_text(b);
        }

        let mut new_nodes = Vec::new();
        for (si, (site, count)) in sites.iter().enumerate() {
            let sy = top_y + (si as f64 + 0.5) * ((bottom_y-top_y)/scount);
            let r = (5.0 + (*count as f64).min(10.0)).min(13.0);
            let is_sel = selected.as_ref() == Some(site);
            if is_sel {
                cr.set_source_rgb(0.98, 0.75, 0.20);
            } else {
                cr.set_source_rgb(0.20, 0.78, 0.65);
            }
            cr.arc(right_x, sy, r, 0.0, std::f64::consts::PI*2.0);
            let _ = cr.fill();
            cr.set_source_rgb(0.86,0.92,0.98);
            cr.set_font_size(11.0);
            cr.move_to(right_x + 16.0, sy+4.0);
            let label = if site.len() > 34 { format!("{}…", &site[..34]) } else { site.clone() };
            let _ = cr.show_text(&label);
            new_nodes.push(GraphNode { site: site.clone(), x: right_x, y: sy, r: r + 4.0 });
        }
        *nodes_draw.borrow_mut() = new_nodes;

        legend_draw.set_text(&format!("{} periodos · {} sitios. 1 clic: ver páginas. 2 clic: abrir página.", bucket_keys.len(), sites.len()));
        glib::Propagation::Proceed
    });

    let drawing_refresh = drawing.clone();
    mode_combo.connect_changed(move |_| {
        drawing_refresh.queue_draw();
    });

    // Click / double-click on nodes
    {
        let nodes_click = nodes.clone();
        let selected_click = selected_site.clone();
        let st = state.clone();
        let dialog_c = dialog.clone();
        let list_c = detail_list.clone();
        let legend_c = legend.clone();
        let drawing_c = drawing.clone();
        drawing.connect_button_press_event(move |_, event| {
            let (x, y) = event.position();
            let mut clicked: Option<String> = None;
            for node in nodes_click.borrow().iter() {
                let dx = x - node.x;
                let dy = y - node.y;
                if (dx*dx + dy*dy) <= (node.r * node.r) {
                    clicked = Some(node.site.clone());
                    break;
                }
            }
            if let Some(site) = clicked {
                *selected_click.borrow_mut() = Some(site.clone());
                legend_c.set_text(&format!("Sitio: {site} (1 clic: ver páginas abajo, 2 clic: abrir página)"));
                fill_site_entries(&st, &dialog_c, &list_c, &site);
                drawing_c.queue_draw();

                if event.event_type() == gdk::EventType::DoubleButtonPress {
                    // open most recent page for this site
                    let (shared, profile_name) = {
                        let s = st.borrow();
                        let sh = s.shared.clone();
                        let profile = sh.borrow().profiles.get(sh.borrow().active_profile).map(|p| p.name.clone()).unwrap_or_default();
                        (sh, profile)
                    };
                    let url = shared.borrow().history.iter().rev()
                        .find(|e| e.profile == profile_name && host_from_url(&e.url) == site)
                        .map(|e| e.url.clone());
                    if let Some(url) = url {
                        navigate(&st, &url);
                        dialog_c.close();
                    }
                }
            }
            glib::Propagation::Proceed
        });
    }

    dialog.show_all();
    dialog.present();
}

fn pixbuf_from_bytes(data: &'static [u8]) -> gtk::gdk_pixbuf::Pixbuf {
    let loader = gtk::gdk_pixbuf::PixbufLoader::new();
    loader.write(data).expect("No se pudo leer la imagen");
    loader.close().expect("No se pudo cerrar la imagen");
    loader.pixbuf().expect("Imagen no valida")
}


// ---------------------------------------------------------------------------
// Historial
// ---------------------------------------------------------------------------

pub fn open_history_dialog(state: &Rc<RefCell<BrowserWindow>>) {
    let (shared, window) = {
        let s = state.borrow();
        (s.shared.clone(), s.window.clone())
    };
    let Some(window) = window else { return };

    let dialog = Dialog::new();
    dialog.set_title("Historial");
    dialog.set_transient_for(Some(&window));
    dialog.set_modal(true);
    dialog.set_default_size(640, 480);
    dialog.add_button("Borrar historial", ResponseType::Apply);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.set_default_response(ResponseType::Close);

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(16);

    let profile_name = {
        let s = shared.borrow();
        s.profiles
            .get(s.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_default()
    };
    let header = Label::new(Some(&format!(
        "Historial reciente — perfil {profile_name}"
    )));
    header.set_halign(Align::Start);
    style_class(&header, "section-title");
    area.pack_start(&header, false, false, 0);

    let (scroll, list) = make_list_scroller();
    area.pack_start(&scroll, true, true, 0);
    fill_history_list(state, &list, &dialog);

    let shared_click = shared.clone();
    let st = state.clone();
    let list_click = list.clone();
    dialog.connect_response(move |dialog, response| match response {
        ResponseType::Apply => {
            let profile_name = {
                let s = shared_click.borrow();
                s.profiles
                    .get(s.active_profile)
                    .map(|p| p.name.clone())
                    .unwrap_or_default()
            };
            {
                let mut s = shared_click.borrow_mut();
                s.history.retain(|entry| entry.profile != profile_name);
                persist_shared(&s);
            }
            fill_history_list(&st, &list_click, dialog);
        }
        _ => dialog.close(),
    });

    dialog.show_all();
    dialog.present();
}

fn fill_history_list(
    state: &Rc<RefCell<BrowserWindow>>,
    list: &GtkBox,
    dialog: &Dialog,
) {
    clear_container(list);
    let (profile, entries) = {
        let shared = state.borrow().shared.clone();
        let s = shared.borrow();
        let profile = s
            .profiles
            .get(s.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let mut entries: Vec<HistoryEntry> = s
            .history
            .iter()
            .filter(|entry| entry.profile == profile)
            .cloned()
            .collect();
        entries.reverse();
        (profile, entries)
    };
    if entries.is_empty() {
        let empty = Label::new(Some(&format!("Sin historial para el perfil {profile}")));
        empty.set_halign(Align::Start);
        style_class(&empty, "dim");
        empty.set_margin_start(6);
        list.pack_start(&empty, false, false, 0);
    } else {
        for entry in entries {
            let title_text = if entry.title.trim().is_empty() {
                host_from_url(&entry.url)
            } else {
                entry.title.trim().to_string()
            };
            let button = Button::new();
            button.set_relief(ReliefStyle::None);
            button.set_can_focus(false);
            style_class(&button, "list-button");
            button.set_tooltip_text(Some(&entry.url));

            let col = GtkBox::new(Orientation::Vertical, 1);
            let title = Label::new(Some(&title_text));
            title.set_halign(Align::Start);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title.set_max_width_chars(64);
            let url_label = Label::new(Some(&entry.url));
            url_label.set_halign(Align::Start);
            url_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            url_label.set_max_width_chars(72);
            style_class(&url_label, "dim");
            col.pack_start(&title, false, false, 0);
            col.pack_start(&url_label, false, false, 0);
            button.add(&col);

            let st = state.clone();
            let url = entry.url.clone();
            let dlg = dialog.clone();
            button.connect_clicked(move |_| {
                navigate(&st, &url);
                dlg.close();
            });
            list.pack_start(&button, false, false, 0);
        }
    }
    list.show_all();
}

// ---------------------------------------------------------------------------
// Marcadores
// ---------------------------------------------------------------------------

pub fn open_bookmarks_dialog(state: &Rc<RefCell<BrowserWindow>>) {
    let (shared, window) = {
        let s = state.borrow();
        (s.shared.clone(), s.window.clone())
    };
    let Some(window) = window else { return };

    let dialog = Dialog::new();
    dialog.set_title("Marcadores");
    dialog.set_transient_for(Some(&window));
    dialog.set_modal(true);
    dialog.set_default_size(600, 440);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.set_default_response(ResponseType::Close);
    dialog.connect_response(|dialog, _| dialog.close());

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(16);

    let profile_name = {
        let s = shared.borrow();
        s.profiles
            .get(s.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_default()
    };
    let header = Label::new(Some(&format!(
        "Marcadores — perfil {profile_name}"
    )));
    header.set_halign(Align::Start);
    style_class(&header, "section-title");
    area.pack_start(&header, false, false, 0);

    let (scroll, list) = make_list_scroller();
    area.pack_start(&scroll, true, true, 0);
    fill_bookmarks_list(state, &list, &dialog);

    dialog.show_all();
    dialog.present();
}

fn fill_bookmarks_list(
    state: &Rc<RefCell<BrowserWindow>>,
    list: &GtkBox,
    dialog: &Dialog,
) {
    clear_container(list);
    let (profile, bookmarks) = {
        let shared = state.borrow().shared.clone();
        let s = shared.borrow();
        let profile = s
            .profiles
            .get(s.active_profile)
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let bookmarks = s
            .profiles
            .get(s.active_profile)
            .map(|p| p.bookmarks.clone())
            .unwrap_or_default();
        (profile, bookmarks)
    };
    if bookmarks.is_empty() {
        let empty = Label::new(Some(&format!("Sin marcadores en el perfil {profile}")));
        empty.set_halign(Align::Start);
        style_class(&empty, "dim");
        empty.set_margin_start(6);
        list.pack_start(&empty, false, false, 0);
    } else {
        for bookmark in bookmarks {
            let row = GtkBox::new(Orientation::Horizontal, 4);
            let open = Button::new();
            open.set_relief(ReliefStyle::None);
            open.set_can_focus(false);
            open.set_hexpand(true);
            style_class(&open, "list-button");
            open.set_tooltip_text(Some(&bookmark.url));

            let col = GtkBox::new(Orientation::Vertical, 1);
            let title = Label::new(Some(&bookmark.name));
            title.set_halign(Align::Start);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            title.set_max_width_chars(60);
            let url_label = Label::new(Some(&bookmark.url));
            url_label.set_halign(Align::Start);
            url_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            url_label.set_max_width_chars(68);
            style_class(&url_label, "dim");
            col.pack_start(&title, false, false, 0);
            col.pack_start(&url_label, false, false, 0);
            open.add(&col);

            let st = state.clone();
            let url = bookmark.url.clone();
            let dlg = dialog.clone();
            open.connect_clicked(move |_| {
                navigate(&st, &url);
                dlg.close();
            });
            row.pack_start(&open, true, true, 0);

            let remove = icon_button("list-remove-symbolic", "Quitar marcador");
            let st2 = state.clone();
            let url2 = bookmark.url.clone();
            let list2 = list.clone();
            let dlg2 = dialog.clone();
            remove.connect_clicked(move |_| {
                let shared = {
                    let s = st2.borrow();
                    s.shared.clone()
                };
                {
                    let mut s = shared.borrow_mut();
                    let index = s.active_profile;
                    if let Some(p) = s.profiles.get_mut(index) {
                        p.bookmarks.retain(|b| b.url != url2);
                    }
                    persist_shared(&s);
                }
                for window in live_windows(&shared) {
                    rebuild_bookmarks(&window);
                    update_star(&window);
                }
                fill_bookmarks_list(&st2, &list2, &dlg2);
            });
            row.pack_start(&remove, false, false, 0);
            list.pack_start(&row, false, false, 0);
        }
    }
    list.show_all();
}

// ---------------------------------------------------------------------------
// Descargas
// ---------------------------------------------------------------------------

pub fn open_downloads_dialog(shared: &SharedRef, window: &Window) {
    let dialog = Dialog::new();
    dialog.set_title("Descargas");
    dialog.set_transient_for(Some(window));
    dialog.set_modal(true);
    dialog.set_default_size(620, 440);
    dialog.add_button("Abrir carpeta", ResponseType::Apply);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.set_default_response(ResponseType::Close);

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(16);

    let header = Label::new(Some("Descargas"));
    header.set_halign(Align::Start);
    style_class(&header, "section-title");
    area.pack_start(&header, false, false, 0);

    let (scroll, list) = make_list_scroller();
    area.pack_start(&scroll, true, true, 0);
    fill_downloads_list(shared, &list);

    let shared_response = shared.clone();
    dialog.connect_response(move |dialog, response| match response {
        ResponseType::Apply => {
            let _ = std::process::Command::new("xdg-open")
                .arg(downloads_dir())
                .spawn();
        }
        _ => dialog.close(),
    });

    dialog.show_all();
    dialog.present();

    let dialog_timer = dialog.clone();
    let shared_timer = shared_response;
    let list_timer = list;
    glib::timeout_add_local(Duration::from_millis(400), move || {
        if !dialog_timer.is_visible() {
            return glib::ControlFlow::Break;
        }
        fill_downloads_list(&shared_timer, &list_timer);
        glib::ControlFlow::Continue
    });
}

fn fill_downloads_list(shared: &SharedRef, list: &GtkBox) {
    clear_container(list);
    let downloads: Vec<DownloadEntry> = {
        let mut entries = shared.borrow().downloads.clone();
        entries.reverse();
        entries
    };
    if downloads.is_empty() {
        let empty = Label::new(Some("No hay descargas todavia"));
        empty.set_halign(Align::Start);
        style_class(&empty, "dim");
        empty.set_margin_start(6);
        list.pack_start(&empty, false, false, 0);
    } else {
        for entry in downloads {
            let row = GtkBox::new(Orientation::Horizontal, 10);
            let icon = icon_image("folder-download-symbolic", 20);
            row.pack_start(&icon, false, false, 0);

            let col = GtkBox::new(Orientation::Vertical, 1);
            let name_text = if entry.private {
                format!("{}  (ventana privada)", entry.filename)
            } else {
                entry.filename.clone()
            };
            let name = Label::new(Some(&name_text));
            name.set_halign(Align::Start);
            name.set_ellipsize(gtk::pango::EllipsizeMode::End);
            name.set_max_width_chars(54);
            name.set_tooltip_text(Some(&entry.path));
            col.pack_start(&name, false, false, 0);

            let status_text = match &entry.status {
                DownloadStatus::Active => {
                    if entry.total > 0 {
                        let percent = (entry.received.min(entry.total) * 100 / entry.total).min(100);
                        format!("Descargando… {percent}%")
                    } else if entry.received > 0 {
                        format!("Descargando… {:.1} KB", entry.received as f64 / 1024.0)
                    } else {
                        "Descargando…".to_string()
                    }
                }
                DownloadStatus::Finished => "Completada".to_string(),
                DownloadStatus::Failed(message) => format!("Fallida: {message}"),
            };
            let status = Label::new(Some(&status_text));
            status.set_halign(Align::Start);
            style_class(&status, "dim");
            col.pack_start(&status, false, false, 0);

            row.pack_start(&col, true, true, 0);
            list.pack_start(&row, false, false, 0);
        }
    }
    list.show_all();
}

pub fn open_equalizer_dialog(shared: &SharedRef, parent: &Window) {
    let dialog = Dialog::new();
    dialog.set_title("Ecualizador / Volumen");
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);
    dialog.set_default_size(460, -1);
    dialog.add_button("Cerrar", ResponseType::Close);
    dialog.add_button("Aplicar", ResponseType::Ok);
    dialog.set_default_response(ResponseType::Ok);

    let area = dialog.content_area();
    area.set_spacing(8);
    area.set_border_width(16);

    let (enabled, preset, extra, gain, bass, mid, treble) = {
        let s = shared.borrow();
        (s.eq_enabled, s.eq_preset.clone(), s.eq_extra_volume, s.eq_gain, s.eq_bass, s.eq_mid, s.eq_treble)
    };

    let enable_cb = CheckButton::with_label("Activar ecualizador");
    enable_cb.set_active(enabled);
    let extra_cb = CheckButton::with_label("Extra volumen (>100%)");
    extra_cb.set_active(extra);

    let preset_combo = gtk::ComboBoxText::new();
    let presets = ["Flat","Rock","Metal","Hiphop","Pop","Jazz","Clasica","Voz","Manual"];
    for p in presets { preset_combo.append_text(p); }
    let idx = presets.iter().position(|p| *p == preset.as_str()).unwrap_or(0) as u32;
    preset_combo.set_active(Some(idx));

    let gain_adj = gtk::Adjustment::new(if gain<=0.0{1.0}else{gain}, 0.5, 2.0, 0.05, 0.1, 0.0);
    let gain_scale = gtk::Scale::new(Orientation::Horizontal, Some(&gain_adj));
    gain_scale.set_digits(2); gain_scale.set_hexpand(true);

    // Barras manuales
    let bars_box = GtkBox::new(Orientation::Vertical, 6);
    let bass_adj = gtk::Adjustment::new(bass, -10.0, 10.0, 0.5, 1.0, 0.0);
    let mid_adj = gtk::Adjustment::new(mid, -10.0, 10.0, 0.5, 1.0, 0.0);
    let treble_adj = gtk::Adjustment::new(treble, -10.0, 10.0, 0.5, 1.0, 0.0);
    let bass_scale = gtk::Scale::new(Orientation::Horizontal, Some(&bass_adj)); bass_scale.set_digits(1);
    let mid_scale = gtk::Scale::new(Orientation::Horizontal, Some(&mid_adj)); mid_scale.set_digits(1);
    let treble_scale = gtk::Scale::new(Orientation::Horizontal, Some(&treble_adj)); treble_scale.set_digits(1);
    bars_box.pack_start(&Label::new(Some("Graves (Bass)")), false, false, 0);
    bars_box.pack_start(&bass_scale, false, false, 0);
    bars_box.pack_start(&Label::new(Some("Medios (Mid)")), false, false, 0);
    bars_box.pack_start(&mid_scale, false, false, 0);
    bars_box.pack_start(&Label::new(Some("Agudos (Treble)")), false, false, 0);
    bars_box.pack_start(&treble_scale, false, false, 0);
    bars_box.set_visible(preset == "Manual");

    let toggle_bars = Button::with_label("Mostrar/Ocultar barras manuales");
    let bars_box_c = bars_box.clone();
    let preset_combo_c = preset_combo.clone();
    toggle_bars.connect_clicked(move |_| {
        let visible = !bars_box_c.is_visible();
        bars_box_c.set_visible(visible);
        if visible { preset_combo_c.set_active(Some(8)); } // Manual
    });

    area.pack_start(&enable_cb, false, false, 0);
    area.pack_start(&Label::new(Some("Preset:")), false, false, 0);
    area.pack_start(&preset_combo, false, false, 0);
    area.pack_start(&toggle_bars, false, false, 0);
    area.pack_start(&bars_box, false, false, 0);
    area.pack_start(&extra_cb, false, false, 0);
    area.pack_start(&Label::new(Some("Volumen (1.00 = 100%, hasta 2.00 = 200%)")), false, false, 0);
    area.pack_start(&gain_scale, false, false, 0);
    let hint = Label::new(Some("Activa el ecualizador y pulsa Aplicar. Las barras manuales permiten configurar Graves/Medios/Agudos."));
    hint.set_wrap(true); hint.set_halign(Align::Start); style_class(&hint, "dim");
    area.pack_start(&hint, false, false, 4);

    let shared_c = shared.clone();
    let dialog_c = dialog.clone();
    dialog.connect_response(move |_, resp| {
        if resp == ResponseType::Ok {
            let mut s = shared_c.borrow_mut();
            s.eq_enabled = enable_cb.is_active();
            s.eq_preset = preset_combo.active_text().map(|t| t.to_string()).unwrap_or_else(|| "Flat".into());
            s.eq_extra_volume = extra_cb.is_active();
            s.eq_gain = gain_scale.value();
            s.eq_bass = bass_scale.value();
            s.eq_mid = mid_scale.value();
            s.eq_treble = treble_scale.value();
            persist_shared(&s);
            drop(s);
            crate::webview::apply_equalizer_to_all(&shared_c);
        }
        dialog_c.close();
    });

    dialog.show_all();
    // ocultar barras si no es manual
    if preset != "Manual" { bars_box.set_visible(false); }
    dialog.present();
}
