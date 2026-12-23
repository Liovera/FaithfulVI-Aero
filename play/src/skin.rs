//! Gives VODKA's launcher a VI look: VI logo for the wordmark, no promo cards, and GlassLab's Aero for web pages
//! (glass_lab::web: its CSS and glass script), with its live glass drawn here from what's behind the window (glass()).
//! The launcher is a Tauri (WebView2) app with its page built into the exe, so nothing is patched on disk:
//! we start it with WebView2's DevTools port open and inject a style over that port. Any failure leaves the launcher as it is.
//! It also adds an "FVI Settings" tab to the launcher's rail; its toggles come back to us through a DevTools binding.
use common::net::{h, H};
use common::{t, wide, Frame, Settings};
use serde_json::{json, Value};
use std::net::TcpListener;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Networking::WinHttp::*;

const LOGO: &str = include_str!("../../assets/vi_logo_metal.svg");
const DBK: &[u8] = include_bytes!("../../assets/dbk_logo_outline.svg");

/// The Fluxer/Ko-fi cards go, the VI logo replaces VODKA's mark and name, and it and our name lead GlassLab's intro.
/// Selectors are VODKA's own markup (checked on 0.8.1); if VODKA renames them, the launcher just looks like stock VODKA.
const CSS: &str = ".rail-links{display:none!important}\
.brand>*{display:none!important}\
.brand::before{content:\"\";width:84px;height:34px;background:var(--fvi-logo) center/contain no-repeat;filter:drop-shadow(0 1px 1px rgba(0,0,0,.85)) drop-shadow(0 3px 6px rgba(0,0,0,.55)) drop-shadow(0 0 10px rgba(120,180,255,.22))}\
:root{--aero-intro-logo:var(--fvi-logo);--aero-intro-word:\"FaithfulVI\"}\
#fvi-pane{display:none}:root.fvi-on #fvi-pane{display:flex;flex-direction:column;gap:16px;padding:24px var(--gutter,40px)}\
:root.fvi-on .canvas-inner>:not(#fvi-pane,#notice,#core-mismatch,.launch-notices),:root.fvi-on #section-tabs,:root.fvi-on .nav .slab{display:none!important}\
#fvi-color{width:46px;height:24px;padding:1px 2px;border:1px solid #000;border-radius:3px;background:#0b2147;box-shadow:inset 0 1px 0 #ffffff30;cursor:pointer}\
#fvi-color:disabled{opacity:.4;cursor:default}";
/// The FVI Settings tab. It has no data-tab, so VODKA's own tab code ignores it; while it's open, VODKA's content is hidden
/// (not replaced, and its notices stay: Play's errors show there) and going anywhere in VODKA brings it back. Rows reuse VODKA's .settings-group, .setting-row and .switch markup.
const TAB_JS: &str = r#"(()=>{const D=__FVI__;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'})[c]);
const tabs=()=>document.querySelectorAll('.top .nav [role="tab"][data-tab]');
const row=(k,l,d)=>`<div class="setting-row"><div class="setting-info"><div class="setting-label-row"><label class="setting-label" for="fvi-${k}">${esc(l)}</label></div><p class="setting-desc">${esc(d)}</p></div><div class="setting-control-cell"><span class="switch"><input type="checkbox" role="switch" id="fvi-${k}" data-fvi="${k}"><span class="switch-track" aria-hidden="true"></span></span></div></div>`;
const show=on=>{const b=document.getElementById('tab-FVI');document.documentElement.classList.toggle('fvi-on',on);
 if(b){b.setAttribute('aria-selected',String(on));b.tabIndex=on?0:-1}
 if(on){last=[...tabs()].find(t=>t.getAttribute('aria-selected')==='true')||last;for(const t of tabs()){t.setAttribute('aria-selected','false');t.tabIndex=-1}window.fviSettings?.('{}')}};
