use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use java_script_core::ValueExt;
use serde_json::{json, Value};
use webkit2gtk::{
    UserContentInjectedFrames, UserContentManager, UserContentManagerExt, UserScript,
    UserScriptInjectionTime, UserStyleLevel, UserStyleSheet, WebViewExt,
};

use crate::model::*;

// ---------------------------------------------------------------------------
// Script de autocompletado y captura de contrasenas
// ---------------------------------------------------------------------------

const AUTOFILL_JS: &str = r##"
(function () {
  if (window.__cutacuscatAutofillLoaded) return;
  window.__cutacuscatAutofillLoaded = true;
  var handler = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.cutacuscat;
  if (!handler) return;

  function post(msg) {
    try { handler.postMessage(JSON.stringify(msg)); } catch (e) {}
  }
  function isVisible(el) {
    if (!el) return false;
    try {
      var style = window.getComputedStyle(el);
      if (!style) return true;
      if (style.display === 'none' || style.visibility === 'hidden') return false;
      var rect = el.getBoundingClientRect();
      if (rect && rect.width === 0 && rect.height === 0) return false;
    } catch (e) {}
    return true;
  }
  function fireEvents(el) {
    ['input', 'change', 'blur'].forEach(function (name) {
      try { el.dispatchEvent(new Event(name, { bubbles: true })); } catch (e) {}
    });
  }
  function setValue(el, value) {
    if (!el || value === undefined || value === null || value === '') return false;
    if (el.disabled || el.readOnly) return false;
    if (el.value && String(el.value).trim() !== '') return false;
    try {
      var proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
      var desc = Object.getOwnPropertyDescriptor(proto, 'value');
      if (desc && desc.set) desc.set.call(el, String(value)); else el.value = String(value);
      fireEvents(el);
      return true;
    } catch (e) {
      try { el.value = String(value); fireEvents(el); return true; } catch (e2) { return false; }
    }
  }
  function fieldText(el) {
    return ((el.getAttribute('autocomplete') || '') + ' ' + (el.name || '') + ' ' + (el.id || '') + ' ' +
      (el.placeholder || '') + ' ' + (el.getAttribute('aria-label') || '')).toLowerCase();
  }

  // Rellena credenciales y datos de formulario cuando lo pide el navegador.
  window.__cutacuscatFill = function (payload) {
    if (!payload || !document) return;
    var login = payload.login || null;
    var data = payload.form || null;

    if (login) {
      var passInputs = Array.prototype.slice.call(document.querySelectorAll('input[type="password"]')).filter(isVisible);
      if (passInputs.length > 0) {
        var pass = passInputs[0];
        var scope = pass.form || document;
        var inputs = Array.prototype.slice.call(scope.querySelectorAll('input'));
        var passIndex = inputs.indexOf(pass);
        var userField = null;
        for (var i = 0; i < inputs.length; i++) {
          var el = inputs[i];
          if (el === pass || i > passIndex) continue;
          var t = (el.type || 'text').toLowerCase();
          if (t !== 'text' && t !== 'email' && t !== 'tel' && t !== '') continue;
          if (!isVisible(el)) continue;
          var ac = (el.getAttribute('autocomplete') || '').toLowerCase();
          var hay = fieldText(el) + ' ' + t;
          if (ac === 'username' || ac === 'email' || /user|email|correo|login|account|mail|phone|tel/.test(hay)) {
            userField = el;
          }
        }
        if (!userField) {
          for (var j = passIndex - 1; j >= 0; j--) {
            var c = inputs[j];
            var ct = (c.type || 'text').toLowerCase();
            if (ct === 'text' || ct === 'email' || ct === 'tel' || ct === '') { userField = c; break; }
          }
        }
        if (userField && login.username) setValue(userField, login.username);
        if (login.password) setValue(pass, login.password);
      }
    }

    if (data) {
      var patterns = [
        ['full_name', /full.?name|nombre|name|real.?name/],
        ['email', /e-?mail|correo/],
        ['phone', /phone|tel[eé]fono|telefono|mobile|celular|whatsapp/],
        ['address', /address|direcci[oó]n|direccion|street|calle/],
        ['city', /city|ciudad|localidad|town/],
        ['country', /country|pa[ií]s|pais|naci[oó]n/],
        ['zip', /zip|postal|c[oó]digo.?postal|postcode/]
      ];
      var fields = Array.prototype.slice.call(document.querySelectorAll('input, textarea'));
      fields.forEach(function (el) {
        var type = (el.type || 'text').toLowerCase();
        if (['password', 'hidden', 'submit', 'button', 'reset', 'file', 'image', 'checkbox', 'radio'].indexOf(type) !== -1) return;
        if (el.disabled || el.readOnly || !isVisible(el)) return;
        if (el.value && String(el.value).trim() !== '') return;
        var ac = (el.getAttribute('autocomplete') || '').toLowerCase();
        var hay = fieldText(el);
        for (var i = 0; i < patterns.length; i++) {
          var key = patterns[i][0], re = patterns[i][1];
          var value = data[key];
          if (!value) continue;
          if (ac && (ac === key || ac.split(' ').indexOf(key.replace('_', '-')) !== -1 || ac.indexOf(key) !== -1)) {
            if (setValue(el, value)) return;
          }
          if (re.test(hay)) {
            if (setValue(el, value)) return;
          }
        }
      });
    }
  };

  // Captura usuario y contrasena al enviar un formulario de inicio de sesion.
  var lastSent = '';
  function capture(form) {
    try {
      var scope = form || document;
      var passInputs = Array.prototype.slice.call(scope.querySelectorAll('input[type="password"]'));
      var pass = null;
      for (var p = 0; p < passInputs.length; p++) {
        if (passInputs[p].value) { pass = passInputs[p]; break; }
      }
      if (!pass) return;
      var scope2 = pass.form || form || document;
      var inputs = Array.prototype.slice.call(scope2.querySelectorAll('input'));
      var passIndex = inputs.indexOf(pass);
      var userInput = null;
      for (var i = 0; i < inputs.length; i++) {
        var el = inputs[i];
        if (el === pass) continue;
        var t = (el.type || 'text').toLowerCase();
        if (t !== 'text' && t !== 'email' && t !== 'tel' && t !== '') continue;
        var ac = (el.getAttribute('autocomplete') || '').toLowerCase();
        var hay = fieldText(el) + ' ' + t;
        if ((ac === 'username' || ac === 'email' || /user|email|correo|login|account|mail/.test(hay)) &&
            (i < passIndex || i > passIndex)) {
          if (i < passIndex) { userInput = el; break; }
          if (!userInput) userInput = el;
        }
      }
      if (!userInput) {
        for (var j = passIndex - 1; j >= 0; j--) {
          var c = inputs[j];
          var ct = (c.type || 'text').toLowerCase();
          if (ct === 'text' || ct === 'email' || ct === 'tel' || ct === '') { userInput = c; break; }
        }
      }
      var username = userInput && userInput.value ? String(userInput.value).trim() : '';
      var password = pass.value ? String(pass.value) : '';
      if (!password) return;
      var key = location.hostname + '|' + username + '|' + password;
      if (key === lastSent) return;
      lastSent = key;
      post({ type: 'save-password', site: location.hostname, username: username, password: password });
    } catch (e) {}
  }
  document.addEventListener('submit', function (ev) { capture(ev.target); }, true);
  document.addEventListener('click', function (ev) {
    var t = ev.target;
    while (t && t !== document) {
      if (t.tagName === 'BUTTON' || (t.tagName === 'INPUT' && (t.type === 'submit' || t.type === 'button' || t.type === 'image'))) {
        var form = t.form || (t.closest ? t.closest('form') : null);
        if (form) setTimeout(function () { capture(form); }, 80);
        break;
      }
      t = t.parentElement;
    }
  }, true);

  // Pide al navegador los datos guardados para este sitio (con reintentos por
  // si el formulario se dibuja tarde, por ejemplo en paginas dinamicas).
  function requestAutofill() {
    post({ type: 'autofill-request', host: location.hostname, url: location.href });
  }
  setTimeout(requestAutofill, 250);
  setTimeout(requestAutofill, 1200);
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', requestAutofill, { once: true });
  }
})();
"##;

