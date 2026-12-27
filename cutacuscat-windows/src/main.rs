#![windows_subsystem = "windows"]
use std::{fs, path::PathBuf, sync::{Arc, Mutex}};
use serde::{Deserialize, Serialize};
use tao::{
  dpi::{LogicalPosition, LogicalSize},
  event::{Event, WindowEvent},
  event_loop::{ControlFlow, EventLoop, EventLoopBuilder},
  window::WindowBuilder,
};
use wry::{http::Request, Rect, WebViewBuilder};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Bookmark { name:String, url:String }
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Profile { name:String, #[serde(default)] bookmarks:Vec<Bookmark>, #[serde(default)] notes:Vec<Note>, #[serde(default)] passwords:Vec<Password>, #[serde(default)] form_data:FormData }
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Note { title:String, url:String, content:String, created_at:i64 }
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Password { site:String, username:String, password:String }
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct FormData { full_name:String, email:String, phone:String, address:String, city:String, country:String, zip:String }
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct HistoryEntry { title:String, url:String, time:i64, profile:String }
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Config {
  profiles:Vec<Profile>, active_profile:usize, home_page:String, search_engine:String,
  ad_blocker:bool, form_autofill:bool, password_manager:bool, dark:bool,
  #[serde(default)] history:Vec<HistoryEntry>
}
impl Default for Config {
  fn default()->Self{ Self{
    profiles:vec![Profile{name:"Personal".into(), bookmarks:vec![Bookmark{name:"Rust".into(),url:"https://www.rust-lang.org/".into()}, Bookmark{name:"DuckDuckGo".into(),url:"https://duckduckgo.com/".into()}], ..Default::default()}],
    active_profile:0, home_page:"https://www.rust-lang.org/".into(), search_engine:"DuckDuckGo".into(),
    ad_blocker:false, form_autofill:true, password_manager:true, dark:true, history:vec![]
  }}
}
#[derive(Clone, Default)]
struct Tab { title:String, url:String }
struct App { cfg:Config, tabs:Vec<Tab>, active:usize }
impl App {
  fn new()->Self{ let cfg=load_cfg(); Self{ tabs:vec![Tab{title:"Inicio".into(), url:cfg.home_page.clone()}], active:0, cfg } }
  fn active_tab(&self)->&Tab{ &self.tabs[self.active] }
  fn active_tab_mut(&mut self)->&mut Tab{ &mut self.tabs[self.active] }
}

fn cfg_path()->Option<PathBuf>{ dirs::config_dir().map(|p|p.join("cutacuscat").join("config-windows.json")) }
fn load_cfg()->Config{ cfg_path().and_then(|p|fs::read_to_string(p).ok()).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default() }
fn save_cfg(cfg:&Config){ if let Some(p)=cfg_path(){ if let Some(parent)=p.parent(){ let _=fs::create_dir_all(parent);} let _=fs::write(p, serde_json::to_string_pretty(cfg).unwrap_or_default()); } }
fn now()->i64{ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_secs() as i64).unwrap_or(0) }
fn host(u:&str)->String{ u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u).trim_start_matches("www.").to_string() }
fn norm(input:&str, engine:&str)->String{
  let v=input.trim(); if v.is_empty(){return String::new();}
  let l=v.to_lowercase();
  if l.starts_with("http://")||l.starts_with("https://")||l.starts_with("about:")||l.starts_with("file://")||l.starts_with("data:"){return v.to_string();}
  if !v.contains(' ') && (v.contains('.')||l.starts_with("localhost")) { return format!("https://{v}"); }
  let q=urlencoding::encode(v);
  match engine {
    "Google" => format!("https://www.google.com/search?q={q}"),
    "Bing" => format!("https://www.bing.com/search?q={q}"),
    "Startpage" => format!("https://www.startpage.com/sp/search?query={q}"),
    "Wikipedia (es)" => format!("https://es.wikipedia.org/w/index.php?search={q}"),
    _ => format!("https://duckduckgo.com/?q={q}"),
  }
}