// leaving our tab: VODKA marks the tab it opens, but not the one it thinks is still open (the one before ours), so
// when it marks none, the clicked tab (or that one) is marked here, after VODKA has handled the click
let last=null;
const back=to=>setTimeout(()=>{if(document.documentElement.classList.contains('fvi-on')||[...tabs()].some(t=>t.getAttribute('aria-selected')==='true'))return;
 const t=to||last;if(t?.isConnected){t.setAttribute('aria-selected','true');t.tabIndex=0}},0);
const cell=(k,l,d,c)=>`<div class="setting-row" id="fvi-row-${k}"><div class="setting-info"><div class="setting-label-row"><label class="setting-label" for="fvi-${k}">${esc(l)}</label></div><p class="setting-desc">${esc(d)}</p></div><div class="setting-control-cell">${c}</div></div>`;
const pick=(k,l,d,o)=>cell(k,l,d,`<select class="select-native" id="fvi-${k}" data-fvi="${k}">${o.map(([v,t])=>`<option value="${v}">${esc(t)}</option>`).join('')}</select>`);
const color=(k,l,d)=>cell(k,l,d,`<input type="color" id="fvi-${k}" data-fvi="${k}">`);
// on/off settings are selects of these two values
const ON={dbk:'DBK',basic:'basic'};
const val=i=>i.type==='checkbox'?i.checked:i.type==='color'?i.value:i.value===ON[i.dataset.fvi];
// the logo, the frame (Aero glass or AeroXP's Basic) and the glass's colour, on the page's root
const look=s=>{document.documentElement.classList.toggle('fvi-dbk',!!s.dbk);window.aeroFrame?.(s.basic,s.color);
 const c=document.getElementById('fvi-color');if(c)c.disabled=!!s.basic};
const read=p=>{const s={};for(const i of p.querySelectorAll('[data-fvi]'))s[i.dataset.fvi]=val(i);return s};
window.fviShow=s=>{look(s);for(const i of document.querySelectorAll('[data-fvi]')){const k=i.dataset.fvi;
 if(i.type==='checkbox')i.checked=!!s[k];else if(i.type==='color')i.value=s[k];else i.value=s[k]?ON[k]:i.options[0].value}look(s)};
const ensure=()=>{const nav=document.querySelector('.top .nav'),c=document.querySelector('.canvas-inner');
 if(document.documentElement?.classList.contains('fvi-on'))for(const t of tabs())if(t.getAttribute('aria-selected')==='true')t.setAttribute('aria-selected','false');
 if(nav&&!document.getElementById('tab-FVI')){const b=document.createElement('button');b.type='button';b.className='nv';b.id='tab-FVI';b.title=D.tab;
  b.setAttribute('role','tab');b.setAttribute('aria-controls','fvi-pane');b.setAttribute('aria-selected','false');b.tabIndex=-1;
  b.textContent=D.tab;b.onclick=()=>show(true);nav.appendChild(b)}
 if(c&&!document.getElementById('fvi-pane')){const p=document.createElement('div');p.id='fvi-pane';p.setAttribute('role','tabpanel');p.setAttribute('aria-labelledby','tab-FVI');
  p.innerHTML=`<div class="verdict"><h1>${esc(D.tab)}</h1></div><section class="settings-group flat-rows">${row('discord',D.discord,D.discord2)}${row('tray',D.tray,D.tray2)}${pick('dbk',D.logo,D.logo2,[['VI','VI'],['DBK','DBK']])}${pick('basic',D.frame,D.frame2,[['aero',D.aero],['basic',D.basic]])}${color('color',D.color,D.color2)}</section><p class="setting-desc">FaithfulVI ${esc(D.version)}</p>`;
  p.addEventListener('input',()=>look(read(p)));p.addEventListener('change',e=>{look(read(p));const i=e.target;window.fviSettings?.(JSON.stringify({[i.dataset.fvi]:val(i)}))});c.appendChild(p)}};
