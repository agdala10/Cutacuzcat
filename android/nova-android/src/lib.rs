use jni::objects::{JClass, JString};
use jni::sys::{jbyteArray, jstring};
use jni::JNIEnv;
use nova_common::{Capabilities, CompatMode, MemoryBudget};
use nova_net::NetClient;
use nova_render::{parse_html, render};
use std::sync::Mutex;

static LAST_INFO: Mutex<String> = Mutex::new(String::new());
static SHIELD: std::sync::OnceLock<Mutex<nova_shield::ShieldCore>> = std::sync::OnceLock::new();

fn shield() -> &'static Mutex<nova_shield::ShieldCore> {
    SHIELD.get_or_init(|| Mutex::new(nova_shield::ShieldCore::default()))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_agdala_cutacuscat_NovaBridge_renderUrl(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jbyteArray {
    let url: String = env.get_string(&url).map(|s| s.into()).unwrap_or_else(|_| "https://example.com".into());
    let net = NetClient::new(Capabilities::default());
    let resp = net.fetch(&url);
    let mut budget = MemoryBudget::new_mb(96);
    let (ppm, info) = match parse_html(&resp.body, CompatMode::Standards, &mut budget) {
        Ok(dom) => {
            let result = render(&dom);
            let sheet = nova_style::default_stylesheet();
            let layout = nova_layout::build_and_layout(&dom, &sheet, 980.0);
            let h = (layout.root.rect.h.ceil() as u32).clamp(200, 1600);
            let dl = nova_paint::build_display_list(&layout.root, 980, h);
            let fonts = nova_paint::FontStore::load_system();
            let assets = std::collections::HashMap::new();
            let ppm = nova_paint::raster_ppm(&dl, &fonts, &assets);
            let info = format!("{}\n{}", result.title, net.shield_stats());
            (ppm, info)
        }
        Err(e) => ("P3\n1 1\n255\n255 255 255\n".to_string(), format!("Error Nova: {}", e)),
    };
    if let Ok(mut g) = LAST_INFO.lock() { *g = info; }
    let bytes = ppm.into_bytes();
    let out = env.byte_array_from_slice(&bytes).unwrap();
    out.into_raw()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_agdala_cutacuscat_NovaBridge_lastInfo(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let s = LAST_INFO.lock().map(|g| g.clone()).unwrap_or_default();
    env.new_string(s).unwrap().into_raw()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_agdala_cutacuscat_NovaBridge_shouldBlock(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jni::sys::jboolean {
    let url: String = env.get_string(&url).map(|s| s.into()).unwrap_or_default();
    if let Ok(mut sh) = shield().lock() {
        let d = sh.evaluate_url(&url);
        if d.blocked { return 1; }
    }
    0
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_org_agdala_cutacuscat_NovaBridge_learnBlock(
    mut env: JNIEnv,
    _class: JClass,
    kind: JString,
    sample: JString,
) {
    let kind: String = env.get_string(&kind).map(|s| s.into()).unwrap_or_default();
    let sample: String = env.get_string(&sample).map(|s| s.into()).unwrap_or_default();
    if let Ok(mut sh) = shield().lock() {
        sh.learn_rule(&kind, &sample);
    }
}