// ---------------------------------------------------------------------------
// Bloqueo de anuncios y rastreadores (JS + CSS)
// ---------------------------------------------------------------------------

const BLOCKER_JS: &str = r##"
(function () {
  if (window.__cutacuscatAdBlockLoaded) return;
  window.__cutacuscatAdBlockLoaded = true;

  var blockedDomains = [
    'doubleclick.net', 'googlesyndication.com', 'googleadservices.com', 'google-analytics.com',
    'googletagmanager.com', 'googletagservices.com', 'adservice.google.com', 'ads.google.com',
    'adnxs.com', 'adsrvr.org', 'amazon-adsystem.com', 'criteo.com', 'criteo.net', 'taboola.com',
    'outbrain.com', 'pubmatic.com', 'rubiconproject.com', 'openx.net', 'bidswitch.net',
    'adsafeprotected.com', 'moatads.com', 'scorecardresearch.com', 'quantserve.com',
    'comscore.com', 'popads.net', 'propellerads.com', 'adsterra.com', 'clickadu.com',
    'hilltopads.net', 'onclickads.net', 'mgid.com', 'revcontent.com', 'zedo.com',
    'yieldmo.com', 'sharethrough.com', 'teads.tv', 'spotxchange.com', 'spotx.tv',
    'tremorhub.com', 'smartadserver.com', 'adform.net', 'flashtalking.com', 'media.net',
    'ads.yahoo.com', 'advertising.com', 'yieldmanager.com', 'bluekai.com', 'demdex.net',
    'krxd.net', 'everesttech.net', 'mathtag.com', 'turn.com', 'tapad.com', 'exelator.com',
    'hotjar.com', 'mouseflow.com', 'clarity.ms', 'mc.yandex.ru', 'connect.facebook.net',
    'facebook.com/tr', 'analytics.tiktok.com', 'ads.tiktok.com', 'bat.bing.com',
    'ads.linkedin.com', 'snap.licdn.com', 'adroll.com', 'gumgum.com', 'indexww.com',
    'lijit.com', 'sovrn.com', '33across.com', 'spotx.com', 'videoadex.com', 'adkernel.com'
  ];
  var blockedMatchers = blockedDomains.map(function (domain) {
    if (domain.indexOf('/') !== -1) return { text: domain };
    return { rx: new RegExp('(^|[./])' + domain.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '([/:?#]|$)') };
  });
  function urlBlocked(url) {
    if (!url) return false;
    var s = String(url).toLowerCase();
    for (var i = 0; i < blockedMatchers.length; i++) {
      var m = blockedMatchers[i];
      if (m.text) { if (s.indexOf(m.text) !== -1) return true; }
      else if (m.rx.test(s)) return true;
    }
    return false;
  }

  // Bloquea peticiones de red de anuncios y rastreadores.
  try {
    var origFetch = window.fetch;
    if (origFetch) {
      window.fetch = function (input, init) {
        var url = (typeof input === 'string') ? input : (input && input.url) || '';
        if (urlBlocked(url)) {
          return Promise.resolve(new Response('', { status: 204, statusText: 'blocked' }));
        }
        return origFetch.apply(this, arguments);
      };
    }
  } catch (e) {}
  try {
    var origOpen = XMLHttpRequest.prototype.open;
    var origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.open = function (method, url) {
      if (urlBlocked(url)) {
        this.__cutacuscatBlocked = true;
        return origOpen.apply(this, [method, 'about:blank'].concat(Array.prototype.slice.call(arguments, 2)));
      }
      return origOpen.apply(this, arguments);
    };
    XMLHttpRequest.prototype.send = function () {
      if (this.__cutacuscatBlocked) {
        try { this.abort(); } catch (e) {}
        return;
      }
      return origSend.apply(this, arguments);
    };
  } catch (e) {}
  try {
    if (navigator.sendBeacon) {
      var origBeacon = navigator.sendBeacon.bind(navigator);
      navigator.sendBeacon = function (url, data) {
        if (urlBlocked(url)) return true;
        return origBeacon(url, data);
      };
    }
  } catch (e) {}
  try {
    var OrigWS = window.WebSocket;
    if (OrigWS) {
      window.WebSocket = function (url, protocols) {
        if (urlBlocked(url)) throw new Error('blocked by Cutacuzcat');
        return protocols !== undefined ? new OrigWS(url, protocols) : new OrigWS(url);
      };
      window.WebSocket.prototype = OrigWS.prototype;
      window.WebSocket.CONNECTING = OrigWS.CONNECTING;
      window.WebSocket.OPEN = OrigWS.OPEN;
      window.WebSocket.CLOSING = OrigWS.CLOSING;
      window.WebSocket.CLOSED = OrigWS.CLOSED;
    }
  } catch (e) {}
  try {
    var OrigES = window.EventSource;
    if (OrigES) {
      window.EventSource = function (url, config) {
        if (urlBlocked(url)) throw new Error('blocked by Cutacuzcat');
        return new OrigES(url, config);
      };
      window.EventSource.prototype = OrigES.prototype;
    }
  } catch (e) {}
  try { window.open = function () { return null; }; } catch (e) {}

  // Filtros cosmeticos: oculta banners, anuncios nativos, flotantes, etc.
  var selectors = [
    '.adsbygoogle', 'ins.adsbygoogle', '[id^="google_ads"]', '[id^="ad-slot"]', '[id^="ad_slot"]',
    '[id^="adslot"]', '[id^="ad-banner"]', '[id^="ad_banner"]', '[id^="div-gpt-ad"]',
    '[id^="adunit"]', '[id^="ad-unit"]', '[data-ad]', '[data-ad-slot]', '[data-ad-unit]',
    '[data-google-query-id]', 'iframe[src*="doubleclick.net"]', 'iframe[src*="googlesyndication"]',
    'iframe[src*="adservice"]', 'iframe[src*="googleadservices"]', 'iframe[src*="adnxs.com"]',
    'iframe[src*="criteo"]', 'iframe[src*="taboola"]', 'iframe[src*="outbrain"]',
    'iframe[src*="amazon-adsystem"]', 'iframe[src*="pubmatic"]', 'iframe[src*="adform"]',
    'iframe[src*="adroll"]', 'iframe[src*="doubleclick"]', 'img[src*="doubleclick.net"]',
    'img[src*="/ads/"]', 'img[src*="adserver"]', 'img[src*="ad-banner"]',
    'a[href*="doubleclick.net"]', '.ad-container', '.ad-wrapper', '.ad-banner', '.advertisement',
    '.advert', '.ad-slot', '.ad-unit', '.ad-box', '.ad-block', '.ads-container', '.ads-wrapper',
    '.ads-row', '.sponsored-ad', '.sponsored-content', '.native-ad', '.display-ad', '.banner-ad',
    '.popup-ad', '.interstitial-ad', '.video-ad', '.sticky-ad', '.adsbox', '.adsbygoogle',
    '#advertisement', '#advertising', '#ad-banner', '#ad-container', '#ad-wrapper', '.ad-overlay',
    '.ads-overlay', '.ad-popup', '.ad-modal', '.ad-float', '[class*="adsbygoogle"]',
    '[class*="sponsored-ad"]', '[class*="ad-banner"]', '[class*="ad-wrapper"]', '[class*="ads-container"]'
  ];
  var selectorAll = selectors.join(',');
  function hide(el) {
    if (!el || !el.style) return;
    try {
      el.style.setProperty('display', 'none', 'important');
      el.style.setProperty('visibility', 'hidden', 'important');
      el.setAttribute('data-cutacuscat-blocked', '1');
    } catch (e) {}
  }
  function clean(root) {
    if (!root || !root.querySelectorAll) return;
    for (var i = 0; i < selectors.length; i++) {
      try {
        var nodes = root.querySelectorAll(selectors[i]);
        for (var j = 0; j < nodes.length; j++) hide(nodes[j]);
      } catch (e) {}
    }
    try {
      var embeds = root.querySelectorAll('iframe, script, img, ins, embed, object');
      for (var k = 0; k < embeds.length; k++) {
        var el = embeds[k];
        var src = el.src || el.getAttribute('src') || el.getAttribute('data-src') || '';
        if (src && urlBlocked(src)) {
          if (el.tagName === 'SCRIPT') { try { el.remove(); } catch (e) { hide(el); } }
          else hide(el);
        }
      }
    } catch (e) {}
  }
  function start() {
    try {
      var style = document.createElement('style');
      style.id = 'cutacuscat-adblock-style';
      style.textContent = selectorAll.split(',').map(function (s) { return s.trim(); }).join(',\n') +
        '\n{ display: none !important; visibility: hidden !important; }';
      (document.head || document.documentElement).appendChild(style);
    } catch (e) {}
    clean(document);
    try {
      var mo = new MutationObserver(function (mutations) {
        for (var i = 0; i < mutations.length; i++) {
          var added = mutations[i].addedNodes;
          for (var j = 0; j < added.length; j++) {
            var node = added[j];
            if (node.nodeType === 1) {
              try { if (node.matches && node.matches(selectorAll)) hide(node); } catch (e) {}
              clean(node);
            }
          }
        }
      });
      mo.observe(document.documentElement || document, { childList: true, subtree: true });
    } catch (e) {}
    setInterval(function () { clean(document); }, 1500);
  }
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else {
    start();
  }
})();
"##;

