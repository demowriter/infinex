use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::config::generate_id;
use crate::win32::set_clipboard_text;
use crate::{AppState, ClipboardEntry};

pub trait BridgeHost: Clone + Send + 'static {
    fn state(&self) -> &AppState;
    fn texts_changed(&self, entries: &[ClipboardEntry]);
    fn push_png(&self, bytes: &[u8]) -> Result<(), String>;
}

#[derive(Debug, Clone, Serialize)]
pub struct LanBridgeStatus {
    pub running: bool,
    pub url: String,
    pub port: u16,
}

pub struct LanBridgeManager {
    pub running: Arc<AtomicBool>,
    pub port: Mutex<u16>,
    pub url: Mutex<String>,
}

impl LanBridgeManager {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            port: Mutex::new(0),
            url: Mutex::new(String::new()),
        }
    }

    pub fn status(&self) -> LanBridgeStatus {
        LanBridgeStatus {
            running: self.running.load(Ordering::Relaxed),
            url: self.url.lock().unwrap().clone(),
            port: *self.port.lock().unwrap(),
        }
    }
}

fn detect_lan_ipv4() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                let ip = addr.ip().to_string();
                if ip != "0.0.0.0" && !ip.starts_with("127.") {
                    return ip;
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

pub fn start_lan_bridge(app: &impl BridgeHost, mgr: &LanBridgeManager) -> Result<LanBridgeStatus, String> {
    if mgr.running.load(Ordering::Relaxed) {
        return Ok(mgr.status());
    }
    let listener = TcpListener::bind("0.0.0.0:0")
        .map_err(|e| format!("启动局域网互传服务失败: {e}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("设置非阻塞监听失败: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("读取监听端口失败: {e}"))?
        .port();
    let ip = detect_lan_ipv4();
    let url = format!("http://{ip}:{port}/");

    *mgr.port.lock().unwrap() = port;
    *mgr.url.lock().unwrap() = url.clone();
    mgr.running.store(true, Ordering::Relaxed);

    let stop_flag = mgr.running.clone();
    let app_handle = app.clone();
    std::thread::spawn(move || {
        while stop_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let app_c = app_handle.clone();
                    std::thread::spawn(move || handle_client(stream, app_c));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
    });

    Ok(mgr.status())
}

pub fn stop_lan_bridge(mgr: &LanBridgeManager) -> LanBridgeStatus {
    mgr.running.store(false, Ordering::Relaxed);
    *mgr.port.lock().unwrap() = 0;
    mgr.url.lock().unwrap().clear();
    mgr.status()
}

#[derive(Deserialize)]
struct PushImagePayload {
    data_base64: String,
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn handle_client(mut stream: TcpStream, app: impl BridgeHost) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = request_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let path = parts[1];

    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    let max_body = 12 * 1024 * 1024;
    let mut body = vec![0u8; content_length.min(max_body)];
    if !body.is_empty() && reader.read_exact(&mut body).is_err() {
        write_response(&mut stream, "400 Bad Request", "text/plain; charset=utf-8", b"Bad body");
        return;
    }

    if method == "GET" && path == "/" {
        write_response(&mut stream, "200 OK", "text/html; charset=utf-8", MOBILE_HTML.as_bytes());
        return;
    }

    if method == "GET" && path == "/api/items" {
        let st = app.state();
        let texts: Vec<ClipboardEntry> = st
            .clipboard_history
            .lock()
            .unwrap()
            .iter()
            .take(12)
            .cloned()
            .collect();
        let images: Vec<_> = st
            .clipboard_images
            .lock()
            .unwrap()
            .iter()
            .take(8)
            .filter_map(|image| serde_json::to_value(image).ok())
            .collect();
        let json = serde_json::json!({ "texts": texts, "images": images }).to_string();
        write_response(&mut stream, "200 OK", "application/json; charset=utf-8", json.as_bytes());
        return;
    }

    if method == "POST" && path == "/api/push_text" {
        let text = String::from_utf8_lossy(&body).trim().to_string();
        if text.is_empty() {
            write_response(&mut stream, "400 Bad Request", "application/json; charset=utf-8", br#"{"ok":false}"#);
            return;
        }
        let _ = set_clipboard_text(&text);
        let st = app.state();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let list = {
            let mut guard = st.clipboard_history.lock().unwrap();
            guard.retain(|e| e.content != text);
            guard.insert(
                0,
                ClipboardEntry {
                    id: generate_id(),
                    content: text,
                    timestamp: now,
                },
            );
            guard.truncate(60);
            guard.clone()
        };
        app.texts_changed(&list);
        write_response(&mut stream, "200 OK", "application/json; charset=utf-8", br#"{"ok":true}"#);
        return;
    }

    if method == "POST" && path == "/api/push_image" {
        let Ok(payload) = serde_json::from_slice::<PushImagePayload>(&body) else {
            write_response(&mut stream, "400 Bad Request", "application/json; charset=utf-8", br#"{"ok":false}"#);
            return;
        };
        use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
        let raw_b64 = payload
            .data_base64
            .split_once(',')
            .map(|(_, b)| b)
            .unwrap_or(&payload.data_base64);
        let Ok(bytes) = BASE64.decode(raw_b64.trim()) else {
            write_response(&mut stream, "400 Bad Request", "application/json; charset=utf-8", br#"{"ok":false}"#);
            return;
        };
        match app.push_png(&bytes) {
            Ok(_) => write_response(&mut stream, "200 OK", "application/json; charset=utf-8", br#"{"ok":true}"#),
            Err(_) => write_response(&mut stream, "500 Internal Server Error", "application/json; charset=utf-8", br#"{"ok":false}"#),
        }
        return;
    }

    write_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"Not Found");
}

const MOBILE_HTML: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1">
<title>Infinex 手机互传</title>
<style>
  :root{color-scheme:dark;--bg:#0b0b0c;--card:#161618;--bd:rgba(255,255,255,.1);--fg:#fafafa;--mut:#a1a1aa;--acc:#8b5cf6;}
  *{box-sizing:border-box}body{margin:0;padding:16px;font-family:-apple-system,system-ui,sans-serif;background:var(--bg);color:var(--fg)}
  h1{font-size:18px;margin:0 0 12px;display:flex;justify-content:space-between;align-items:center}
  .card{background:var(--card);border:1px solid var(--bd);border-radius:14px;padding:14px;margin-bottom:14px}
  textarea{width:100%;min-height:84px;border-radius:10px;border:1px solid var(--bd);background:#0f0f11;color:var(--fg);padding:10px;font-size:15px;outline:none}
  .row{display:flex;gap:8px;margin-top:10px;flex-wrap:wrap}
  button,label.btn{border:none;border-radius:10px;padding:10px 14px;font-size:14px;font-weight:600;background:var(--acc);color:#fff;cursor:pointer;display:inline-flex;align-items:center;gap:6px}
  button.sec,label.sec{background:#222225;color:var(--fg);border:1px solid var(--bd)}
  .item{padding:10px;border-radius:10px;background:#0f0f11;border:1px solid var(--bd);margin-top:8px;font-size:13px;word-break:break-all}
  .grid{display:grid;grid-template-columns:repeat(2,1fr);gap:8px;margin-top:8px}
  .grid img{width:100%;height:110px;object-fit:cover;border-radius:8px;border:1px solid var(--bd)}
  #msg{font-size:12px;color:#34d399;margin-left:8px}
</style>
</head>
<body>
  <h1><span>Infinex 局域网互传</span><span id="msg"></span></h1>
  <div class="card">
    <textarea id="txt" placeholder="输入或粘贴文字、链接发送到电脑剪贴板..."></textarea>
    <div class="row">
      <button onclick="sendText()">发送到电脑</button>
      <label class="btn sec">传图片/拍照<input type="file" accept="image/*" hidden onchange="sendImg(this)"></label>
      <button class="btn sec" onclick="loadItems()">刷新</button>
    </div>
  </div>
  <div class="card">
    <div style="font-size:13px;color:var(--mut)">电脑最新剪贴板（点击文字复制）</div>
    <div id="texts"></div>
    <div id="imgs" class="grid"></div>
  </div>
<script>
function tip(s){const el=document.getElementById('msg');el.textContent=s;setTimeout(()=>el.textContent='',2000);}
async function sendText(){
  const v=document.getElementById('txt').value.trim(); if(!v)return;
  await fetch('/api/push_text',{method:'POST',body:v});
  document.getElementById('txt').value=''; tip('已发到电脑'); loadItems();
}
function sendImg(input){
  const f=input.files&&input.files[0]; if(!f)return;
  const r=new FileReader();
  r.onload=()=>{
    const img=new Image();
    img.onload=async()=>{
      const max=1280, sc=Math.min(1, max/Math.max(img.width||1, img.height||1));
      const w=Math.max(1, Math.round(img.width*sc)), h=Math.max(1, Math.round(img.height*sc));
      const c=document.createElement('canvas'); c.width=w; c.height=h;
      c.getContext('2d').drawImage(img,0,0,w,h);
      await fetch('/api/push_image',{method:'POST',body:JSON.stringify({data_base64:c.toDataURL('image/png')})});
      tip('图片已发到电脑'); loadItems();
    };
    img.src=r.result;
  };
  r.readAsDataURL(f);
}
async function loadItems(){
  const d=await (await fetch('/api/items')).json();
  const tb=document.getElementById('texts'); tb.innerHTML='';
  (d.texts||[]).forEach(t=>{
    const div=document.createElement('div'); div.className='item'; div.textContent=t.content;
    div.onclick=()=>{navigator.clipboard?.writeText(t.content);tip('已复制');};
    tb.appendChild(div);
  });
  const ib=document.getElementById('imgs'); ib.innerHTML='';
  (d.images||[]).forEach(im=>{
    const a=document.createElement('a'); a.href=im.thumb_data_url; a.download='clip_'+im.id+'.png';
    const img=document.createElement('img'); img.src=im.thumb_data_url; a.appendChild(img); ib.appendChild(a);
  });
}
loadItems();
</script>
</body>
</html>"#;
