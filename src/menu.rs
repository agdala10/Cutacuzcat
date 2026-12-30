use std::cell::RefCell;
use std::rc::Rc;

use gtk::gdk;
use gtk::gdk::keys::constants as keys;
use gtk::glib;
use gtk::prelude::*;
use gtk::{
    Box as GtkBox, Button, IconSize, Image, Label, Menu, MenuItem, Orientation, SeparatorMenuItem,
    Window,
};
use webkit2gtk::WebViewExt;

use crate::dialogs::{
    open_about_dialog, open_addons_dialog, open_bookmarks_dialog, open_cookies_graph_dialog,
    open_downloads_dialog, open_history_dialog, open_new_profile_dialog, open_notes_dialog,
};
use crate::model::*;
use crate::webview::*;

pub fn menu_item(icon: &str, text: &str, shortcut: Option<&str>) -> MenuItem {
    let item = MenuItem::new();
    let row = GtkBox::new(Orientation::Horizontal, 10);
    let image = icon_image(icon, 16);
    row.pack_start(&image, false, false, 0);
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    row.pack_start(&label, true, true, 0);
    if let Some(sc) = shortcut {
        let hint = Label::new(Some(sc));
        style_class(&hint, "menu-shortcut");
        row.pack_end(&hint, false, false, 0);
    }
    item.add(&row);
    item
}

fn submenu_item(icon: &str, text: &str) -> (MenuItem, Menu) {
    let item = MenuItem::new();
    let row = GtkBox::new(Orientation::Horizontal, 10);
    row.pack_start(&icon_image(icon, 16), false, false, 0);
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    row.pack_start(&label, true, true, 0);
    item.add(&row);
    let submenu = Menu::new();
    item.set_submenu(Some(&submenu));
    (item, submenu)
}

pub fn open_private_window(shared: &SharedRef) {
    let state = crate::create_browser_window(shared, true);
    show_window(&state);
}

pub fn popup_main_menu(state: &Rc<RefCell<BrowserWindow>>, button: &Button) {
    let menu = build_main_menu(state);
    menu.show_all();
    {
        let mut s = state.borrow_mut();
        s.menu = Some(menu.clone());
    }
    menu.popup_at_widget(
        button,
        gdk::Gravity::SouthEast,
        gdk::Gravity::NorthEast,
        None,
    );
}