const BLOCKER_CSS: &str = r##"
.adsbygoogle, ins.adsbygoogle, [id^="google_ads"], [id^="ad-slot"], [id^="ad_slot"],
[id^="adslot"], [id^="ad-banner"], [id^="ad_banner"], [id^="div-gpt-ad"], [id^="adunit"],
[data-ad], [data-ad-slot], [data-ad-unit], [data-google-query-id],
iframe[src*="doubleclick.net"], iframe[src*="googlesyndication"], iframe[src*="adservice"],
iframe[src*="googleadservices"], iframe[src*="adnxs.com"], iframe[src*="criteo"],
iframe[src*="taboola"], iframe[src*="outbrain"], iframe[src*="amazon-adsystem"],
img[src*="/ads/"], img[src*="adserver"], a[href*="doubleclick.net"],
.ad-container, .ad-wrapper, .ad-banner, .advertisement, .advert, .ad-slot, .ad-unit,
.ad-box, .ad-block, .ads-container, .ads-wrapper, .ads-row, .sponsored-ad,
.sponsored-content, .native-ad, .display-ad, .banner-ad, .popup-ad, .interstitial-ad,
.video-ad, .sticky-ad, .adsbox, #advertisement, #advertising, #ad-banner, #ad-container,
#ad-wrapper, .ad-overlay, .ads-overlay, .ad-popup, .ad-modal, .ad-float,
[class*="adsbygoogle"], [class*="sponsored-ad"] {
    display: none !important;
    visibility: hidden !important;
}
"##;