const open=()=>document.documentElement.classList.contains('fvi-on');
// VODKA's shortcuts to its tabs and its search leave ours too
document.addEventListener('keydown',e=>{if(open()&&e.ctrlKey&&/^[1-4kf]$/i.test(e.key)){show(false);back(null)}},true);
// the flyout may have changed them meanwhile
addEventListener('focus',()=>{if(open())window.fviSettings?.('{}')});
document.addEventListener('click',e=>{const t=e.target.closest?.('[data-tab],[data-jump-settings],[data-settings-tab],[data-action="rail-status"],#notice [data-action^="notice-open"],#notice [data-action="view-crash"]');
 if(t&&open()){show(false);back(t.matches('.top .nav [role="tab"][data-tab]')?t:null)}},true);
new MutationObserver(ensure).observe(document,{childList:true,subtree:true,attributes:true,attributeFilter:['aria-selected']});ensure();window.fviSettings?.('{}')})()"#;

/// Opens the DevTools port on the launcher's WebView2 and returns it. Keeps Tauri's own default flags, which this variable replaces.
pub fn prepare(cmd: &mut Command) -> Option<u16> {
    let port = TcpListener::bind("127.0.0.1:0").ok()?.local_addr().ok()?.port();
    cmd.env("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", format!("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}"));
    Some(port)
}

/// Waits (in the background) for the launcher's page and puts the logo in; with `play`, then presses its Play button,
/// so the game starts with exactly the settings picked in VODKA. FVI Settings tab changes go to `on_change(discord, tray, dbk)`, None for the ones left alone.
pub fn spawn(port: u16, play: bool, on_change: impl Fn(Option<bool>, Option<bool>, Option<bool>) + Send + 'static) {
    std::thread::spawn(move || { let _ = apply(port, play, &on_change); });
}

/// Clicks VODKA's Play (#topbar-launch, checked on 0.7.6) once the page has it enabled; true if clicked within 20 s
const PLAY: &str = "new Promise(r=>{const t0=Date.now();const f=()=>{const b=document.getElementById('topbar-launch');\
if(b&&!b.disabled){b.click();r(true)}else if(Date.now()-t0>20000)r(false);else setTimeout(f,200)};f()})";