pub fn build_main_menu(state: &Rc<RefCell<BrowserWindow>>) -> Menu {
    let menu = Menu::new();

    // --- Pestanas y ventanas ---
    {
        let item = menu_item("tab-new-symbolic", "Nueva pestaña", Some("Ctrl+T"));
        let st = state.clone();
        item.connect_activate(move |_| {
            create_tab(&st, None);
        });
        menu.append(&item);
    }
    {
        let item = menu_item(
            "view-conceal-symbolic",
            "Nueva ventana privada",
            Some("Ctrl+Mayús+P"),
        );
        let st = state.clone();
        item.connect_activate(move |_| {
            let shared = st.borrow().shared.clone();
            open_private_window(&shared);
        });
        menu.append(&item);
    }
    {
        let item = menu_item("system-users-symbolic", "Nuevo perfil", None);
        let st = state.clone();
        item.connect_activate(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                open_new_profile_dialog(&shared, &window);
            }
        });
        menu.append(&item);
    }

    {
        let item = menu_item("multimedia-volume-control-symbolic", "Ecualizador / Volumen", None);
        let st = state.clone();
        item.connect_activate(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                crate::dialogs::open_equalizer_dialog(&shared, &window);
            }
        });
        menu.append(&item);
    }

    menu.append(&SeparatorMenuItem::new());

    // --- Historial, marcadores y descargas ---
    {
        let item = menu_item(
            "document-open-recent-symbolic",
            "Historial",
            Some("Ctrl+H"),
        );
        let st = state.clone();
        item.connect_activate(move |_| {
            open_history_dialog(&st);
        });
        menu.append(&item);
    }
    {
        let item = menu_item(
            "user-bookmarks-symbolic",
            "Marcadores",
            Some("Ctrl+Mayús+O"),
        );
        let st = state.clone();
        item.connect_activate(move |_| {
            open_bookmarks_dialog(&st);
        });
        menu.append(&item);
    }
    {
        let item = menu_item("folder-download-symbolic", "Descargas", Some("Ctrl+J"));
        let st = state.clone();
        item.connect_activate(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                open_downloads_dialog(&shared, &window);
            }
        });
        menu.append(&item);
    }

    menu.append(&SeparatorMenuItem::new());

    // --- Imprimir, buscar y tamano ---
    {
        let item = menu_item("document-print-symbolic", "Imprimir…", Some("Ctrl+P"));
        let st = state.clone();
        item.connect_activate(move |_| {
            print_active(&st);
        });
        menu.append(&item);
    }
    {
        let item = menu_item(
            "edit-find-symbolic",
            "Buscar en la página…",
            Some("Ctrl+F"),
        );
        let st = state.clone();
        item.connect_activate(move |_| {
            show_find_bar(&st);
        });
        menu.append(&item);
    }
    {
        let percent = (active_zoom(state) * 100.0).round() as i32;
        let (size_item, size_menu) =
            submenu_item("zoom-fit-best-symbolic", &format!("Tamaño ({percent}%)"));
        {
            let item = menu_item("zoom-in-symbolic", "Acercar", Some("Ctrl++"));
            let st = state.clone();
            item.connect_activate(move |_| {
                zoom_in(&st);
            });
            size_menu.append(&item);
        }
        {
            let item = menu_item("zoom-out-symbolic", "Alejar", Some("Ctrl+-"));
            let st = state.clone();
            item.connect_activate(move |_| {
                zoom_out(&st);
            });
            size_menu.append(&item);
        }
        {
            let item = menu_item(
                "zoom-original-symbolic",
                "Tamaño original",
                Some("Ctrl+0"),
            );
            let st = state.clone();
            item.connect_activate(move |_| {
                zoom_reset(&st);
            });
            size_menu.append(&item);
        }
        menu.append(&size_item);
    }

    // --- Más herramientas (estilo Firefox/Chrome) ---
    {
        let (tools_item, tools_menu) = submenu_item("preferences-system-symbolic", "Más herramientas");

        let tool_items: [(&str, &str); 9] = [
            ("edit-find-symbolic", "Inspector"),
            ("utilities-terminal-symbolic", "Consola"),
            ("system-run-symbolic", "Depurador"),
            ("network-workgroup-symbolic", "Red"),
            ("document-edit-symbolic", "Editor de estilos"),
            ("system-run-symbolic", "Rendimiento"),
            ("drive-harddisk-symbolic", "Memoria"),
            ("folder-symbolic", "Almacenamiento"),
            ("preferences-desktop-accessibility-symbolic", "Accesibilidad"),
        ];
        // Primer grupo: herramientas del inspector de WebKit
        for (icon, name) in &tool_items {
            let item = menu_item(icon, name, None);
            let st = state.clone();
            item.connect_activate(move |_| {
                show_inspector(&st);
            });
            tools_menu.append(&item);
        }
        {
            let item = menu_item("applications-system-symbolic", "Aplicación", None);
            let st = state.clone();
            item.connect_activate(move |_| {
                show_inspector(&st);
            });
            tools_menu.append(&item);
        }

        tools_menu.append(&SeparatorMenuItem::new());

        // Modo de diseño adaptable (responsive)
        let (resp_item, resp_menu) = submenu_item("phone-symbolic", "Modo diseño adaptable");
        {
            let item = menu_item("computer-symbolic", "Modo escritorio", None);
            let st = state.clone();
            item.connect_activate(move |_| set_responsive_mode(&st, "desktop"));
            resp_menu.append(&item);
        }
        {
            let item = menu_item("input-tablet-symbolic", "Modo tablet", None);
            let st = state.clone();
            item.connect_activate(move |_| set_responsive_mode(&st, "tablet"));
            resp_menu.append(&item);
        }
        {
            let item = menu_item("phone-symbolic", "Modo smartphone", None);
            let st = state.clone();
            item.connect_activate(move |_| set_responsive_mode(&st, "phone"));
            resp_menu.append(&item);
        }
        tools_menu.append(&resp_item);

        menu.append(&tools_item);
    }

    // --- Notas, Complementos, Cookies/Historial gráfico ---
    {
        let item = menu_item("text-x-generic-symbolic", "Notas", None);
        let st = state.clone();
        item.connect_activate(move |_| {
            open_notes_dialog(&st);
        });
        menu.append(&item);
    }
    {
        let item = menu_item("applications-system-symbolic", "Complementos", None);
        let st = state.clone();
        item.connect_activate(move |_| {
            let (shared, window) = {
                let s = st.borrow();
                (s.shared.clone(), s.window.clone())
            };
            if let Some(window) = window {
                open_addons_dialog(&shared, &window);
            }
        });
        menu.append(&item);
    }
    {
        let item = menu_item("network-workgroup-symbolic", "Cookies e historial (gráfico)", None);
        let st = state.clone();
        item.connect_activate(move |_| {
            open_cookies_graph_dialog(&st);
        });
        menu.append(&item);
    }

    menu.append(&SeparatorMenuItem::new());

    // --- Acerca de ---
    {
        let item = menu_item("help-about-symbolic", "Acerca de Cutacuzcat", None);
        let st = state.clone();
        item.connect_activate(move |_| {
            let window = { st.borrow().window.clone() };
            if let Some(window) = window {
                open_about_dialog(&window);
            }
        });
        menu.append(&item);
    }

    menu
}