// ---------------------------------------------------------------------------
// Integracion con WebKit (UserContentManager)
// ---------------------------------------------------------------------------

fn normalize_site(site: &str) -> String {
    site.trim().trim_start_matches("www.").to_ascii_lowercase()
}

const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com", "google-analytics.com",
    "googletagmanager.com", "googletagservices.com", "adservice.google.com", "ads.google.com",
    "adnxs.com", "adsrvr.org", "amazon-adsystem.com", "criteo.com", "criteo.net", "taboola.com",
    "outbrain.com", "pubmatic.com", "rubiconproject.com", "openx.net", "bidswitch.net",
    "adsafeprotected.com", "moatads.com", "scorecardresearch.com", "quantserve.com",
    "comscore.com", "popads.net", "propellerads.com", "adsterra.com", "clickadu.com",
    "hilltopads.net", "onclickads.net", "mgid.com", "revcontent.com", "zedo.com",
    "yieldmo.com", "sharethrough.com", "teads.tv", "spotxchange.com", "spotx.tv",
    "tremorhub.com", "smartadserver.com", "adform.net", "flashtalking.com", "media.net",
    "ads.yahoo.com", "advertising.com", "yieldmanager.com", "bluekai.com", "demdex.net",
    "krxd.net", "everesttech.net", "mathtag.com", "turn.com", "tapad.com", "exelator.com",
    "hotjar.com", "mouseflow.com", "clarity.ms", "mc.yandex.ru", "connect.facebook.net",
    "facebook.com/tr", "analytics.tiktok.com", "ads.tiktok.com", "bat.bing.com",
    "ads.linkedin.com", "snap.licdn.com", "adroll.com", "gumgum.com", "indexww.com",
    "lijit.com", "sovrn.com", "33across.com", "spotx.com", "videoadex.com", "adkernel.com",
    "serving-sys.com", "2mdn.net", "ad.doubleclick.net", "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com", "securepubads.g.doubleclick.net", "pixel.facebook.com",
];