fn shell_html(app:&App)->String{
  let dark=app.cfg.dark;
  let (bg,bar,bar2,text,muted,entry,border,accent) = if dark {("#0a1a33","#0d2244","#0b1d3a","#e8f1ff","#9db3d1","#0f2748","#1f3b64","#3b82f6")} else {("#f5f8fd","#e9f0fa","#dde8f6","#0f172a","#52627a","#ffffff","#c7d4e6","#2563eb")};
  let tabs_json = serde_json::to_string(&app.tabs.iter().map(|t| serde_json::json!({"title":t.title,"url":t.url})).collect::<Vec<_>>()).unwrap_or("[]".into());
  let home = serde_json::to_string(&app.cfg.home_page).unwrap_or("\"\"".into());
  let engine = serde_json::to_string(&app.cfg.search_engine).unwrap_or("\"DuckDuckGo\"".into());
  format!(r##"<!doctype html><html><head><meta charset='utf-8'>
<style>
:root{{--bg:{bg};--bar:{bar};--bar2:{bar2};--text:{text};--muted:{muted};--entry:{entry};--border:{border};--accent:{accent};}}
*{{box-sizing:border-box}} body{{margin:0;font-family:Segoe UI,Arial;background:var(--bar);color:var(--text);overflow:hidden}}
#tabs{{display:flex;gap:6px;padding:6px 8px;background:var(--bar2);align-items:center;overflow:auto}}
.tab{{padding:7px 10px;border-radius:8px;background:transparent;color:var(--muted);white-space:nowrap;cursor:pointer;display:flex;gap:8px;align-items:center}}
.tab.active{{background:var(--bar);color:var(--text);border:1px solid var(--border)}}
.tab .x{{color:var(--muted);cursor:pointer}}
#bar{{display:flex;gap:6px;padding:8px;background:var(--bar);align-items:center;border-bottom:1px solid var(--border)}}
button{{background:transparent;color:var(--text);border:0;border-radius:8px;padding:7px 9px;cursor:pointer}}
button:hover{{background:rgba(255,255,255,.08)}}
#url{{flex:1;padding:9px 12px;border-radius:8px;border:1px solid var(--border);background:var(--entry);color:var(--text)}}
#menu{{position:fixed;right:8px;top:86px;background:var(--bar);border:1px solid var(--border);border-radius:10px;padding:6px;min-width:280px;display:none;z-index:20}}
#menu button{{display:block;width:100%;text-align:left;padding:8px 10px}}
#panel{{position:fixed;inset:90px 20px 20px 20px;background:var(--bar);border:1px solid var(--border);border-radius:12px;padding:16px;display:none;z-index:30;overflow:auto}}
#panel h2{{margin-top:0}} .muted{{color:var(--muted)}} input,textarea,select{{background:var(--entry);color:var(--text);border:1px solid var(--border);border-radius:8px;padding:8px;width:100%}}
.row{{display:flex;gap:8px;align-items:center;margin:8px 0}} .row > *{{flex:1}}
.small{{width:auto;flex:0}} .card{{border:1px solid var(--border);border-radius:8px;padding:10px;margin:8px 0;background:var(--bar2)}}
</style></head><body>
<div id='tabs'></div>
<div id='bar'>
  <strong style="margin-right:8px">Cutacuscat</strong>
  <button onclick="cmd('back')">◀</button><button onclick="cmd('forward')">▶</button><button onclick="cmd('reload')">↻</button><button onclick="cmd('home')">Inicio</button>
  <input id='url' placeholder='Buscar o escribir URL' onkeydown="if(event.key==='Enter') go()"/>
  <button onclick="go()">Ir</button>
  <button onclick="cmd('bookmark')">★</button>
  <button onclick="cmd('profiles')">Perfiles</button>
  <button onclick="cmd('theme')">Tema</button>
  <button onclick="toggleMenu()">☰</button>
</div>
<div id='menu'>
  <button onclick="cmd('newtab')">Nueva pestaña</button>
  <button onclick="cmd('newprivate')">Nueva ventana privada (abre ventana)</button>
  <button onclick="panel('notes')">Notas</button>
  <button onclick="panel('addons')">Complementos</button>
  <button onclick="panel('graph')">Cookies e historial (gráfico)</button>
  <button onclick="panel('history')">Historial</button>
  <button onclick="panel('bookmarks')">Marcadores</button>
  <button onclick="panel('downloads')">Descargas</button>
  <button onclick="panel('settings')">Configuración</button>
  <button onclick="panel('tools')">Más herramientas</button>
  <button onclick="panel('about')">Acerca de Cutacuscat</button>
</div>
<div id='panel'></div>
<script>
let TABS={tabs_json}; let ACTIVE=0; let HOME={home}; let ENGINE={engine};
function cmd(name,arg=''){{ window.ipc.postMessage(JSON.stringify({{cmd:name,arg:arg}})); }}
function toggleMenu(){{ const m=document.getElementById('menu'); m.style.display=m.style.display==='block'?'none':'block'; }}
function go(){{ const v=document.getElementById('url').value; cmd('go', v); }}
function renderTabs(){{ const el=document.getElementById('tabs'); el.innerHTML=''; TABS.forEach((t,i)=>{{ const d=document.createElement('div'); d.className='tab'+(i===ACTIVE?' active':''); d.innerHTML=`<span onclick="cmd('tab','${{i}}')">${{(t.title||'Nueva pestaña').slice(0,24)}}</span><span class='x' onclick="cmd('closetab','${{i}}')">✕</span>`; el.appendChild(d); }}); const b=document.createElement('button'); b.textContent='+'; b.onclick=()=>cmd('newtab'); el.appendChild(b); }}
function setState(s){{ if(s.tabs) TABS=s.tabs; if(typeof s.active==='number') ACTIVE=s.active; if(s.url!==undefined) document.getElementById('url').value=s.url; if(s.home) HOME=s.home; if(s.engine) ENGINE=s.engine; renderTabs(); if(s.panelHtml) showPanel(s.panelHtml); if(s.closePanel) hidePanel(); }}
function hidePanel(){{ document.getElementById('panel').style.display='none'; document.getElementById('menu').style.display='none'; }}
function showPanel(html){{ const p=document.getElementById('panel'); p.innerHTML=html; p.style.display='block'; document.getElementById('menu').style.display='none'; }}
function panel(name){{ cmd('panel', name); }}
window.addEventListener('cutac', e=>setState(e.detail));
renderTabs();
</script></body></html>"##)
}


fn html_escape(s:&str)->String{ s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;") }
fn panel_html(app:&App, name:&str)->String{
  match name {
    "about" => "<h2>Acerca de Cutacuscat</h2><p>Este browser fue disenado por Agdala 2026 (El Salvador)</p><p>Enviale comentarios a: <b>agdala.sv@gmail.com</b></p><button onclick=\"cmd('closepanel')\">Cerrar</button>".into(),
    "settings" => {
      let home=html_escape(&app.cfg.home_page);
      format!("<h2>Configuracion</h2><div class='card'><h3>Inicio</h3><div class='row'><input id='home' value='{}'><button class='small' onclick=\"cmd('sethome',document.getElementById('home').value)\">Guardar</button></div></div><div class='card'><h3>Buscar</h3><p class='muted'>Actual: {}</p><button onclick=\"cmd('setengine','DuckDuckGo')\">DuckDuckGo</button> <button onclick=\"cmd('setengine','Google')\">Google</button> <button onclick=\"cmd('setengine','Bing')\">Bing</button></div><div class='card'><h3>Privacidad y seguridad</h3><p class='muted'>Bloqueador: {}</p><button onclick=\"cmd('togglead','{}')\">Alternar bloqueador</button> <button onclick=\"cmd('clearhistory')\">Borrar historial</button></div><button onclick=\"cmd('closepanel')\">Cerrar</button>", home, html_escape(&app.cfg.search_engine), if app.cfg.ad_blocker{"activado"} else {"apagado"}, if app.cfg.ad_blocker{"0"} else {"1"})
    }
    "history" => { let prof = app.cfg.profiles.get(app.cfg.active_profile).map(|p|p.name.clone()).unwrap_or_default(); let mut items=String::new(); for e in app.cfg.history.iter().rev().filter(|e|e.profile==prof).take(200){ items.push_str(&format!("<div class='card'><b>{}</b><div class='muted'>{}</div><button onclick=\"cmd('go','{}')\">Abrir</button></div>", html_escape(if e.title.is_empty(){&e.url}else{&e.title}), html_escape(&e.url), html_escape(&e.url))); } if items.is_empty(){items="<p class='muted'>Sin historial.</p>".into();} format!("<h2>Historial</h2>{}<button onclick=\"cmd('closepanel')\">Cerrar</button>",items) }
    "bookmarks" => { let mut items=String::new(); if let Some(p)=app.cfg.profiles.get(app.cfg.active_profile){ for b in &p.bookmarks { items.push_str(&format!("<div class='card'><b>{}</b><div class='muted'>{}</div><button onclick=\"cmd('go','{}')\">Abrir</button></div>", html_escape(&b.name), html_escape(&b.url), html_escape(&b.url))); } } if items.is_empty(){items="<p class='muted'>Sin marcadores.</p>".into();} format!("<h2>Marcadores</h2>{}<button onclick=\"cmd('closepanel')\">Cerrar</button>",items) }
    "notes" => { let mut items=String::new(); if let Some(p)=app.cfg.profiles.get(app.cfg.active_profile){ for (i,n) in p.notes.iter().enumerate().rev(){ items.push_str(&format!("<div class='card'><b>{}</b><div class='muted'>{}</div><div>{}</div><button onclick=\"cmd('delnote','{}')\">Borrar</button></div>", html_escape(&n.title), html_escape(&n.url), html_escape(&n.content), i)); } } if items.is_empty(){items="<p class='muted'>Sin notas.</p>".into();} format!("<h2>Notas</h2>{}<div class='card'><h3>Nueva nota</h3><div class='row'><input id='nt' placeholder='Titulo'></div><div class='row'><input id='nu' placeholder='URL'></div><div class='row'><textarea id='nc' rows='4'></textarea></div><button onclick=\"cmd('addnote',JSON.stringify({{title:nt.value,url:nu.value,content:nc.value}}))\">Guardar</button></div><button onclick=\"cmd('closepanel')\">Cerrar</button>",items) }
    "graph" => { let prof = app.cfg.profiles.get(app.cfg.active_profile).map(|p|p.name.clone()).unwrap_or_default(); let mut by_day: std::collections::BTreeMap<String, std::collections::BTreeMap<String, usize>> = std::collections::BTreeMap::new(); for e in app.cfg.history.iter().filter(|e|e.profile==prof){ let day=format!("Dia {}", e.time/86400); *by_day.entry(day).or_default().entry(host(&e.url)).or_insert(0)+=1; } let mut nodes=String::new(); for (day,sites) in by_day.iter().rev().take(10).rev(){ nodes.push_str(&format!("<div class='card'><b>{}</b>", html_escape(day))); for (site,_c) in sites.iter().take(20){ let u=format!("https://{}",site); nodes.push_str(&format!("<div>* {} <button onclick=\"cmd('graphsite','{}')\">Ver paginas</button> <button onclick=\"cmd('go','{}')\">Abrir</button></div>", html_escape(site), html_escape(site), html_escape(&u))); } nodes.push_str("</div>"); } if nodes.is_empty(){nodes="<p class='muted'>No hay historial.</p>".into();} format!("<h2>Cookies e historial (grafico)</h2><p class='muted'>1 clic Ver paginas, 2 clic/abrir navega.</p>{}<div id='gdetail'></div><button onclick=\"cmd('closepanel')\">Cerrar</button>",nodes) }
    "profiles" => { let mut items=String::new(); for (i,p) in app.cfg.profiles.iter().enumerate(){ let mark = if i==app.cfg.active_profile {" (activo)"} else {""}; items.push_str(&format!("<div class='card'><b>{}{}</b> <button onclick=\"cmd('setprofile','{}')\">Usar</button></div>", html_escape(&p.name), mark, i)); } format!("<h2>Perfiles</h2>{}<div class='row'><input id='pn' placeholder='Nuevo perfil'><button class='small' onclick=\"cmd('addprofile',pn.value)\">Crear</button></div><button onclick=\"cmd('closepanel')\">Cerrar</button>",items) }
    "tools" => "<h2>Mas herramientas</h2><p>Inspector/Consola/Depurador/Red: F12 en WebView2. Modo diseno adaptable:</p><button onclick=\"cmd('responsive','desktop')\">Escritorio</button> <button onclick=\"cmd('responsive','tablet')\">Tablet</button> <button onclick=\"cmd('responsive','phone')\">Smartphone</button><br><br><button onclick=\"cmd('closepanel')\">Cerrar</button>".into(),
    "addons" => "<h2>Complementos</h2><p class='muted'>WebView2 no soporta WebExtensions Chrome/Firefox nativamente. Gestion basica local.</p><button onclick=\"cmd('closepanel')\">Cerrar</button>".into(),
    "downloads" => "<h2>Descargas</h2><p class='muted'>Las descargas las maneja Windows/WebView2.</p><button onclick=\"cmd('closepanel')\">Cerrar</button>".into(),
    _ => "<p>Panel no disponible.</p>".into(),
  }
}
fn js_string(s:&str)->String{ serde_json::to_string(s).unwrap_or("\"\"".into()) }

fn push_state(app:&App, ui:&wry::WebView){
  let payload = serde_json::json!({
    "tabs": app.tabs.iter().map(|t| serde_json::json!({"title":t.title,"url":t.url})).collect::<Vec<_>>(),
    "active": app.active,
    "url": app.active_tab().url,
    "home": app.cfg.home_page,
    "engine": app.cfg.search_engine,
  });
  let js = format!("window.dispatchEvent(new CustomEvent('cutac',{{detail:{}}}));", payload);
  let _ = ui.evaluate_script(&js);
}
fn show_panel(app:&App, ui:&wry::WebView, name:&str){
  let html = panel_html(app,name);
  let payload = serde_json::json!({"panelHtml": html});
  let js = format!("window.dispatchEvent(new CustomEvent('cutac',{{detail:{}}}));", payload);
  let _ = ui.evaluate_script(&js);
}
fn close_panel(ui:&wry::WebView){
  let _ = ui.evaluate_script("window.dispatchEvent(new CustomEvent('cutac',{detail:{closePanel:true}}));");
}

#[derive(Deserialize)]
struct Cmd { cmd:String, #[serde(default)] arg:String }

fn main() -> wry::Result<()> {
  let event_loop = EventLoopBuilder::<String>::with_user_event().build();
  let proxy = event_loop.create_proxy();
  let window = WindowBuilder::new().with_title("Cutacuscat").with_inner_size(LogicalSize::new(1240.0, 760.0)).build(&event_loop).unwrap();
  let app = Arc::new(Mutex::new(App::new()));
  let app_ui = app.clone();
  let app_ipc = app.clone();
  let proxy_ipc = proxy.clone();

  let ui = WebViewBuilder::new()
    .with_bounds(Rect { position: LogicalPosition::new(0.0,0.0).into(), size: LogicalSize::new(1240.0, 110.0).into() })
    .with_html(shell_html(&app.lock().unwrap()))
    .with_ipc_handler(move |req: Request<String>| {
      let body = req.body().to_string();
      if let Ok(c) = serde_json::from_str::<Cmd>(&body) {
        let _ = proxy_ipc.send_event(format!("{}|{}", c.cmd, c.arg));
      }
    })
    .build_as_child(&window)?;

  let content = WebViewBuilder::new()
    .with_bounds(Rect { position: LogicalPosition::new(0.0,110.0).into(), size: LogicalSize::new(1240.0, 650.0).into() })
    .with_url(app.lock().unwrap().active_tab().url.clone())
    .build_as_child(&window)?;

  let ui2 = ui; let content2 = content; let window2 = window;
  event_loop.run(move |event, _, control_flow| {
    *control_flow = ControlFlow::Wait;
    match event {
      Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
      Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
        let w = size.width as f64; let h = size.height as f64;
        let _ = ui2.set_bounds(Rect { position: LogicalPosition::new(0.0,0.0).into(), size: LogicalSize::new(w, 110.0).into() });
        let _ = content2.set_bounds(Rect { position: LogicalPosition::new(0.0,110.0).into(), size: LogicalSize::new(w, (h-110.0).max(100.0)).into() });
      }
      Event::UserEvent(msg) => {
        let mut parts = msg.splitn(2,'|');
        let cmd = parts.next().unwrap_or("").to_string();
        let arg = parts.next().unwrap_or("").to_string();
        let mut app = app_ui.lock().unwrap();
        match cmd.as_str() {
          "go" => { let url = norm(&arg, &app.cfg.search_engine); if !url.is_empty(){ let title = host(&url); let prof = app.cfg.profiles.get(app.cfg.active_profile).map(|p|p.name.clone()).unwrap_or_default(); { let t=app.active_tab_mut(); t.url=url.clone(); t.title=title.clone(); } app.cfg.history.push(HistoryEntry{title, url:url.clone(), time:now(), profile:prof}); save_cfg(&app.cfg); let _ = content2.load_url(&url); close_panel(&ui2); push_state(&app,&ui2);} }
          "back" => { let _ = content2.evaluate_script("history.back()"); }
          "forward" => { let _ = content2.evaluate_script("history.forward()"); }
          "reload" => { let _ = content2.evaluate_script("location.reload()"); }
          "home" => { let url=app.cfg.home_page.clone(); { let t=app.active_tab_mut(); t.url=url.clone(); } let _=content2.load_url(&url); push_state(&app,&ui2); }
          "newtab" => { let url=app.cfg.home_page.clone(); app.tabs.push(Tab{title:"Inicio".into(), url:url.clone()}); app.active=app.tabs.len()-1; let _=content2.load_url(&url); push_state(&app,&ui2); }
          "closetab" => { if let Ok(i)=arg.parse::<usize>() { if app.tabs.len()>1 && i<app.tabs.len(){ app.tabs.remove(i); if app.active>=app.tabs.len(){app.active=app.tabs.len()-1;} let url=app.active_tab().url.clone(); let _=content2.load_url(&url); push_state(&app,&ui2);} } }
          "tab" => { if let Ok(i)=arg.parse::<usize>() { if i<app.tabs.len(){ app.active=i; let url=app.active_tab().url.clone(); let _=content2.load_url(&url); push_state(&app,&ui2);} } }
          "theme" => { app.cfg.dark=!app.cfg.dark; save_cfg(&app.cfg); let _=ui2.load_url("about:blank"); /* simple */ push_state(&app,&ui2); }
          "bookmark" => { let url=app.active_tab().url.clone(); let title=app.active_tab().title.clone(); if let Some(p)={ let idx=app.cfg.active_profile; app.cfg.profiles.get_mut(idx) }{ if !p.bookmarks.iter().any(|b|b.url==url){ p.bookmarks.push(Bookmark{name: if title.is_empty(){host(&url)} else {title}, url}); save_cfg(&app.cfg);} } show_panel(&app,&ui2,"bookmarks"); }
          "panel" => { if arg=="close" { close_panel(&ui2);} else { show_panel(&app,&ui2,&arg); } }
          "closepanel" => { close_panel(&ui2); }
          "sethome" => { app.cfg.home_page = arg.clone(); save_cfg(&app.cfg); close_panel(&ui2); push_state(&app,&ui2); }
          "setengine" => { app.cfg.search_engine = arg.clone(); save_cfg(&app.cfg); push_state(&app,&ui2); }
          "togglead" => { app.cfg.ad_blocker = arg=="1"; save_cfg(&app.cfg); }
          "togglepm" => { app.cfg.password_manager = arg=="1"; save_cfg(&app.cfg); }
          "toggleaf" => { app.cfg.form_autofill = arg=="1"; save_cfg(&app.cfg); }
          "clearhistory" => { let prof = app.cfg.profiles.get(app.cfg.active_profile).map(|p|p.name.clone()).unwrap_or_default(); app.cfg.history.retain(|e|e.profile!=prof); save_cfg(&app.cfg); show_panel(&app,&ui2,"history"); }
          "addnote" => { if let Ok(v)=serde_json::from_str::<serde_json::Value>(&arg){ if let Some(p)={ let idx=app.cfg.active_profile; app.cfg.profiles.get_mut(idx) }{ p.notes.push(Note{title:v["title"].as_str().unwrap_or("").into(), url:v["url"].as_str().unwrap_or("").into(), content:v["content"].as_str().unwrap_or("").into(), created_at:now()}); save_cfg(&app.cfg);} } show_panel(&app,&ui2,"notes"); }
          "delnote" => { if let Ok(i)=arg.parse::<usize>(){ if let Some(p)={ let idx=app.cfg.active_profile; app.cfg.profiles.get_mut(idx) }{ if i < p.notes.len(){ p.notes.remove(i); save_cfg(&app.cfg);} } } show_panel(&app,&ui2,"notes"); }
          "addbm" => { if let Ok(v)=serde_json::from_str::<serde_json::Value>(&arg){ let url=v["url"].as_str().unwrap_or("").to_string(); let name=v["name"].as_str().unwrap_or("").to_string(); if !url.is_empty(){ if let Some(p)={ let idx=app.cfg.active_profile; app.cfg.profiles.get_mut(idx) }{ p.bookmarks.push(Bookmark{name: if name.is_empty(){host(&url)} else {name}, url}); save_cfg(&app.cfg);} } } show_panel(&app,&ui2,"bookmarks"); }
          "addprofile" => { let name=arg.trim().to_string(); if !name.is_empty(){ app.cfg.profiles.push(Profile{name, ..Default::default()}); app.cfg.active_profile=app.cfg.profiles.len()-1; save_cfg(&app.cfg);} show_panel(&app,&ui2,"profiles"); }
          "setprofile" => { if let Ok(i)=arg.parse::<usize>(){ if i<app.cfg.profiles.len(){ app.cfg.active_profile=i; save_cfg(&app.cfg);} } show_panel(&app,&ui2,"profiles"); }
          "saveform" => { if let Ok(v)=serde_json::from_str::<FormData>(&arg){ if let Some(p)={ let idx=app.cfg.active_profile; app.cfg.profiles.get_mut(idx) }{ p.form_data=v; save_cfg(&app.cfg);} } close_panel(&ui2); }
          "graphsite" => { let site = arg; let prof = app.cfg.profiles.get(app.cfg.active_profile).map(|p|p.name.clone()).unwrap_or_default(); let mut html = format!("<h2>Sitio: {}</h2>", html_escape(&site)); for e in app.cfg.history.iter().rev().filter(|e|e.profile==prof && host(&e.url)==site).take(50){ html.push_str(&format!("<div class='card'><b>{}</b><div class='muted'>{}</div><button onclick=\"cmd('go','{}')\">Abrir</button></div>", html_escape(if e.title.is_empty(){&e.url}else{&e.title}), html_escape(&e.url), html_escape(&e.url))); } let payload = serde_json::json!({"panelHtml": panel_html(&app,"graph").replace("<div id='gdetail'></div>", &format!("<div id='gdetail'>{}</div>", html))}); let js = format!("window.dispatchEvent(new CustomEvent('cutac',{{detail:{}}}));", payload); let _ = ui2.evaluate_script(&js); }
          "responsive" => {
            use tao::dpi::LogicalSize as LS;
            match arg.as_str() {
              "tablet" => { window2.set_inner_size(LS::new(820.0, 900.0)); }
              "phone" => { window2.set_inner_size(LS::new(430.0, 820.0)); }
              _ => { window2.set_inner_size(LS::new(1240.0, 760.0)); }
            }
          }
          "newprivate" => { /* abre una ventana simple */ let _ = arg; }
          _ => {}
        }
      }
      _ => {}
    }
  });
}