/// Presses Play until the game runs (3 tries). The launcher runs vodka.exe for its own checks as it opens, and
/// refuses Play ("already in use") while one runs: so each try first waits for 2 s without any vodka.exe.
fn play(ws: &WebSocket) -> Option<()> {
    for id in 10..13 {
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut quiet = Instant::now();
        while quiet.elapsed() < Duration::from_secs(2) && Instant::now() < deadline {
            if !crate::procs::find("vodka.exe").is_empty() { quiet = Instant::now(); }
            std::thread::sleep(Duration::from_millis(200));
        }
        let r = ws.call(id, "Runtime.evaluate", json!({ "expression": PLAY, "awaitPromise": true, "returnByValue": true }))?;
        if r["result"]["result"]["value"] != true { return None; }
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(10) {
            if crate::procs::find_game().is_some() { return Some(()); }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    None
}

/// The script that adds our style once the page has a <head>; the root's fvi-dbk class picks the DBK logo
fn script() -> String {
    format!(
        "(()=>{{const add=()=>{{if(document.getElementById('faithfulvi-skin'))return;\
const u=URL.createObjectURL(new Blob([{logo}],{{type:'image/svg+xml'}})),k=URL.createObjectURL(new Blob([{dbk}],{{type:'image/svg+xml'}}));\
const s=document.createElement('style');s.id='faithfulvi-skin';s.textContent=`:root{{--fvi-logo:url(${{u}})}}:root.fvi-dbk{{--fvi-logo:url(${{k}})}}`+{css};document.head.appendChild(s)}};\
document.head?add():document.addEventListener('DOMContentLoaded',add)}})();{glass}{tab}",
        logo = serde_json::to_string(LOGO).unwrap(),
        dbk = serde_json::to_string(std::str::from_utf8(DBK).unwrap()).unwrap(),
        // GlassLab's words for the page in ours: "Show all" on VODKA's Show changed while it filters (a JSON string is a CSS one)
        css = serde_json::to_string(&format!("{CSS}:root{{--aero-show-all:{}}}{}", serde_json::to_string(&t("fvi.show_all")).unwrap(), glass_lab::web::CSS)).unwrap(),
        glass = glass_lab::web::GLASS_JS,
        tab = TAB_JS.replace("__FVI__", &json!({
            "tab": t("fvi.tab"), "version": common::VERSION,
            "discord": t("flyout.discord"), "discord2": t("flyout.discord_caption"),
            "tray": t("flyout.tray"), "tray2": t("flyout.tray_caption"),
            "logo": t("fvi.logo"), "logo2": t("fvi.logo_caption"),
            "frame": t("fvi.frame"), "frame2": t("fvi.frame_caption"), "aero": t("fvi.frame_aero"), "basic": t("fvi.frame_basic"),
            "color": t("fvi.color"), "color2": t("fvi.color_caption"),
        }).to_string())
    )
}

fn apply(port: u16, play: bool, on_change: &dyn Fn(Option<bool>, Option<bool>, Option<bool>)) -> Option<()> {
    // The launcher needs a few seconds to open its page; it never opens one if it handed over to a launcher already running
    let deadline = Instant::now() + Duration::from_secs(20);
    let path = loop {
        if let Some(p) = page_path(port) { break p; }
        if Instant::now() > deadline { return None; }
        std::thread::sleep(Duration::from_millis(250));
    };
    let ws = WebSocket::open(port, &path)?;
    // Reloading while the launcher is still navigating to its page would cancel that and leave it blank: wait for it
    let loaded = json!({ "expression": "location.href.startsWith('http')&&document.readyState==='complete'", "returnByValue": true });
    for id in 100.. {
        if ws.call(id, "Runtime.evaluate", loaded.clone())?["result"]["result"]["value"] == true { break; }
        if Instant::now() > deadline + Duration::from_secs(20) { return None; }
        std::thread::sleep(Duration::from_millis(250));
    }
    // The launcher's CSP blocks images that aren't its own: bypass it, then reload so the new page loads without it
    ws.call(1, "Page.enable", json!({}))?;
    ws.call(2, "Page.setBypassCSP", json!({ "enabled": true }))?;
    // A binding reaches pages loaded later (the reload below) only with Runtime enabled
    ws.call(5, "Runtime.enable", json!({}))?;
    ws.call(6, "Runtime.addBinding", json!({ "name": "fviSettings" }))?;
    ws.call(3, "Page.addScriptToEvaluateOnNewDocument", json!({ "source": script() }))?;
    ws.call(4, "Page.reload", json!({}))?;
    while ws.recv()?["method"] != "Page.loadEventFired" {}
    // The page asks for the settings as it starts, before the load event, which the waits above pass over: send them now
    show(&ws)?;
    // Play has a connection of its own: it can take minutes, and the settings tab is answered meanwhile
    if play {
        let path = path.clone();
        std::thread::spawn(move || WebSocket::open(port, &path).and_then(|ws| self::play(&ws)));
    }
    // again if a page reload cut it off, as long as the launcher answers
    std::thread::spawn(move || while page_path(port).is_some() {
        glass(port, &path);
        std::thread::sleep(Duration::from_secs(1));
    });
    // Stay attached while the launcher runs, for the FVI Settings tab: "{}" asks for the settings, {discord, tray, dbk, basic,
    // color} sets those in it; the frame (basic, color) is saved here, as only the launcher has it
    loop {
        let m = ws.recv()?;
        if m["method"] != "Runtime.bindingCalled" || m["params"]["name"] != "fviSettings" { continue; }
        let Ok(v) = serde_json::from_str::<Value>(m["params"]["payload"].as_str().unwrap_or("")) else { continue };
        if v.as_object().is_some_and(|o| o.is_empty()) { show(&ws)?; continue; }
        let mut f = Frame::load();
        if let Some(basic) = v["basic"].as_bool() { f.basic = basic; }
        if let Some(color) = v["color"].as_str() { f.color = color.to_string(); }
        if f != Frame::load() { let _ = f.save(); }
        BASIC.store(f.basic, Ordering::Relaxed);
        let set = (v["discord"].as_bool(), v["tray"].as_bool(), v["dbk"].as_bool());
        if set != (None, None, None) { on_change(set.0, set.1, set.2); }
    }
}

/// The frame is AeroXP's Basic, which has no glass: glass() draws none
static BASIC: AtomicBool = AtomicBool::new(true);

/// Our settings to the page (fviShow): its FVI Settings tab, the logo, and GlassLab's frame (Basic, colour)
fn show(ws: &WebSocket) -> Option<()> {
    let (s, f) = (Settings::load(), Frame::load());
    BASIC.store(f.basic, Ordering::Relaxed);
    let expr = format!("window.fviShow?.({})", json!({ "discord": s.discord, "tray": s.tray_launcher, "dbk": s.dbk_logo, "basic": f.basic, "color": f.color }));
    ws.send(&json!({ "id": 0, "method": "Runtime.evaluate", "params": { "expression": expr } }).to_string())
}

/// GlassLab's live glass for the launcher's frame: what's behind its window, frosted and refracted as GlassLab draws it,
/// sent to the page's canvas whenever that changes or the window moves. Its own DevTools connection, so it never
/// waits on the settings tab's. Ends when the launcher does.
fn glass(port: u16, path: &str) -> Option<()> {
    use glass_lab::behind::Behind;
    use windows_sys::Win32::{Foundation::{POINT, RECT}, Graphics::Gdi::ClientToScreen, UI::WindowsAndMessaging::*};
    let ws = WebSocket::open(port, path)?;
    let (mut behind, mut drawn, mut paused) = (Behind::default(), None, false);
    for id in 1000.. {
        std::thread::sleep(Duration::from_millis(30));
        let h = crate::launcher_window();
        if h.is_null() { continue; }
        // hidden (auto play, the tray) or minimized: the page can't tell when that's done from outside, so its ribbons are paused
        let unseen = unsafe { IsWindowVisible(h) == 0 || IsIconic(h) != 0 };
        if unseen != paused {
            ws.call(id, "Runtime.evaluate", json!({ "expression": format!("window.aeroPaused={unseen}") }))?;
            paused = unseen;
            continue;
        }
        if unseen { continue; }
        if BASIC.load(Ordering::Relaxed) { drawn = None; continue; }
        let (mut r, mut at): (RECT, POINT) = unsafe { std::mem::zeroed() };
        if unsafe { GetClientRect(h, &mut r) == 0 || ClientToScreen(h, &mut at) == 0 } || r.right < 1 || r.bottom < 1 { continue; }
        let now = (at.x, at.y, r.right as usize, r.bottom as usize);
        if !behind.refresh(h, false) && drawn == Some(now) { continue; }
        let Some(f) = behind.frosted() else { continue };
        let expr = glass_lab::web::draw_js(f, now.0, now.1, now.2, now.3);
        let r = ws.call(id, "Runtime.evaluate", json!({ "expression": expr, "returnByValue": true }))?;
        // a reload drops the canvas: draw again once the new page has one
        drawn = (r["result"]["result"]["value"] == true).then_some(now);
    }
    None
}

/// "/devtools/page/<id>" of the launcher's page, from the DevTools port's /json list
fn page_path(port: u16) -> Option<String> {
    let [req, _conn, _session] = request(port, "/json", false)?;
    let (mut body, mut buf) = (Vec::new(), vec![0u8; 16 * 1024]);
    loop {
        let mut n = 0u32;
        if unsafe { WinHttpReadData(req.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n) } == 0 { return None; }
        if n == 0 { break; }
        body.extend_from_slice(&buf[..n as usize]);
    }
    let list: Value = serde_json::from_slice(&body).ok()?;
    // not the about:blank WebView2 shows first: reloading that would cancel the launcher loading its own page
    let url = list.as_array()?.iter().find(|p| p["type"] == "page" && p["url"] != "about:blank")?["webSocketDebuggerUrl"].as_str()?;
    Some(url.split_once(&format!(":{port}"))?.1.to_string())
}

/// A GET to the DevTools port, answered; returns [request, connection, session] (drop in that order).
/// DevTools' HTTP server doesn't answer a bare HTTP/1.0 request, so this goes through WinHTTP too.
fn request(port: u16, path: &str, websocket: bool) -> Option<[H; 3]> {
    unsafe {
        let session = h(WinHttpOpen(wide("FaithfulVI").as_ptr(), WINHTTP_ACCESS_TYPE_NO_PROXY, std::ptr::null(), std::ptr::null(), 0))?;
        WinHttpSetTimeouts(session.0, 3000, 3000, 3000, if websocket { 0 } else { 15000 });  // the socket idles while the launcher is open
        let conn = h(WinHttpConnect(session.0, wide("127.0.0.1").as_ptr(), port, 0))?;
        let req = h(WinHttpOpenRequest(conn.0, wide("GET").as_ptr(), wide(path).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0))?;
        if (websocket && WinHttpSetOption(req.0, WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, std::ptr::null(), 0) == 0)
            || WinHttpSendRequest(req.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, std::ptr::null_mut()) == 0
        {
            return None;
        }
        Some([req, conn, session])
    }
}

/// A WinHTTP WebSocket to the DevTools port (fields drop in order: socket, request, connection, session)
struct WebSocket { ws: H, _handles: [H; 3] }

impl WebSocket {
    fn open(port: u16, path: &str) -> Option<Self> {
        let handles = request(port, path, true)?;
        let ws = h(unsafe { WinHttpWebSocketCompleteUpgrade(handles[0].0, 0) })?;
        Some(WebSocket { ws, _handles: handles })
    }

    fn send(&self, msg: &str) -> Option<()> {
        let r = unsafe { WinHttpWebSocketSend(self.ws.0, WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE, msg.as_ptr() as _, msg.len() as u32) };
        (r == 0).then_some(())
    }

    /// The next whole message (DevTools sends events between replies)
    fn recv(&self) -> Option<Value> {
        let (mut msg, mut buf) = (Vec::new(), vec![0u8; 64 * 1024]);
        loop {
            let (mut n, mut kind) = (0u32, 0);
            if unsafe { WinHttpWebSocketReceive(self.ws.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n, &mut kind) } != 0 { return None; }
            msg.extend_from_slice(&buf[..n as usize]);
            match kind {
                WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE => continue,
                WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE => return serde_json::from_slice(&msg).ok(),
                _ => return None,  // closed
            }
        }
    }

    /// Sends a DevTools command and waits for its reply; None if it failed
    fn call(&self, id: u32, method: &str, params: Value) -> Option<Value> {
        self.send(&json!({ "id": id, "method": method, "params": params }).to_string())?;
        loop {
            let m = self.recv()?;
            if m["id"] == id { return m.get("error").is_none().then_some(m); }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn script_embeds_logo_and_style() {
        let s = super::script();
        assert!(s.starts_with("(()=>{") && s.contains("feTurbulence") && s.contains(".brand>*") && s.contains("aeroGlass") && s.contains("#aero-glass"));
        assert!(s.contains("const D={") && !s.contains("__FVI__") && s.contains("fviSettings") && s.contains("image/svg+xml"));
    }

    /// Needs a launcher started with the DevTools port: FVI_PORT=<port> cargo test -p PlayGTAVI -- --ignored skin
    #[test]
    #[ignore]
    fn skins_running_launcher() {
        let port: u16 = std::env::var("FVI_PORT").unwrap().parse().unwrap();
        let path = super::page_path(port).expect("page list");
        let ws = super::WebSocket::open(port, &path).expect("websocket");
        assert!(ws.call(1, "Runtime.evaluate", serde_json::json!({ "expression": "1+1" })).is_some(), "call");
        assert!(super::apply(port, false, &|d, t, k| println!("discord {d:?} tray {t:?} dbk {k:?}")).is_some(), "apply");
    }
}