const BLOCKED_PATH_KEYWORDS: &[&str] = &[
    "/ads/", "/adserver", "/adclick", "/bannerad", "/sponsored", "/doubleclick/",
    "/pagead/", "/googlesyndication", "/googleads", "/adsystem", "/popunder", "/popupad",
    "/adframe", "/getad", "/tracking_pixel", "pixel.gif", "/beacon?",
];

pub fn is_blocked_ad_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let host = host_from_url(&lower);
    if !host.is_empty() {
        for domain in BLOCKED_DOMAINS {
            if domain.contains('/') {
                if lower.contains(domain) {
                    return true;
                }
            } else if host == *domain || host.ends_with(&format!(".{domain}")) {
                return true;
            }
        }
        let host_keywords = ["adserver", "adservice", "adsystem", "adtracker", "tracker.", "tracking.", "analytics.", "telemetry.", "pixel."];
        for kw in host_keywords {
            if host.contains(kw) {
                return true;
            }
        }
    }
    for kw in BLOCKED_PATH_KEYWORDS {
        if lower.contains(kw) {
            return true;
        }
    }
    false
}

fn form_has_data(form: &FormData) -> bool {
    !(form.full_name.trim().is_empty()
        && form.email.trim().is_empty()
        && form.phone.trim().is_empty()
        && form.address.trim().is_empty()
        && form.city.trim().is_empty()
        && form.country.trim().is_empty()
        && form.zip.trim().is_empty())
}