pub fn connect_window_shortcuts(state: &Rc<RefCell<BrowserWindow>>, window: &Window) {
    let st = state.clone();
    window.connect_key_press_event(move |_, event| {
        let keyval = event.keyval();
        let mods = event.state();
        let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
        let shift = mods.contains(gdk::ModifierType::SHIFT_MASK);
        let alt = mods.contains(gdk::ModifierType::MOD1_MASK);

        if ctrl {
            if keyval == keys::t || keyval == keys::T {
                create_tab(&st, None);
                return glib::Propagation::Stop;
            }
            if keyval == keys::w || keyval == keys::W {
                close_active_tab(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::l || keyval == keys::L {
                if let Some(ui) = get_ui(&st) {
                    ui.url_entry.grab_focus();
                    ui.url_entry.select_region(0, -1);
                }
                return glib::Propagation::Stop;
            }
            if keyval == keys::f || keyval == keys::F {
                show_find_bar(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::r || keyval == keys::R {
                if let Some(webview) = active_webview(&st) {
                    webview.reload();
                }
                return glib::Propagation::Stop;
            }
            if shift && (keyval == keys::p || keyval == keys::P) {
                let shared = st.borrow().shared.clone();
                open_private_window(&shared);
                return glib::Propagation::Stop;
            }
            if keyval == keys::p || keyval == keys::P {
                print_active(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::h || keyval == keys::H {
                open_history_dialog(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::j || keyval == keys::J {
                let (shared, window) = {
                    let s = st.borrow();
                    (s.shared.clone(), s.window.clone())
                };
                if let Some(window) = window {
                    open_downloads_dialog(&shared, &window);
                }
                return glib::Propagation::Stop;
            }
            if shift && (keyval == keys::o || keyval == keys::O) {
                open_bookmarks_dialog(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::Tab || keyval == keys::ISO_Left_Tab {
                let delta = if shift || keyval == keys::ISO_Left_Tab {
                    -1
                } else {
                    1
                };
                cycle_tab(&st, delta);
                return glib::Propagation::Stop;
            }
            if keyval == keys::plus || keyval == keys::equal || keyval == keys::KP_Add {
                zoom_in(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::minus || keyval == keys::KP_Subtract {
                zoom_out(&st);
                return glib::Propagation::Stop;
            }
            if keyval == keys::_0 || keyval == keys::KP_0 {
                zoom_reset(&st);
                return glib::Propagation::Stop;
            }
            return glib::Propagation::Proceed;
        }

        if alt && keyval == keys::Left {
            if let Some(webview) = active_webview(&st) {
                webview.go_back();
            }
            return glib::Propagation::Stop;
        }
        if alt && keyval == keys::Right {
            if let Some(webview) = active_webview(&st) {
                webview.go_forward();
            }
            return glib::Propagation::Stop;
        }
        if keyval == keys::F5 {
            if let Some(webview) = active_webview(&st) {
                webview.reload();
            }
            return glib::Propagation::Stop;
        }
        if keyval == keys::Escape && hide_find_bar(&st) {
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
}