fn parse_message(result: &webkit2gtk::JavascriptResult) -> Option<Value> {
    let value = result.js_value()?;
    if !value.is_string() {
        return None;
    }
    let text = value.to_str().to_string();
    serde_json::from_str::<Value>(&text).ok()
}

/// Registra un UserContentManager propio para una pestana, con el canal de
/// mensajes JS->Rust y los scripts que correspondan segun la configuracion.
pub fn setup_tab_content(
    state: &Rc<RefCell<BrowserWindow>>,
    tab_id: u64,
    manager: &UserContentManager,
) {
    let _ = manager.register_script_message_handler("cutacuscat");

    let weak = Rc::downgrade(state);
    manager.connect_script_message_received(Some("cutacuscat"), move |_, result| {
        let Some(state) = weak.upgrade() else {
            return;
        };
        let Some(message) = parse_message(result) else {
            return;
        };
        let kind = message
            .get("type")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let (webview, shared, is_private) = {
            let s = state.borrow();
            let Some(tab) = s.tabs.iter().find(|tab| tab.id == tab_id) else {
                return;
            };
            (tab.webview.clone(), s.shared.clone(), s.is_private)
        };
        let uri = webview.uri().map(|value| value.to_string()).unwrap_or_default();
        if !(uri.starts_with("http://") || uri.starts_with("https://")) {
            return;
        }
        let host = normalize_site(&host_from_url(&uri));
        if host.is_empty() {
            return;
        }

        match kind {
            "autofill-request" => {
                if is_private {
                    return;
                }
                let payload = {
                    let sh = shared.borrow();
                    if !sh.javascript_enabled {
                        return;
                    }
                    let Some(profile) = sh.profiles.get(sh.active_profile) else {
                        return;
                    };
                    let login = profile
                        .passwords
                        .iter()
                        .rev()
                        .find(|entry| normalize_site(&entry.site) == host)
                        .map(|entry| {
                            json!({ "username": entry.username, "password": entry.password })
                        });
                    let form = if sh.form_autofill && form_has_data(&profile.form_data) {
                        serde_json::to_value(&profile.form_data).ok()
                    } else {
                        None
                    };
                    if login.is_none() && form.is_none() {
                        return;
                    }
                    json!({ "login": login, "form": form })
                };
                let script = format!(
                    "window.__cutacuscatFill && window.__cutacuscatFill({});",
                    payload
                );
                let cancellable: Option<&webkit2gtk::gio::Cancellable> = None;
                webview.run_javascript(&script, cancellable, |_| {});
            }
            "save-password" => {
                if is_private {
                    return;
                }
                let username = message
                    .get("username")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(200)
                    .collect::<String>();
                let password = message
                    .get("password")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .chars()
                    .take(500)
                    .collect::<String>();
                if password.is_empty() {
                    return;
                }
                let mut sh = shared.borrow_mut();
                if !sh.javascript_enabled || !sh.password_manager {
                    return;
                }
                let index = sh.active_profile;
                let mut changed = false;
                if let Some(profile) = sh.profiles.get_mut(index) {
                    if let Some(existing) = profile
                        .passwords
                        .iter_mut()
                        .find(|entry| normalize_site(&entry.site) == host && entry.username == username)
                    {
                        if existing.password != password {
                            existing.password = password;
                            changed = true;
                        }
                    } else {
                        profile.passwords.push(SavedPassword {
                            site: host,
                            username,
                            password,
                        });
                        changed = true;
                    }
                }
                if changed {
                    persist_shared(&sh);
                }
            }
            _ => {}
        }
    });

    let shared = state.borrow().shared.clone();
    apply_content_scripts(manager, &shared.borrow());
}

/// Reemplaza los scripts y estilos inyectados en un UserContentManager.
pub fn apply_content_scripts(manager: &UserContentManager, shared: &Shared) {
    manager.remove_all_scripts();
    manager.remove_all_style_sheets();

    let autofill = UserScript::new(
        AUTOFILL_JS,
        UserContentInjectedFrames::TopFrame,
        UserScriptInjectionTime::End,
        &[],
        &[],
    );
    manager.add_script(&autofill);

    if shared.ad_blocker {
        let blocker = UserScript::new(
            BLOCKER_JS,
            UserContentInjectedFrames::AllFrames,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        );
        manager.add_script(&blocker);
        let css = UserStyleSheet::new(
            BLOCKER_CSS,
            UserContentInjectedFrames::AllFrames,
            UserStyleLevel::User,
            &[],
            &[],
        );
        manager.add_style_sheet(&css);
    }

    // Complementos de usuario (scripts/estilos). Compatibilidad básica.
    for addon in &shared.addons {
        if !addon.enabled { continue; }
        let source = addon.source.trim();
        if source.is_empty() { continue; }
        if addon.kind == "userstyle" {
            let css = UserStyleSheet::new(
                source,
                UserContentInjectedFrames::AllFrames,
                UserStyleLevel::User,
                &[],
                &[],
            );
            manager.add_style_sheet(&css);
        } else {
            let script = UserScript::new(
                source,
                UserContentInjectedFrames::AllFrames,
                UserScriptInjectionTime::End,
                &[],
                &[],
            );
            manager.add_script(&script);
        }
    }
}

/// Aplica los scripts a todas las pestanas abiertas y, si se pide, recarga
/// las paginas web para que el cambio surta efecto de inmediato.
pub fn refresh_all_content(shared: &SharedRef, reload: bool) {
    let windows = live_windows(shared);
    for window in windows {
        let tabs: Vec<(UserContentManager, webkit2gtk::WebView)> = {
            let s = window.borrow();
            s.tabs
                .iter()
                .map(|tab| (tab.content_manager.clone(), tab.webview.clone()))
                .collect()
        };
        for (manager, webview) in tabs {
            apply_content_scripts(&manager, &shared.borrow());
            if reload {
                let uri = webview.uri().map(|value| value.to_string()).unwrap_or_default();
                if uri.starts_with("http://") || uri.starts_with("https://") {
                    webview.reload();
                }
            }
        }
    }
}

pub fn set_ad_blocker(shared: &SharedRef, enabled: bool) {
    {
        let mut s = shared.borrow_mut();
        if s.ad_blocker == enabled {
            return;
        }
        s.ad_blocker = enabled;
        persist_shared(&s);
    }
    refresh_all_content(shared, true);
}

pub fn set_password_manager(shared: &SharedRef, enabled: bool) {
    let mut s = shared.borrow_mut();
    if s.password_manager == enabled {
        return;
    }
    s.password_manager = enabled;
    persist_shared(&s);
}

pub fn set_form_autofill(shared: &SharedRef, enabled: bool) {
    let mut s = shared.borrow_mut();
    if s.form_autofill == enabled {
        return;
    }
    s.form_autofill = enabled;
    persist_shared(&s);
}

/// Actualiza el motor de busqueda y el texto de ayuda de la barra de
/// direcciones en todas las ventanas.
pub fn set_search_engine(shared: &SharedRef, engine: SearchEngine) {
    let windows = {
        let mut s = shared.borrow_mut();
        if s.search_engine == engine {
            return;
        }
        s.search_engine = engine;
        persist_shared(&s);
        s.windows.clone()
    };
    for window in windows.into_iter().filter_map(|w| w.upgrade()) {
        if let Some(ui) = get_ui(&window) {
            ui.url_entry.set_placeholder_text(Some(&engine.placeholder()));
        }
    }
}
