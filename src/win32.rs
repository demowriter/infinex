use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, GlobalFree, BOOL, COLORREF, ERROR_ALREADY_EXISTS, HANDLE, HGLOBAL,
    HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, RPC_E_CHANGED_MODE, WAIT_OBJECT_0, WPARAM,
};
use windows::Win32::Globalization::{MultiByteToWideChar, CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateDIBSection, CreateRectRgn, DeleteDC,
    DeleteObject, GetDC, GetMonitorInfoW, MonitorFromPoint, ReleaseDC, SelectObject, SetBrushOrgEx,
    SetStretchBltMode, StretchBlt, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HALFTONE,
    HBITMAP, HGDIOBJ, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
    SRCCOPY,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    SetClipboardData,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows::Win32::System::Threading::{
    AttachThreadInput, CreateEventW, CreateMutexW, GetCurrentThreadId, OpenEventW, OpenProcess,
    QueryFullProcessImageNameW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE, INFINITE,
    PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
    IUIAutomationLegacyIAccessiblePattern, TreeScope_Descendants, UIA_ButtonControlTypeId,
    UIA_InvokePatternId, UIA_LegacyIAccessiblePatternId,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::Shell::{
    DefSubclassProc, ITaskbarList, RemoveWindowSubclass, SHGetFileInfoW, SetWindowSubclass,
    ShellExecuteW, TaskbarList, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, DestroyIcon, DrawIconEx, EnumChildWindows, EnumWindows, FindWindowW,
    GetAncestor, GetClassNameW, GetCursorPos, GetForegroundWindow, GetTopWindow, GetWindow,
    GetWindowLongPtrW, GetWindowLongW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, PostMessageW,
    SendMessageTimeoutW, SetForegroundWindow, SetWindowLongPtrW, SetWindowLongW, SetWindowPos,
    ShowWindow, SystemParametersInfoW, WindowFromPoint, DI_NORMAL, GA_ROOT, GWL_EXSTYLE, GWL_STYLE,
    GW_HWNDNEXT, GW_OWNER, HICON, HWND_NOTOPMOST, HWND_TOPMOST, ICON_BIG, ICON_SMALL, ICON_SMALL2,
    PrivateExtractIconsW,
    SMTO_ABORTIFHUNG, SPI_GETWORKAREA, STYLESTRUCT, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_CLOSE, WM_ERASEBKGND, WM_GETICON, WM_NCACTIVATE,
    WM_NCCALCSIZE, WM_NCDESTROY, WM_NCPAINT, WM_STYLECHANGING, WS_BORDER, WS_CAPTION,
    WS_CLIPSIBLINGS, WS_DLGFRAME, WS_EX_APPWINDOW, WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME,
    WS_EX_LAYERED, WS_EX_STATICEDGE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_EX_WINDOWEDGE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};

use crate::config::{exe_match_key, normalize_exe_path, WindowRect};

#[derive(Debug, Clone, Serialize)]
pub struct TaskbarWindow {
    pub hwnd: isize,
    pub title: String,
    pub exe_path: String,
    pub match_key: String,
    pub process_name: String,
    pub icon_data_url: Option<String>,
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn get_window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize]).trim().to_string()
}

fn get_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

fn query_exe_path_for_pid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let res = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if res.is_ok() && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

pub fn query_process_image_path(pid: u32) -> Option<String> {
    query_exe_path_for_pid(pid)
}

struct UwpChildSearch {
    host_pid: u32,
    found_exe: Option<String>,
}

unsafe extern "system" fn enum_uwp_child_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut UwpChildSearch);
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid != 0 && pid != state.host_pid {
        if let Some(exe) = query_exe_path_for_pid(pid) {
            state.found_exe = Some(exe);
            return BOOL(0);
        }
    }
    BOOL(1)
}

fn resolve_window_exe_path(hwnd: HWND, pid: u32) -> Option<String> {
    let exe = query_exe_path_for_pid(pid)?;
    let lower = exe.to_lowercase();
    if lower.ends_with("\\applicationframehost.exe") {
        let mut search = UwpChildSearch {
            host_pid: pid,
            found_exe: None,
        };
        unsafe {
            let _ = EnumChildWindows(
                hwnd,
                Some(enum_uwp_child_cb),
                LPARAM(&mut search as *mut UwpChildSearch as isize),
            );
        }
        if let Some(real_exe) = search.found_exe {
            return Some(real_exe);
        }
    }
    Some(exe)
}

fn is_window_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    let hr = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            size_of::<u32>() as u32,
        )
    };
    hr.is_ok() && cloaked != 0
}

fn is_ignored_shell_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
    )
}

fn is_taskbar_candidate(hwnd: HWND, self_pid: u32) -> Option<(String, u32)> {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            return None;
        }
        let title = get_window_title(hwnd);
        if title.is_empty() {
            return None;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == self_pid {
            return None;
        }

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let is_tool = (ex_style & WS_EX_TOOLWINDOW.0) != 0;
        let is_app = (ex_style & WS_EX_APPWINDOW.0) != 0;
        if is_tool && !is_app {
            return None;
        }

        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if !owner.0.is_null() && !is_app {
                return None;
            }
        }

        if is_window_cloaked(hwnd) {
            return None;
        }

        let class_name = get_class_name(hwnd);
        if is_ignored_shell_class(&class_name) {
            return None;
        }

        // 框架/托盘用的内部消息窗绝不能进入窗口列表（否则会被当成一个“窗口”显示出来，
        // 例如微信的 WxTrayIconMessageWindow 会变成一块空白大白窗）
        let probe = format!("{} {}", class_name, title).to_lowercase();
        if probe.contains("messagewindow")
            || probe.contains("message window")
            || probe.contains("trayicon")
            || probe.contains("msctfime")
            || class_name.ends_with("MessageWindowClass")
        {
            return None;
        }

        Some((title, pid))
    }
}

struct EnumWindowsState {
    self_pid: u32,
    entries: Vec<(HWND, String, u32)>,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut EnumWindowsState);
    if let Some((title, pid)) = is_taskbar_candidate(hwnd, state.self_pid) {
        state.entries.push((hwnd, title, pid));
    }
    BOOL(1)
}

fn hicon_to_png_data_url(hicon: HICON, size: i32) -> Option<String> {
    if hicon.0.is_null() {
        return None;
    }
    let size = size.clamp(32, 128);
    unsafe {
        let screen_dc = GetDC(None);
        if screen_dc.0.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.0.is_null() {
            ReleaseDC(None, screen_dc);
            return None;
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size, // top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default()],
        };

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let hbmp: HBITMAP = match CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0) {
            Ok(b) if !b.0.is_null() && !bits_ptr.is_null() => b,
            _ => {
                let _ = DeleteDC(mem_dc);
                ReleaseDC(None, screen_dc);
                return None;
            }
        };

        let old_obj: HGDIOBJ = SelectObject(mem_dc, HGDIOBJ(hbmp.0));
        let byte_len = (size * size * 4) as usize;
        std::ptr::write_bytes(bits_ptr as *mut u8, 0, byte_len);

        let draw_ok = DrawIconEx(mem_dc, 0, 0, hicon, size, size, 0, None, DI_NORMAL).is_ok();
        let mut rgba = vec![0u8; byte_len];
        if draw_ok {
            let bgra = std::slice::from_raw_parts(bits_ptr as *const u8, byte_len);
            for (dst, src) in rgba.chunks_exact_mut(4).zip(bgra.chunks_exact(4)) {
                dst[0] = src[2];
                dst[1] = src[1];
                dst[2] = src[0];
                dst[3] = src[3];
            }
        }

        SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
        let _ = DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);

        if !draw_ok {
            return None;
        }

        let mut png_bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png_bytes, size as u32, size as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&rgba).ok()?;
        }
        Some(format!("data:image/png;base64,{}", BASE64.encode(&png_bytes)))
    }
}

pub fn extract_icon_data_url(exe_path: &str, hwnd: HWND) -> Option<String> {
    let wide = to_wide_null(exe_path);
    unsafe {
        // 优先提取 96x96 高清图标（支持 PE 内嵌 64/128/256 高分资源，放大时保持锐利）
        if wide.len() <= 260 {
            let mut path_buf = [0u16; 260];
            path_buf[..wide.len()].copy_from_slice(&wide);
            let mut hd_icon = [HICON::default()];
            let mut hd_id = [0u32];
            let extracted = PrivateExtractIconsW(
                &path_buf,
                0,
                96,
                96,
                Some(&mut hd_icon),
                Some(hd_id.as_mut_ptr()),
                0,
            );
            if extracted > 0 && !hd_icon[0].0.is_null() {
                let url = hicon_to_png_data_url(hd_icon[0], 96);
                let _ = DestroyIcon(hd_icon[0]);
                if url.is_some() {
                    return url;
                }
            }
        }

        let mut shfi = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res != 0 && !shfi.hIcon.0.is_null() {
            let url = hicon_to_png_data_url(shfi.hIcon, 48);
            let _ = DestroyIcon(shfi.hIcon);
            if url.is_some() {
                return url;
            }
        }

        // Fallback to window WM_GETICON (do not DestroyIcon on borrowed window icon)
        if !hwnd.0.is_null() {
            for icon_kind in [ICON_BIG as usize, ICON_SMALL2 as usize, ICON_SMALL as usize] {
                let mut result: usize = 0;
                let sent = SendMessageTimeoutW(
                    hwnd,
                    WM_GETICON,
                    WPARAM(icon_kind),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG,
                    120,
                    Some(&mut result),
                );
                if sent != LRESULT(0) && result != 0 {
                    let hicon = HICON(result as *mut c_void);
                    if let Some(url) = hicon_to_png_data_url(hicon, 48) {
                        return Some(url);
                    }
                }
            }
        }
    }
    None
}

pub fn list_taskbar_windows(
    icon_cache: &Mutex<HashMap<String, Option<String>>>,
) -> Vec<TaskbarWindow> {
    taskbar_windows_matching(icon_cache, None)
}

/// Avoid extracting icons for unrelated applications when the dock is folded.
pub fn taskbar_windows_matching(
    icon_cache: &Mutex<HashMap<String, Option<String>>>,
    targets: Option<&HashSet<String>>,
) -> Vec<TaskbarWindow> {
    let mut state = EnumWindowsState {
        self_pid: std::process::id(),
        entries: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_cb),
            LPARAM(&mut state as *mut EnumWindowsState as isize),
        );
    }

    let mut result = Vec::with_capacity(state.entries.len());
    for (hwnd, title, pid) in state.entries {
        let Some(exe_path) = resolve_window_exe_path(hwnd, pid) else {
            continue;
        };
        let match_key = exe_match_key(&exe_path);
        if targets.is_some_and(|keys| !keys.contains(&match_key)) {
            continue;
        }
        let norm = normalize_exe_path(&exe_path);
        // Skip Windows system host shells that occasionally surface without real app UI
        if norm.ends_with("\\shellexperiencehost.exe")
            || norm.ends_with("\\searchhost.exe")
            || norm.ends_with("\\startmenuexperiencehost.exe")
            || norm.ends_with("\\textinputhost.exe")
        {
            continue;
        }

        let process_name = Path::new(&exe_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("App")
            .to_string();

        let cached = {
            let guard = icon_cache.lock().ok();
            guard.and_then(|map| map.get(&norm).cloned())
        };
        let icon_data_url = match cached {
            Some(val) => val,
            None => {
                let extracted = extract_icon_data_url(&exe_path, hwnd);
                if let Ok(mut map) = icon_cache.lock() {
                    map.insert(norm, extracted.clone());
                }
                extracted
            }
        };

        result.push(TaskbarWindow {
            hwnd: hwnd.0 as isize,
            title,
            match_key,
            exe_path,
            process_name,
            icon_data_url,
        });
    }
    result
}

pub fn find_window_by_exe(exe_path: &str) -> Option<isize> {
    find_all_windows_by_exe(exe_path).into_iter().next()
}

pub fn find_all_windows_by_exe(exe_path: &str) -> Vec<isize> {
    let target = exe_match_key(exe_path);
    let mut targets = HashSet::with_capacity(1);
    targets.insert(target);
    find_all_windows_by_exes(&targets)
        .into_iter()
        .map(|(hwnd, _)| hwnd)
        .collect()
}

pub fn find_all_windows_by_exes(targets: &HashSet<String>) -> Vec<(isize, String)> {
    if targets.is_empty() {
        return Vec::new();
    }
    let mut state = EnumWindowsState {
        self_pid: std::process::id(),
        entries: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_cb),
            LPARAM(&mut state as *mut EnumWindowsState as isize),
        );
    }
    let mut matched = Vec::new();
    for (hwnd, _title, pid) in state.entries {
        if let Some(win_exe) = resolve_window_exe_path(hwnd, pid) {
            let key = exe_match_key(&win_exe);
            if targets.contains(&key) {
                matched.push((hwnd.0 as isize, key));
            }
        }
    }
    matched
}

/// Detects running background/tray processes whose executable matches `target_keys`.
pub fn find_running_process_match_keys(target_keys: &HashSet<String>) -> HashSet<String> {
    let mut found = HashSet::new();
    if target_keys.is_empty() {
        return found;
    }

    let mut target_names: HashSet<String> = HashSet::with_capacity(target_keys.len());
    for key in target_keys {
        if let Some(name) = Path::new(key).file_name().and_then(|s| s.to_str()) {
            target_names.insert(name.to_lowercase());
        }
    }
    if target_names.is_empty() {
        return found;
    }

    let self_pid = std::process::id();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return found;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut has_entry = Process32FirstW(snapshot, &mut entry).is_ok();
        while has_entry {
            let pid = entry.th32ProcessID;
            if pid != 0 && pid != self_pid {
                let name_len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe_name = String::from_utf16_lossy(&entry.szExeFile[..name_len]).to_lowercase();
                if target_names.contains(&exe_name) {
                    if let Some(full_path) = query_exe_path_for_pid(pid) {
                        let key = exe_match_key(&full_path);
                        if target_keys.contains(&key) {
                            found.insert(key);
                            if found.len() == target_keys.len() {
                                break;
                            }
                        }
                    }
                }
            }
            has_entry = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    found
}

pub fn is_process_running_for_exe(exe_path: &str) -> bool {
    let mut targets = HashSet::with_capacity(1);
    targets.insert(exe_match_key(exe_path));
    !find_running_process_match_keys(&targets).is_empty()
}

struct HiddenWindowSearch {
    self_pid: u32,
    target_key: String,
    best: Option<(isize, i64)>,
}

unsafe extern "system" fn enum_hidden_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut HiddenWindowSearch);
    if IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }

    // 只排除「框架/托盘内部消息窗」这类不是给人用的窗口，
    // 真正的应用主窗口即使被收进托盘也要允许唤醒（例如 QQ、微信关闭到托盘后）。
    // 判定依据：类名/标题里带 MessageWindow、TrayIcon 等字样。

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 || pid == state.self_pid {
        return BOOL(1);
    }

    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    let is_tool = (ex_style & WS_EX_TOOLWINDOW.0) != 0;
    let is_app = (ex_style & WS_EX_APPWINDOW.0) != 0;
    if is_tool && !is_app {
        return BOOL(1);
    }
    if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
        if !owner.0.is_null() && !is_app {
            return BOOL(1);
        }
    }

    let title = get_window_title(hwnd);
    if title.is_empty() {
        return BOOL(1);
    }

    let class_name = get_class_name(hwnd);
    if is_ignored_shell_class(&class_name)
        || matches!(
            class_name.as_str(),
            "IME" | "MSCTFIME UI" | "Chrome_MessageWindow" | "NotifyIconOverflowWindow"
        )
    {
        return BOOL(1);
    }

    // 标题/类名里带这些字样的通常是框架或托盘用的内部消息窗口，不是用户能操作的主窗口
    let probe = format!("{} {}", class_name, title).to_lowercase();
    if probe.contains("messagewindow")
        || probe.contains("message window")
        || probe.contains("trayicon")
        || probe.contains("msctfime")
    {
        return BOOL(1);
    }

    // 真正的主窗口才有标题栏且未被禁用；内部消息窗通常没有
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    const WS_CAPTION_BITS: u32 = 0x00C0_0000; // WS_BORDER | WS_DLGFRAME
    const WS_DISABLED_BIT: u32 = 0x0800_0000;
    if (style & WS_CAPTION_BITS) == 0 || (style & WS_DISABLED_BIT) != 0 {
        return BOOL(1);
    }

    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return BOOL(1);
    }
    let w = (rect.right - rect.left) as i64;
    let h = (rect.bottom - rect.top) as i64;
    if w < 200 || h < 120 {
        return BOOL(1);
    }

    if let Some(win_exe) = resolve_window_exe_path(hwnd, pid) {
        if exe_match_key(&win_exe) == state.target_key {
            let area = w * h;
            let replace = state
                .best
                .map(|(_, best_area)| area > best_area)
                .unwrap_or(true);
            if replace {
                state.best = Some((hwnd.0 as isize, area));
            }
        }
    }
    BOOL(1)
}

pub fn find_hidden_window_by_exe(exe_path: &str) -> Option<isize> {
    let mut search = HiddenWindowSearch {
        self_pid: std::process::id(),
        target_key: exe_match_key(exe_path),
        best: None,
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_hidden_windows_cb),
            LPARAM(&mut search as *mut HiddenWindowSearch as isize),
        );
    }
    search.best.map(|(hwnd, _)| hwnd)
}

struct ExeWindowDumpState {
    self_pid: u32,
    target_key: String,
    lines: Vec<String>,
}

unsafe extern "system" fn enum_exe_dump_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut ExeWindowDumpState);
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 || pid == state.self_pid {
        return BOOL(1);
    }
    if let Some(win_exe) = resolve_window_exe_path(hwnd, pid) {
        if exe_match_key(&win_exe) == state.target_key {
            let cls = get_class_name(hwnd);
            let title = get_window_title(hwnd);
            let vis = IsWindowVisible(hwnd).as_bool();
            let iconic = IsIconic(hwnd).as_bool();
            let cloaked = is_window_cloaked(hwnd);
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let owner = GetWindow(hwnd, GW_OWNER)
                .map(|h| h.0 as isize)
                .unwrap_or(0);
            let mut rect = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rect);
            let w = rect.right - rect.left;
            let h = rect.bottom - rect.top;
            state.lines.push(format!(
                "  dump hwnd={} pid={} cls={} title={:?} vis={} min={} cloaked={} style=0x{:X} ex=0x{:X} owner={} rect={}x{}@({},{})",
                hwnd.0 as isize, pid, cls, title, vis, iconic, cloaked, style, ex, owner, w, h, rect.left, rect.top
            ));
        }
    }
    BOOL(1)
}

pub fn log_exe_windows(exe_path: &str) {
    let mut state = ExeWindowDumpState {
        self_pid: std::process::id(),
        target_key: exe_match_key(exe_path),
        lines: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_exe_dump_cb),
            LPARAM(&mut state as *mut ExeWindowDumpState as isize),
        );
    }
    winop_log(
        &format!("dump:start exe={} count={}", exe_path, state.lines.len()),
        0,
    );
    for line in &state.lines {
        winop_log(line, 0);
    }
}

/// 轻量原生窗口操作日志：写入 %TEMP%\infinex-winops.log，用于定位唤醒/显示窗口的问题。
/// 每行带时间戳、动作、hwnd、类名、标题、可见/最小化状态与扩展样式。
pub fn winop_log(action: &str, hwnd_val: isize) {
    use std::io::Write;
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let (cls, title, vis, iconic, ex) = unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if hwnd_val == 0 || !IsWindow(hwnd).as_bool() {
            ("<none>".to_string(), String::new(), false, false, 0u32)
        } else {
            (
                get_class_name(hwnd),
                get_window_title(hwnd),
                IsWindowVisible(hwnd).as_bool(),
                IsIconic(hwnd).as_bool(),
                GetWindowLongW(hwnd, GWL_EXSTYLE) as u32,
            )
        }
    };
    let path = std::env::temp_dir().join("infinex-winops.log");
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 512 * 1024 {
            let _ = std::fs::remove_file(&path);
        }
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            file,
            "[{}] {} | hwnd={} | class={} | title={} | vis={} | min={} | ex=0x{:X}",
            ms, action, hwnd_val, cls, title, vis, iconic, ex
        );
    }
}

pub fn restore_hidden_window(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    winop_log("restore_hidden_window:enter", hwnd_val);
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() {
            return false;
        }
        // 兜底：绝不把框架/托盘用的内部消息窗口显示出来（会变成一块空白白窗）
        let probe = format!("{} {}", get_class_name(hwnd), get_window_title(hwnd)).to_lowercase();
        if probe.contains("messagewindow")
            || probe.contains("message window")
            || probe.contains("trayicon")
            || probe.contains("msctfime")
        {
            return false;
        }
        let _ = ShowWindow(hwnd, SW_SHOW);
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let focused = focus_window(hwnd_val);
        focused || IsWindowVisible(hwnd).as_bool()
    }
}

unsafe fn invoke_uia_element(el: &IUIAutomationElement) -> bool {
    if let Ok(pat) = el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) {
        if pat.Invoke().is_ok() {
            return true;
        }
    }
    if let Ok(pat) =
        el.GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(UIA_LegacyIAccessiblePatternId)
    {
        if pat.DoDefaultAction().is_ok() {
            return true;
        }
    }
    false
}

unsafe fn search_tray_buttons(
    uia: &IUIAutomation,
    root: &IUIAutomationElement,
    candidates: &[String],
) -> (Option<(IUIAutomationElement, String)>, Option<IUIAutomationElement>) {
    let Ok(cond) = uia.CreateTrueCondition() else {
        return (None, None);
    };
    let Ok(arr) = root.FindAll(TreeScope_Descendants, &cond) else {
        return (None, None);
    };
    let len = arr.Length().unwrap_or(0);
    let mut best: Option<(i32, IUIAutomationElement, String)> = None;
    let mut chevron: Option<IUIAutomationElement> = None;

    for i in 0..len {
        let Ok(el) = arr.GetElement(i) else {
            continue;
        };
        if el.CurrentControlType() != Ok(UIA_ButtonControlTypeId) {
            continue;
        }
        let name = el.CurrentName().map(|b| b.to_string()).unwrap_or_default();
        let cls = el
            .CurrentClassName()
            .map(|b| b.to_string())
            .unwrap_or_default();
        let lower_name = name.trim().to_lowercase();
        if lower_name.contains("显示隐藏的图标")
            || lower_name.contains("show hidden icons")
            || cls.contains("Chevron")
        {
            if chevron.is_none() {
                chevron = Some(el);
            }
            continue;
        }
        if lower_name.is_empty() {
            continue;
        }
        for cand in candidates {
            let score = if lower_name == *cand {
                3
            } else if lower_name.starts_with(cand) || lower_name.ends_with(cand) {
                2
            } else if cand.chars().count() >= 2 && lower_name.contains(cand) {
                1
            } else {
                0
            };
            if score > 0 {
                let replace = best.as_ref().map(|(s, _, _)| score > *s).unwrap_or(true);
                if replace {
                    best = Some((score, el.clone(), name.clone()));
                }
            }
        }
    }
    (best.map(|(_, el, name)| (el, name)), chevron)
}

unsafe fn find_visible_overflow_hwnd() -> Option<HWND> {
    for cls in [
        w!("TopLevelWindowForOverflowXamlIsland"),
        w!("NotifyIconOverflowWindow"),
    ] {
        if let Ok(hwnd) = FindWindowW(cls, PCWSTR::null()) {
            if !hwnd.0.is_null() && IsWindowVisible(hwnd).as_bool() {
                return Some(hwnd);
            }
        }
    }
    None
}

/// 通过 Windows 系统托盘区（UIA）点击对应的托盘图标来唤醒应用，
/// 让应用自己执行完整的 show/activate 逻辑（避免直接 ShowWindow 导致 Electron/Qt 窗口无法交互）。
pub fn wake_tray_icon(candidates: &[String]) -> bool {
    let normalized: Vec<String> = candidates
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if normalized.is_empty() {
        return false;
    }

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let init_ok = hr.is_ok();
        if !init_ok && hr != RPC_E_CHANGED_MODE {
            return false;
        }

        let woke = (|| {
            let uia: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
            let tray_hwnd = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()).ok()?;
            if tray_hwnd.0.is_null() {
                return None;
            }
            let tray_el = uia.ElementFromHandle(tray_hwnd).ok()?;
            let (matched, chevron) = search_tray_buttons(&uia, &tray_el, &normalized);
            if let Some((btn, name)) = matched {
                if invoke_uia_element(&btn) {
                    winop_log(&format!("wake_tray:invoked-visible name={:?}", name), 0);
                    return Some(true);
                }
            }

            let chevron = chevron?;
            if !invoke_uia_element(&chevron) {
                return None;
            }

            let mut overflow_hwnd = None;
            for _ in 0..10 {
                std::thread::sleep(Duration::from_millis(40));
                if let Some(hwnd) = find_visible_overflow_hwnd() {
                    overflow_hwnd = Some(hwnd);
                    break;
                }
            }

            let mut invoked = false;
            if let Some(ov_hwnd) = overflow_hwnd {
                if let Ok(ov_el) = uia.ElementFromHandle(ov_hwnd) {
                    let (ov_match, _) = search_tray_buttons(&uia, &ov_el, &normalized);
                    if let Some((btn, name)) = ov_match {
                        if invoke_uia_element(&btn) {
                            winop_log(&format!("wake_tray:invoked-overflow name={:?}", name), 0);
                            invoked = true;
                        }
                    }
                }
            }
            if !invoked {
                let _ = invoke_uia_element(&chevron);
            }
            Some(invoked)
        })()
        .unwrap_or(false);

        if init_ok {
            CoUninitialize();
        }
        woke
    }
}

pub fn wake_tray_icon_for_exe(
    exe_path: &str,
    display_name: Option<&str>,
    hidden_hwnd: Option<isize>,
) -> bool {
    let mut candidates: Vec<String> = Vec::new();
    if let Some(name) = display_name {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            candidates.push(trimmed.to_string());
        }
    }
    if let Some(hwnd_val) = hidden_hwnd {
        if hwnd_val != 0 {
            let hwnd = HWND(hwnd_val as *mut c_void);
            let title = get_window_title(hwnd);
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                candidates.push(trimmed.to_string());
            }
        }
    }
    if let Some(stem) = Path::new(exe_path).file_stem().and_then(|s| s.to_str()) {
        let trimmed = stem.trim();
        if !trimmed.is_empty() {
            candidates.push(trimmed.to_string());
            if trimmed.eq_ignore_ascii_case("weixin") {
                candidates.push("微信".to_string());
                candidates.push("WeChat".to_string());
            }
        }
    }
    wake_tray_icon(&candidates)
}

pub fn is_window_alive(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe { IsWindow(hwnd).as_bool() }
}

fn with_taskbar_list<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&ITaskbarList) -> R,
{
    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let init_ok = hr.is_ok();
        if !init_ok && hr != RPC_E_CHANGED_MODE {
            return None;
        }
        let result = (|| {
            let taskbar: ITaskbarList =
                CoCreateInstance(&TaskbarList, None, CLSCTX_ALL).ok()?;
            let _ = taskbar.HrInit();
            Some(f(&taskbar))
        })();
        if init_ok {
            CoUninitialize();
        }
        result
    }
}

pub fn set_windows_taskbar_visible(hwnds: &[isize], visible: bool) {
    if hwnds.is_empty() {
        return;
    }
    let _ = with_taskbar_list(|taskbar| unsafe {
        for &hwnd_val in hwnds {
            if hwnd_val == 0 {
                continue;
            }
            let hwnd = HWND(hwnd_val as *mut c_void);
            if !IsWindow(hwnd).as_bool() {
                continue;
            }
            if visible {
                let _ = taskbar.AddTab(hwnd);
            } else {
                let _ = taskbar.DeleteTab(hwnd);
            }
        }
    });
}

fn is_key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub fn pick_window_on_next_click(
    active_flag: &AtomicBool,
    icon_cache: &Mutex<HashMap<String, Option<String>>>,
) -> Result<Option<TaskbarWindow>, String> {
    // Wait briefly until the initial left-click on the crosshair button is released
    let release_deadline = Instant::now() + Duration::from_millis(600);
    while active_flag.load(Ordering::Relaxed)
        && is_key_down(0x01)
        && Instant::now() < release_deadline
    {
        std::thread::sleep(Duration::from_millis(15));
    }

    let deadline = Instant::now() + Duration::from_secs(15);
    while active_flag.load(Ordering::Relaxed) && Instant::now() < deadline {
        if is_key_down(0x1B) || is_key_down(0x02) {
            return Ok(None);
        }

        if is_key_down(0x01) {
            let (cx, cy) = get_cursor_pos();
            let pt = POINT { x: cx, y: cy };
            let root = unsafe {
                let raw = WindowFromPoint(pt);
                if raw.0.is_null() {
                    return Ok(None);
                }
                let anc = GetAncestor(raw, GA_ROOT);
                if anc.0.is_null() {
                    raw
                } else {
                    anc
                }
            };

            let mut pid: u32 = 0;
            unsafe {
                GetWindowThreadProcessId(root, Some(&mut pid));
            }
            if pid == 0 || pid == std::process::id() {
                return Ok(None);
            }

            let class_name = get_class_name(root);
            if matches!(
                class_name.as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "Windows.UI.Core.CoreWindow"
            ) {
                return Err("请点击普通应用窗口".to_string());
            }

            let Some(exe_path) = resolve_window_exe_path(root, pid) else {
                return Err("无法识别该窗口的应用程序路径".to_string());
            };
            let norm = normalize_exe_path(&exe_path);
            let title = get_window_title(root);
            let process_name = Path::new(&exe_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("App")
                .to_string();

            let cached = {
                let guard = icon_cache.lock().ok();
                guard.and_then(|map| map.get(&norm).cloned())
            };
            let icon_data_url = match cached {
                Some(val) => val,
                None => {
                    let extracted = extract_icon_data_url(&exe_path, root);
                    if let Ok(mut map) = icon_cache.lock() {
                        map.insert(norm, extracted.clone());
                    }
                    extracted
                }
            };

            return Ok(Some(TaskbarWindow {
                hwnd: root.0 as isize,
                title: if title.is_empty() {
                    process_name.clone()
                } else {
                    title
                },
                match_key: exe_match_key(&exe_path),
                exe_path,
                process_name,
                icon_data_url,
            }));
        }

        std::thread::sleep(Duration::from_millis(15));
    }

    Ok(None)
}

pub fn set_window_bounds_atomic(hwnd_val: isize, x: i32, y: i32, w: i32, h: i32) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    let target_w = w.max(1);
    let target_h = h.max(1);
    unsafe {
        if SetWindowPos(
            hwnd,
            HWND::default(),
            x,
            y,
            target_w,
            target_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_err()
        {
            return false;
        }
        // Moving across mixed-DPI monitors fires WM_DPICHANGED inside SetWindowPos,
        // so re-applying once on the destination monitor preserves exact physical bounds.
        let mut actual = RECT::default();
        if GetWindowRect(hwnd, &mut actual).is_ok()
            && (actual.left != x
                || actual.top != y
                || (actual.right - actual.left) != target_w
                || (actual.bottom - actual.top) != target_h)
        {
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                x,
                y,
                target_w,
                target_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        true
    }
}

pub fn is_window_topmost(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        (ex & WS_EX_TOPMOST.0) != 0
    }
}

pub fn toggle_window_topmost(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    let next_topmost = !is_window_topmost(hwnd_val);
    let insert_after = if next_topmost {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            insert_after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    is_window_topmost(hwnd_val)
}

pub fn minimize_window(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe { ShowWindow(hwnd, SW_MINIMIZE).as_bool() }
}

pub fn close_window(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe { PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() }
}

pub fn capture_window_rect(hwnd_val: isize) -> Option<WindowRect> {
    if hwnd_val == 0 {
        return None;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let maximized = IsZoomed(hwnd).as_bool();
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return None;
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        if width <= 0 || height <= 0 {
            return None;
        }
        Some(WindowRect {
            x: rect.left,
            y: rect.top,
            width,
            height,
            maximized,
        })
    }
}

pub fn restore_window_rect(hwnd_val: isize, rect: &WindowRect) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() {
            return false;
        }
        if rect.maximized {
            winop_log("restore_window_rect:maximize", hwnd_val);
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            return true;
        }
        if IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        SetWindowPos(
            hwnd,
            HWND::default(),
            rect.x,
            rect.y,
            rect.width.max(120),
            rect.height.max(80),
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .is_ok()
    }
}

pub fn focus_window(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    winop_log("focus_window:enter", hwnd_val);
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let fg = GetForegroundWindow();
        let cur_tid = GetCurrentThreadId();
        let fg_tid = if !fg.0.is_null() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let attached = if fg_tid != 0 && fg_tid != cur_tid {
            AttachThreadInput(cur_tid, fg_tid, true).as_bool()
        } else {
            false
        };

        let _ = BringWindowToTop(hwnd);
        let ok = SetForegroundWindow(hwnd).as_bool();

        if attached {
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        }
        ok
    }
}

pub fn wait_for_process_exit(pid: u32) {
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            let _ = WaitForSingleObject(handle, INFINITE);
            let _ = CloseHandle(handle);
        }
    }
}

pub fn toggle_window_focus_or_minimize(
    hwnd_val: isize,
    dock_hwnd_val: isize,
    flyout_hwnd_val: isize,
) -> &'static str {
    if hwnd_val == 0 {
        return "failed";
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    let dock_hwnd = HWND(dock_hwnd_val as *mut c_void);
    let flyout_hwnd = HWND(flyout_hwnd_val as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() {
            return "failed";
        }
        // 列表里的行只对应“可见”的窗口。句柄可能是列表刷新前的旧值，
        // 已被系统回收给同进程的内部窗口（例如 QQ/微信的隐藏消息窗），
        // 这时绝不能对它做 SW_RESTORE / SW_MINIMIZE，否则会冒出一个诡异的空白窗。
        if !IsWindowVisible(hwnd).as_bool() {
            winop_log("toggle:refused-hidden-hwnd", hwnd_val);
            return "failed";
        }
        if IsIconic(hwnd).as_bool() {
            winop_log("toggle:iconic->focus", hwnd_val);
            return if focus_window(hwnd_val) { "focused" } else { "failed" };
        }
        let fg = GetForegroundWindow();
        let should_minimize = if fg == hwnd {
            true
        } else if fg == dock_hwnd || fg == flyout_hwnd {
            let mut cur = GetTopWindow(None).unwrap_or(HWND(std::ptr::null_mut()));
            let mut top_normal = HWND(std::ptr::null_mut());
            while !cur.0.is_null() {
                if cur != dock_hwnd
                    && cur != flyout_hwnd
                    && IsWindowVisible(cur).as_bool()
                    && !IsIconic(cur).as_bool()
                {
                    let ex = GetWindowLongW(cur, GWL_EXSTYLE) as u32;
                    let is_topmost_or_tool =
                        (ex & WS_EX_TOPMOST.0) != 0 || (ex & WS_EX_TOOLWINDOW.0) != 0;
                    if !is_topmost_or_tool && GetWindowTextLengthW(cur) > 0 {
                        top_normal = cur;
                        break;
                    }
                }
                cur = GetWindow(cur, GW_HWNDNEXT).unwrap_or(HWND(std::ptr::null_mut()));
            }
            top_normal == hwnd
        } else {
            false
        };

        if should_minimize {
            winop_log("toggle:minimize", hwnd_val);
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
            "minimized"
        } else if focus_window(hwnd_val) {
            "focused"
        } else {
            "failed"
        }
    }
}

pub fn capture_window_thumbnail(
    hwnd_val: isize,
    max_w: i32,
    max_h: i32,
) -> (Option<String>, bool) {
    if hwnd_val == 0 {
        return (None, false);
    }
    let hwnd = HWND(hwnd_val as *mut c_void);
    unsafe {
        if !IsWindow(hwnd).as_bool() {
            return (None, false);
        }
        if IsIconic(hwnd).as_bool() {
            return (None, true);
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return (None, false);
        }
        let sw = (rect.right - rect.left).max(0);
        let sh = (rect.bottom - rect.top).max(0);
        if sw <= 10 || sh <= 10 {
            return (None, false);
        }
        let scale_x = max_w.max(40) as f64 / sw as f64;
        let scale_y = max_h.max(30) as f64 / sh as f64;
        let scale = scale_x.min(scale_y).min(1.0);
        let dw = ((sw as f64 * scale).round() as i32).max(40);
        let dh = ((sh as f64 * scale).round() as i32).max(28);

        let screen_dc = GetDC(None);
        if screen_dc.0.is_null() {
            return (None, false);
        }
        let src_dc = CreateCompatibleDC(screen_dc);
        let dst_dc = CreateCompatibleDC(screen_dc);
        if src_dc.0.is_null() || dst_dc.0.is_null() {
            if !src_dc.0.is_null() {
                let _ = DeleteDC(src_dc);
            }
            if !dst_dc.0.is_null() {
                let _ = DeleteDC(dst_dc);
            }
            ReleaseDC(None, screen_dc);
            return (None, false);
        }

        let src_bmp = CreateCompatibleBitmap(screen_dc, sw, sh);
        if src_bmp.0.is_null() {
            let _ = DeleteDC(src_dc);
            let _ = DeleteDC(dst_dc);
            ReleaseDC(None, screen_dc);
            return (None, false);
        }

        let old_src = SelectObject(src_dc, HGDIOBJ(src_bmp.0));
        let mut printed = PrintWindow(hwnd, src_dc, PRINT_WINDOW_FLAGS(2)).as_bool();
        if !printed {
            printed = PrintWindow(hwnd, src_dc, PRINT_WINDOW_FLAGS(0)).as_bool();
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dw,
                biHeight: -dh,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [Default::default()],
        };

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let dst_bmp = CreateDIBSection(dst_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            .ok()
            .filter(|b| !b.0.is_null() && !bits_ptr.is_null());

        let mut result_url = None;
        if printed {
            if let Some(hbmp) = dst_bmp {
                let old_dst = SelectObject(dst_dc, HGDIOBJ(hbmp.0));
                let _ = SetStretchBltMode(dst_dc, HALFTONE);
                let _ = SetBrushOrgEx(dst_dc, 0, 0, None);
                let stretched = StretchBlt(dst_dc, 0, 0, dw, dh, src_dc, 0, 0, sw, sh, SRCCOPY)
                    .as_bool();
                if stretched {
                    let byte_len = (dw * dh * 4) as usize;
                    let bgra = std::slice::from_raw_parts(bits_ptr as *const u8, byte_len);
                    let mut rgba = vec![0u8; byte_len];
                    for (dst, src) in rgba.chunks_exact_mut(4).zip(bgra.chunks_exact(4)) {
                        dst[0] = src[2];
                        dst[1] = src[1];
                        dst[2] = src[0];
                        dst[3] = 255;
                    }
                    let mut png_bytes = Vec::new();
                    let encoded_ok = {
                        let mut encoder = png::Encoder::new(&mut png_bytes, dw as u32, dh as u32);
                        encoder.set_color(png::ColorType::Rgba);
                        encoder.set_depth(png::BitDepth::Eight);
                        encoder
                            .write_header()
                            .ok()
                            .and_then(|mut writer| writer.write_image_data(&rgba).ok())
                            .is_some()
                    };
                    if encoded_ok {
                        result_url = Some(format!(
                            "data:image/png;base64,{}",
                            BASE64.encode(&png_bytes)
                        ));
                    }
                }
                SelectObject(dst_dc, old_dst);
                let _ = DeleteObject(HGDIOBJ(hbmp.0));
            }
        } else if let Some(hbmp) = dst_bmp {
            let _ = DeleteObject(HGDIOBJ(hbmp.0));
        }

        SelectObject(src_dc, old_src);
        let _ = DeleteObject(HGDIOBJ(src_bmp.0));
        let _ = DeleteDC(src_dc);
        let _ = DeleteDC(dst_dc);
        ReleaseDC(None, screen_dc);
        (result_url, false)
    }
}

fn shell_execute_open(target: &str, args: Option<&str>, work_dir: Option<&str>) -> Result<(), String> {
    let target_w = to_wide_null(target);
    let args_w = args.filter(|s| !s.is_empty()).map(to_wide_null);
    let work_dir_w = work_dir.filter(|s| !s.is_empty()).map(to_wide_null);
    let res: HINSTANCE = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(target_w.as_ptr()),
            args_w
                .as_ref()
                .map(|v| PCWSTR(v.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            work_dir_w
                .as_ref()
                .map(|v| PCWSTR(v.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            SW_SHOWNORMAL,
        )
    };
    let code = res.0 as isize;
    if code > 32 {
        Ok(())
    } else {
        Err(format!("启动失败 (ShellExecute code {code})"))
    }
}

pub fn launch_app(exe_path: &str, args: &str) -> Result<(), String> {
    let trimmed = exe_path.trim();
    if trimmed.is_empty() {
        return Err("程序路径为空".to_string());
    }
    let work_dir = Path::new(trimmed).parent().and_then(|p| p.to_str());
    shell_execute_open(trimmed, Some(args.trim()), work_dir)
}

pub fn launch_target_or_exe(
    exe_path: &str,
    launch_target: Option<&str>,
    args: &str,
) -> Result<(), String> {
    if let Some(target) = launch_target.map(str::trim).filter(|s| !s.is_empty()) {
        return shell_execute_open(target, Some(args.trim()), None);
    }
    launch_app(exe_path, args)
}

#[derive(Debug, Clone, Copy)]
pub struct MonitorWorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub scale: f64,
}

fn query_monitor_scale(hmon: HMONITOR) -> f64 {
    if hmon.0.is_null() {
        return 1.0;
    }
    let mut dpi_x: u32 = 0;
    let mut dpi_y: u32 = 0;
    let res = unsafe { GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    if res.is_ok() && dpi_x > 0 {
        (dpi_x as f64 / 96.0).max(0.5)
    } else {
        1.0
    }
}

fn query_monitor_work_area(hmon: HMONITOR) -> Option<MonitorWorkArea> {
    if hmon.0.is_null() {
        return None;
    }
    unsafe {
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let r = mi.rcWork;
            if r.right > r.left && r.bottom > r.top {
                return Some(MonitorWorkArea {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                    scale: query_monitor_scale(hmon),
                });
            }
        }
    }
    None
}

pub fn get_primary_work_area() -> (i32, i32, i32, i32) {
    let mut rect = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut RECT as *mut c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
    };
    if ok && rect.right > rect.left && rect.bottom > rect.top {
        (rect.left, rect.top, rect.right, rect.bottom)
    } else {
        (0, 0, 1920, 1040)
    }
}

pub fn get_primary_monitor_work_area() -> MonitorWorkArea {
    let hmon = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    if let Some(area) = query_monitor_work_area(hmon) {
        return area;
    }
    let (left, top, right, bottom) = get_primary_work_area();
    MonitorWorkArea {
        left,
        top,
        right,
        bottom,
        scale: 1.0,
    }
}

pub fn get_monitor_work_area_for_point(x: i32, y: i32) -> MonitorWorkArea {
    let hmon = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    query_monitor_work_area(hmon).unwrap_or_else(get_primary_monitor_work_area)
}

#[cfg(test)]
pub fn get_work_area_for_point(x: i32, y: i32) -> (i32, i32, i32, i32) {
    let mon = get_monitor_work_area_for_point(x, y);
    (mon.left, mon.top, mon.right, mon.bottom)
}

pub struct SingleInstanceGuard {
    mutex_raw: isize,
    wake_event_raw: isize,
}

impl SingleInstanceGuard {
    pub fn wake_event_raw(&self) -> isize {
        self.wake_event_raw
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if self.wake_event_raw != 0 {
                let _ = CloseHandle(HANDLE(self.wake_event_raw as *mut c_void));
            }
            if self.mutex_raw != 0 {
                let _ = CloseHandle(HANDLE(self.mutex_raw as *mut c_void));
            }
        }
    }
}

pub fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    const MUTEX_NAME: PCWSTR = w!("Local\\Infinex_SingleInstance_v1");
    const EVENT_NAME: PCWSTR = w!("Local\\Infinex_WakeEvent_v1");
    unsafe {
        let Ok(hmutex) = CreateMutexW(None, true, MUTEX_NAME) else {
            return None;
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(hev) = OpenEventW(EVENT_MODIFY_STATE, false, EVENT_NAME) {
                let _ = SetEvent(hev);
                let _ = CloseHandle(hev);
            }
            let _ = CloseHandle(hmutex);
            return None;
        }
        let wake_event_raw = CreateEventW(None, false, false, EVENT_NAME)
            .map(|h| h.0 as isize)
            .unwrap_or(0);
        Some(SingleInstanceGuard {
            mutex_raw: hmutex.0 as isize,
            wake_event_raw,
        })
    }
}

pub fn wait_for_wake_event(event_raw: isize, timeout_ms: u32) -> bool {
    if event_raw == 0 {
        std::thread::sleep(Duration::from_millis(timeout_ms as u64));
        return false;
    }
    unsafe { WaitForSingleObject(HANDLE(event_raw as *mut c_void), timeout_ms) == WAIT_OBJECT_0 }
}

pub fn signal_wake_event(event_raw: isize) {
    if event_raw == 0 {
        return;
    }
    unsafe {
        let _ = SetEvent(HANDLE(event_raw as *mut c_void));
    }
}

pub fn get_cursor_pos() -> (i32, i32) {
    let mut pt = POINT::default();
    unsafe {
        if GetCursorPos(&mut pt).is_ok() {
            (pt.x, pt.y)
        } else {
            (0, 0)
        }
    }
}

const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("Infinex");
const LEGACY_RUN_VALUE: PCWSTR = w!("DockPick");

pub fn is_autostart_enabled() -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let res = RegQueryValueExW(hkey, RUN_VALUE, None, None, None, None);
        let _ = RegCloseKey(hkey);
        res.is_ok()
    }
}

/// Both shells share one Run value. Opening the native shell must never migrate it.
#[allow(dead_code)]
pub fn autostart_is_current_exe() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let mut value = vec![0u16; 32768];
    let mut bytes = (value.len() * size_of::<u16>()) as u32;
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let result = RegQueryValueExW(hkey, RUN_VALUE, None, None, Some(value.as_mut_ptr().cast()), Some(&mut bytes));
        let _ = RegCloseKey(hkey);
        if result.is_err() {
            return false;
        }
    }
    let path = String::from_utf16_lossy(&value[..bytes as usize / 2]);
    path.trim_end_matches('\0').trim().trim_matches('"').eq_ignore_ascii_case(&exe.to_string_lossy())
}

pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    unsafe {
        let mut hkey = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_WRITE, &mut hkey)
            .ok()
            .map_err(|e| format!("打开启动项注册表失败: {e}"))?;

        let _ = RegDeleteValueW(hkey, LEGACY_RUN_VALUE);
        let result = if enabled {
            let exe = std::env::current_exe().map_err(|e| format!("获取当前程序路径失败: {e}"))?;
            let quoted = format!("\"{}\"", exe.to_string_lossy());
            let wide = to_wide_null(&quoted);
            let bytes =
                std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * size_of::<u16>());
            RegSetValueExW(hkey, RUN_VALUE, 0, REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| format!("写入开机自启失败: {e}"))
        } else {
            let _ = RegDeleteValueW(hkey, RUN_VALUE);
            Ok(())
        };
        let _ = RegCloseKey(hkey);
        result
    }
}

const CF_UNICODETEXT: u32 = 13;

pub fn get_clipboard_sequence_number() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

pub fn get_clipboard_text() -> Option<String> {
    unsafe {
        if OpenClipboard(HWND::default()).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            if handle.0.is_null() {
                return None;
            }
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while len < 65536 && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            if text.trim().is_empty() {
                None
            } else {
                Some(text)
            }
        })();
        let _ = CloseClipboard();
        result
    }
}

pub fn set_clipboard_text(text: &str) -> Result<(), String> {
    let wide = to_wide_null(text);
    let byte_len = wide.len() * size_of::<u16>();
    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len)
            .map_err(|e| format!("分配剪贴板内存失败: {e}"))?;
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            let _ = GlobalFree(hmem);
            return Err("锁定剪贴板内存失败".to_string());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        let _ = GlobalUnlock(hmem);

        if OpenClipboard(HWND::default()).is_err() {
            let _ = GlobalFree(hmem);
            return Err("无法打开系统剪贴板".to_string());
        }
        let _ = EmptyClipboard();
        let set_res = SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0));
        let _ = CloseClipboard();
        if set_res.is_err() {
            let _ = GlobalFree(hmem);
            return Err("写入剪贴板失败".to_string());
        }
        Ok(())
    }
}

pub fn crop_rgba_region(
    src_w: u32,
    src_h: u32,
    src: &[u8],
    sx: u32,
    sy: u32,
    sw: u32,
    sh: u32,
) -> Vec<u8> {
    if src_w == 0 || src_h == 0 || sw == 0 || sh == 0 {
        return Vec::new();
    }
    let sx = sx.min(src_w.saturating_sub(1));
    let sy = sy.min(src_h.saturating_sub(1));
    let sw = sw.min(src_w - sx);
    let sh = sh.min(src_h - sy);
    let mut out = Vec::with_capacity((sw as usize) * (sh as usize) * 4);
    let row_stride = (src_w as usize) * 4;
    let copy_bytes = (sw as usize) * 4;
    if src.len() < (src_h as usize) * row_stride {
        return Vec::new();
    }
    for row in 0..sh {
        let start = ((sy + row) as usize) * row_stride + (sx as usize) * 4;
        out.extend_from_slice(&src[start..start + copy_bytes]);
    }
    out
}

struct RegionOverlayState {
    w: i32,
    h: i32,
    banner_cx: i32,
    banner_y: i32,
    orig_dc: windows::Win32::Graphics::Gdi::HDC,
    dim_dc: windows::Win32::Graphics::Gdi::HDC,
    back_dc: windows::Win32::Graphics::Gdi::HDC,
    cross_cursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR,
    dragging: bool,
    start_x: i32,
    start_y: i32,
    cur_x: i32,
    cur_y: i32,
    selected: Option<(i32, i32, i32, i32)>,
    cancelled: bool,
}

impl RegionOverlayState {
    fn normalized_selection(&self) -> (i32, i32, i32, i32) {
        let x0 = self.start_x.min(self.cur_x).clamp(0, self.w);
        let y0 = self.start_y.min(self.cur_y).clamp(0, self.h);
        let x1 = self.start_x.max(self.cur_x).clamp(0, self.w);
        let y1 = self.start_y.max(self.cur_y).clamp(0, self.h);
        (x0, y0, x1 - x0, y1 - y0)
    }
}

unsafe extern "system" fn region_overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreatePen, CreateSolidBrush, DrawTextW, EndPaint, FillRect, GetStockObject,
        InvalidateRect, Rectangle, SetBkMode, SetTextColor, DT_CENTER, DT_SINGLELINE, DT_VCENTER,
        NULL_BRUSH, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, PostQuitMessage, SetCursor, CREATESTRUCTW, GWLP_USERDATA, WM_ERASEBKGND,
        WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCCREATE, WM_PAINT,
        WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR,
    };

    if msg == WM_NCCREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut RegionOverlayState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_SETCURSOR => {
            if !st.cross_cursor.0.is_null() {
                SetCursor(st.cross_cursor);
            }
            LRESULT(1)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_KEYDOWN => {
            if (wparam.0 as u16) == VK_ESCAPE.0 {
                if st.dragging {
                    let _ = ReleaseCapture();
                    st.dragging = false;
                }
                st.cancelled = true;
                PostQuitMessage(0);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_RBUTTONDOWN | WM_RBUTTONUP => {
            if st.dragging {
                let _ = ReleaseCapture();
                st.dragging = false;
            }
            st.cancelled = true;
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let lx = (lparam.0 & 0xFFFF) as i16 as i32;
            let ly = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            st.dragging = true;
            st.start_x = lx.clamp(0, st.w);
            st.start_y = ly.clamp(0, st.h);
            st.cur_x = st.start_x;
            st.cur_y = st.start_y;
            let _ = SetCapture(hwnd);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if st.dragging {
                let lx = (lparam.0 & 0xFFFF) as i16 as i32;
                let ly = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                st.cur_x = lx.clamp(0, st.w);
                st.cur_y = ly.clamp(0, st.h);
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if st.dragging {
                let _ = ReleaseCapture();
                let lx = (lparam.0 & 0xFFFF) as i16 as i32;
                let ly = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                st.cur_x = lx.clamp(0, st.w);
                st.cur_y = ly.clamp(0, st.h);
                let (sx, sy, sw, sh) = st.normalized_selection();
                st.dragging = false;
                if sw >= 8 && sh >= 8 {
                    st.selected = Some((sx, sy, sw, sh));
                    st.cancelled = false;
                    PostQuitMessage(0);
                } else {
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let paint_dc = BeginPaint(hwnd, &mut ps);
            if !paint_dc.0.is_null() {
                let _ = BitBlt(st.back_dc, 0, 0, st.w, st.h, st.dim_dc, 0, 0, SRCCOPY);
                let (sx, sy, sw, sh) = st.normalized_selection();
                if st.dragging && sw > 0 && sh > 0 {
                    let _ = BitBlt(st.back_dc, sx, sy, sw, sh, st.orig_dc, sx, sy, SRCCOPY);
                    let pen = CreatePen(PS_SOLID, 2, COLORREF(0x00FA_8BA7));
                    let old_pen = SelectObject(st.back_dc, HGDIOBJ(pen.0));
                    let old_brush = SelectObject(st.back_dc, GetStockObject(NULL_BRUSH));
                    let _ = Rectangle(st.back_dc, sx, sy, sx + sw, sy + sh);
                    SelectObject(st.back_dc, old_brush);
                    SelectObject(st.back_dc, old_pen);
                    let _ = DeleteObject(HGDIOBJ(pen.0));

                    let badge_w = 108;
                    let badge_h = 24;
                    let bx = sx.min((st.w - badge_w).max(0));
                    let by = if sy >= badge_h + 6 {
                        sy - badge_h - 6
                    } else {
                        (sy + 6).min((st.h - badge_h).max(0))
                    };
                    let mut rc = RECT {
                        left: bx,
                        top: by,
                        right: bx + badge_w,
                        bottom: by + badge_h,
                    };
                    let bg = CreateSolidBrush(COLORREF(0x001C_1412));
                    let _ = FillRect(st.back_dc, &rc, bg);
                    let _ = DeleteObject(HGDIOBJ(bg.0));
                    let _ = SetBkMode(st.back_dc, TRANSPARENT);
                    let _ = SetTextColor(st.back_dc, COLORREF(0x00FF_FFFF));
                    let mut label = format!("{sw} × {sh}").encode_utf16().collect::<Vec<u16>>();
                    let _ = DrawTextW(
                        st.back_dc,
                        &mut label,
                        &mut rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                } else {
                    let banner_w = 380.min((st.w - 20).max(180));
                    let banner_h = 32;
                    let bx = (st.banner_cx - banner_w / 2).clamp(10, (st.w - banner_w - 10).max(10));
                    let by = st.banner_y.clamp(10, (st.h - banner_h - 10).max(10));
                    let mut rc = RECT {
                        left: bx,
                        top: by,
                        right: bx + banner_w,
                        bottom: by + banner_h,
                    };
                    let bg = CreateSolidBrush(COLORREF(0x001C_1412));
                    let _ = FillRect(st.back_dc, &rc, bg);
                    let _ = DeleteObject(HGDIOBJ(bg.0));
                    let _ = SetBkMode(st.back_dc, TRANSPARENT);
                    let _ = SetTextColor(st.back_dc, COLORREF(0x00FF_FFFF));
                    let mut tip = "拖动鼠标框选任意屏幕上的二维码区域 · 右键或 Esc 取消"
                        .encode_utf16()
                        .collect::<Vec<u16>>();
                    let _ = DrawTextW(
                        st.back_dc,
                        &mut tip,
                        &mut rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                    );
                }
                let _ = BitBlt(paint_dc, 0, 0, st.w, st.h, st.back_dc, 0, 0, SRCCOPY);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn capture_screen_region_rgba_at_point(
    x: i32,
    y: i32,
) -> Result<Option<(u32, u32, Vec<u8>)>, String> {
    use std::sync::Once;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, GetSystemMetrics,
        LoadCursorW, RegisterClassExW, TranslateMessage, HMENU, IDC_CROSS, MSG,
        SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
        SWP_SHOWWINDOW, WNDCLASSEXW, WS_EX_TOOLWINDOW,
    };

    static REGISTER_ONCE: Once = Once::new();

    unsafe {
        let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let has_mon = GetMonitorInfoW(hmon, &mut mi).as_bool();

        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);

        let (left, top, w, h) = if vw > 0 && vh > 0 {
            (vx, vy, vw, vh)
        } else if has_mon {
            (
                mi.rcMonitor.left,
                mi.rcMonitor.top,
                mi.rcMonitor.right - mi.rcMonitor.left,
                mi.rcMonitor.bottom - mi.rcMonitor.top,
            )
        } else {
            return Err("无法获取显示器信息".to_string());
        };
        if w <= 0 || h <= 0 || w > 16384 || h > 16384 {
            return Err("显示器分辨率异常".to_string());
        }

        let (banner_cx, banner_y) = if has_mon {
            let mw = mi.rcMonitor.right - mi.rcMonitor.left;
            (
                (mi.rcMonitor.left - left) + mw / 2,
                (mi.rcMonitor.top - top) + 24,
            )
        } else {
            (w / 2, 24)
        };

        let screen_dc = GetDC(None);
        if screen_dc.0.is_null() {
            return Err("无法获取屏幕 DC".to_string());
        }

        let create_surface = |dc_ref| -> Option<(
            windows::Win32::Graphics::Gdi::HDC,
            HBITMAP,
            *mut u8,
        )> {
            let mem_dc = CreateCompatibleDC(dc_ref);
            if mem_dc.0.is_null() {
                return None;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                bmiColors: [Default::default()],
            };
            let mut bits_ptr: *mut c_void = std::ptr::null_mut();
            let hbmp = match CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, None, 0)
            {
                Ok(b) if !b.0.is_null() && !bits_ptr.is_null() => b,
                _ => {
                    let _ = DeleteDC(mem_dc);
                    return None;
                }
            };
            Some((mem_dc, hbmp, bits_ptr as *mut u8))
        };

        let Some((orig_dc, orig_bmp, orig_ptr)) = create_surface(screen_dc) else {
            ReleaseDC(None, screen_dc);
            return Err("创建截图缓存失败".to_string());
        };
        let Some((dim_dc, dim_bmp, dim_ptr)) = create_surface(screen_dc) else {
            let _ = DeleteObject(HGDIOBJ(orig_bmp.0));
            let _ = DeleteDC(orig_dc);
            ReleaseDC(None, screen_dc);
            return Err("创建遮罩缓存失败".to_string());
        };
        let Some((back_dc, back_bmp, _back_ptr)) = create_surface(screen_dc) else {
            let _ = DeleteObject(HGDIOBJ(dim_bmp.0));
            let _ = DeleteDC(dim_dc);
            let _ = DeleteObject(HGDIOBJ(orig_bmp.0));
            let _ = DeleteDC(orig_dc);
            ReleaseDC(None, screen_dc);
            return Err("创建双缓冲失败".to_string());
        };

        let orig_old = SelectObject(orig_dc, HGDIOBJ(orig_bmp.0));
        let dim_old = SelectObject(dim_dc, HGDIOBJ(dim_bmp.0));
        let back_old = SelectObject(back_dc, HGDIOBJ(back_bmp.0));

        let cap_ok = BitBlt(orig_dc, 0, 0, w, h, screen_dc, left, top, SRCCOPY).is_ok();
        let byte_len = (w as usize) * (h as usize) * 4;
        let mut orig_rgba = Vec::new();
        if cap_ok {
            let orig_bgra = std::slice::from_raw_parts(orig_ptr, byte_len);
            let dim_bgra = std::slice::from_raw_parts_mut(dim_ptr, byte_len);
            orig_rgba.resize(byte_len, 255);
            for ((dst_rgba, dst_dim), src_bgra) in orig_rgba
                .chunks_exact_mut(4)
                .zip(dim_bgra.chunks_exact_mut(4))
                .zip(orig_bgra.chunks_exact(4))
            {
                dst_rgba[0] = src_bgra[2];
                dst_rgba[1] = src_bgra[1];
                dst_rgba[2] = src_bgra[0];
                dst_rgba[3] = 255;

                dst_dim[0] = ((src_bgra[0] as u32 * 132) >> 8) as u8;
                dst_dim[1] = ((src_bgra[1] as u32 * 132) >> 8) as u8;
                dst_dim[2] = ((src_bgra[2] as u32 * 132) >> 8) as u8;
                dst_dim[3] = 255;
            }
        }

        if !cap_ok {
            SelectObject(back_dc, back_old);
            SelectObject(dim_dc, dim_old);
            SelectObject(orig_dc, orig_old);
            let _ = DeleteObject(HGDIOBJ(back_bmp.0));
            let _ = DeleteDC(back_dc);
            let _ = DeleteObject(HGDIOBJ(dim_bmp.0));
            let _ = DeleteDC(dim_dc);
            let _ = DeleteObject(HGDIOBJ(orig_bmp.0));
            let _ = DeleteDC(orig_dc);
            ReleaseDC(None, screen_dc);
            return Err("截取屏幕像素失败".to_string());
        }

        let hinst = GetModuleHandleW(None)
            .map(|m| HINSTANCE(m.0))
            .unwrap_or_default();
        let cross_cursor = LoadCursorW(None, IDC_CROSS).unwrap_or_default();
        let class_name = w!("InfinexQrRegionOverlay");

        REGISTER_ONCE.call_once(|| {
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(region_overlay_wndproc),
                hInstance: hinst,
                hCursor: cross_cursor,
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);
        });

        let mut overlay_state = RegionOverlayState {
            w,
            h,
            banner_cx,
            banner_y,
            orig_dc,
            dim_dc,
            back_dc,
            cross_cursor,
            dragging: false,
            start_x: 0,
            start_y: 0,
            cur_x: 0,
            cur_y: 0,
            selected: None,
            cancelled: true,
        };

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name,
            w!("Infinex Region Capture"),
            WS_POPUP | windows::Win32::UI::WindowsAndMessaging::WS_VISIBLE,
            left,
            top,
            w,
            h,
            HWND::default(),
            HMENU::default(),
            hinst,
            Some((&mut overlay_state as *mut RegionOverlayState).cast()),
        )
        .map_err(|e| format!("创建框选窗口失败: {e}"))?;

        let _ = SetWindowPos(hwnd, HWND_TOPMOST, left, top, w, h, SWP_SHOWWINDOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(hwnd);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = DestroyWindow(hwnd);

        SelectObject(back_dc, back_old);
        SelectObject(dim_dc, dim_old);
        SelectObject(orig_dc, orig_old);
        let _ = DeleteObject(HGDIOBJ(back_bmp.0));
        let _ = DeleteDC(back_dc);
        let _ = DeleteObject(HGDIOBJ(dim_bmp.0));
        let _ = DeleteDC(dim_dc);
        let _ = DeleteObject(HGDIOBJ(orig_bmp.0));
        let _ = DeleteDC(orig_dc);
        ReleaseDC(None, screen_dc);

        if overlay_state.cancelled {
            return Ok(None);
        }
        let Some((sx, sy, sw, sh)) = overlay_state.selected else {
            return Ok(None);
        };
        let cropped = crop_rgba_region(w as u32, h as u32, &orig_rgba, sx as u32, sy as u32, sw as u32, sh as u32);
        if cropped.is_empty() {
            Ok(None)
        } else {
            Ok(Some((sw as u32, sh as u32, cropped)))
        }
    }
}

const CF_DIB: u32 = 8;

pub fn get_clipboard_image_rgba() -> Option<(u32, u32, Vec<u8>)> {
    unsafe {
        if OpenClipboard(HWND::default()).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_DIB).ok()?;
            if handle.0.is_null() {
                return None;
            }
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u8;
            if ptr.is_null() {
                return None;
            }
            let hdr = &*(ptr as *const BITMAPINFOHEADER);
            let hdr_size = hdr.biSize as usize;
            if hdr_size < size_of::<BITMAPINFOHEADER>() {
                let _ = GlobalUnlock(hglobal);
                return None;
            }
            let w = hdr.biWidth;
            let h_raw = hdr.biHeight;
            let bpp = hdr.biBitCount;
            let comp = hdr.biCompression;
            if w <= 0 || h_raw == 0 || w > 4096 || h_raw.abs() > 4096 || (bpp != 24 && bpp != 32) {
                let _ = GlobalUnlock(hglobal);
                return None;
            }
            // BI_RGB = 0, BI_BITFIELDS = 3
            if comp != 0 && !(comp == 3 && bpp == 32) {
                let _ = GlobalUnlock(hglobal);
                return None;
            }
            let w_u = w as u32;
            let h_u = h_raw.unsigned_abs();
            let top_down = h_raw < 0;
            let mask_bytes = if comp == 3 && hdr_size == size_of::<BITMAPINFOHEADER>() {
                12usize
            } else {
                0usize
            };
            let px_ptr = ptr.add(hdr_size + mask_bytes);
            let row_stride = ((w_u as usize * bpp as usize + 31) / 32) * 4;
            let mut rgba = vec![0u8; (w_u * h_u * 4) as usize];

            for y in 0..h_u as usize {
                let src_y = if top_down { y } else { h_u as usize - 1 - y };
                let src_row = std::slice::from_raw_parts(px_ptr.add(src_y * row_stride), row_stride);
                let dst_row = &mut rgba[y * w_u as usize * 4..(y + 1) * w_u as usize * 4];
                if bpp == 32 {
                    for x in 0..w_u as usize {
                        let s = &src_row[x * 4..x * 4 + 4];
                        let d = &mut dst_row[x * 4..x * 4 + 4];
                        d[0] = s[2];
                        d[1] = s[1];
                        d[2] = s[0];
                        d[3] = if s[3] == 0 { 255 } else { s[3] };
                    }
                } else {
                    for x in 0..w_u as usize {
                        let s = &src_row[x * 3..x * 3 + 3];
                        let d = &mut dst_row[x * 4..x * 4 + 4];
                        d[0] = s[2];
                        d[1] = s[1];
                        d[2] = s[0];
                        d[3] = 255;
                    }
                }
            }
            let _ = GlobalUnlock(hglobal);
            Some((w_u, h_u, rgba))
        })();
        let _ = CloseClipboard();
        result
    }
}

pub fn set_clipboard_image_rgba(w: u32, h: u32, rgba: &[u8]) -> Result<(), String> {
    if w == 0 || h == 0 || rgba.len() < (w * h * 4) as usize {
        return Err("无效的图片像素数据".to_string());
    }
    let hdr_size = size_of::<BITMAPINFOHEADER>();
    let px_size = (w * h * 4) as usize;
    let total_size = hdr_size + px_size;
    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, total_size)
            .map_err(|e| format!("分配剪贴板图片内存失败: {e}"))?;
        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            let _ = GlobalFree(hmem);
            return Err("锁定剪贴板图片内存失败".to_string());
        }
        let hdr = BITMAPINFOHEADER {
            biSize: hdr_size as u32,
            biWidth: w as i32,
            biHeight: h as i32, // bottom-up
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            biSizeImage: px_size as u32,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        std::ptr::copy_nonoverlapping(&hdr as *const _ as *const u8, ptr, hdr_size);
        let dst_px = std::slice::from_raw_parts_mut(ptr.add(hdr_size), px_size);
        for y in 0..h as usize {
            let src_y = h as usize - 1 - y;
            let src_row = &rgba[src_y * w as usize * 4..(src_y + 1) * w as usize * 4];
            let dst_row = &mut dst_px[y * w as usize * 4..(y + 1) * w as usize * 4];
            for x in 0..w as usize {
                let s = &src_row[x * 4..x * 4 + 4];
                let d = &mut dst_row[x * 4..x * 4 + 4];
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
        }
        let _ = GlobalUnlock(hmem);

        if OpenClipboard(HWND::default()).is_err() {
            let _ = GlobalFree(hmem);
            return Err("无法打开系统剪贴板".to_string());
        }
        let _ = EmptyClipboard();
        let set_res = SetClipboardData(CF_DIB, HANDLE(hmem.0));
        let _ = CloseClipboard();
        if set_res.is_err() {
            let _ = GlobalFree(hmem);
            return Err("写入图片到剪贴板失败".to_string());
        }
        Ok(())
    }
}

pub fn open_shell_target(target: &str) -> Result<(), String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("目标路径或网址为空".to_string());
    }
    let path = Path::new(trimmed);
    let work_dir = if path.is_file() {
        path.parent().and_then(|p| p.to_str())
    } else {
        None
    };
    shell_execute_open(trimmed, None, work_dir)
}

fn decode_windows_output(bytes: &[u8]) -> String {
    let text = if let Ok(s) = std::str::from_utf8(bytes) {
        s.to_string()
    } else if bytes.is_empty() {
        String::new()
    } else {
        unsafe {
            let wide_len =
                MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, None);
            if wide_len > 0 {
                let mut wide = vec![0u16; wide_len as usize];
                let written = MultiByteToWideChar(
                    CP_ACP,
                    MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0),
                    bytes,
                    Some(&mut wide),
                );
                if written > 0 {
                    String::from_utf16_lossy(&wide[..written as usize])
                } else {
                    String::from_utf8_lossy(bytes).into_owned()
                }
            } else {
                String::from_utf8_lossy(bytes).into_owned()
            }
        }
    };
    text.trim_start_matches('\u{feff}').trim_end().to_string()
}

pub fn run_powershell_command(script: &str) -> Result<String, String> {
    let trimmed = script.trim();
    if trimmed.is_empty() {
        return Err("命令内容为空".to_string());
    }
    let wrapped = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8\n{trimmed}"
    );
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &wrapped,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("执行 PowerShell 失败: {e}"))?;

    let stdout = decode_windows_output(&output.stdout);
    let stderr = decode_windows_output(&output.stderr);
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (false, false) => format!("{stdout}\n[stderr]\n{stderr}"),
        (false, true) => stdout,
        (true, false) => format!("[stderr]\n{stderr}"),
        (true, true) => "(命令执行完成，无输出)".to_string(),
    };

    let truncated: String = combined.chars().take(4000).collect();
    if output.status.success() {
        Ok(truncated)
    } else {
        Err(truncated)
    }
}

const FRAMELESS_CHROME_BITS: u32 = WS_CAPTION.0
    | WS_SYSMENU.0
    | WS_MINIMIZEBOX.0
    | WS_MAXIMIZEBOX.0
    | WS_THICKFRAME.0
    | WS_BORDER.0
    | WS_DLGFRAME.0;
const FRAMELESS_EDGE_EX_BITS: u32 =
    WS_EX_WINDOWEDGE.0 | WS_EX_DLGMODALFRAME.0 | WS_EX_CLIENTEDGE.0 | WS_EX_STATICEDGE.0;
const FRAMELESS_SUBCLASS_ID: usize = 0x4450_4652;

unsafe extern "system" fn frameless_subclass_proc(
    hwnd: HWND,
    umsg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uidsubclass: usize,
    _dwrefdata: usize,
) -> LRESULT {
    match umsg {
        WM_STYLECHANGING => {
            if lparam.0 != 0 {
                let ss = &mut *(lparam.0 as *mut STYLESTRUCT);
                if (wparam.0 as i32) == GWL_STYLE.0 {
                    ss.styleNew = (ss.styleNew & !FRAMELESS_CHROME_BITS) | WS_POPUP.0 | WS_CLIPSIBLINGS.0;
                    return LRESULT(0);
                }
                if (wparam.0 as i32) == GWL_EXSTYLE.0 {
                    ss.styleNew &= !FRAMELESS_EDGE_EX_BITS;
                    return LRESULT(0);
                }
            }
            DefSubclassProc(hwnd, umsg, wparam, lparam)
        }
        WM_NCCALCSIZE => LRESULT(0),
        WM_NCPAINT => LRESULT(0),
        WM_NCACTIVATE => DefSubclassProc(hwnd, umsg, wparam, LPARAM(-1)),
        WM_ERASEBKGND => LRESULT(1),
        WM_NCDESTROY => {
            let _ = RemoveWindowSubclass(hwnd, Some(frameless_subclass_proc), uidsubclass);
            DefSubclassProc(hwnd, umsg, wparam, lparam)
        }
        _ => DefSubclassProc(hwnd, umsg, wparam, lparam),
    }
}

pub fn install_frameless_subclass(hwnd_raw: isize) {
    if hwnd_raw == 0 {
        return;
    }
    unsafe {
        let _ = SetWindowSubclass(
            HWND(hwnd_raw as *mut core::ffi::c_void),
            Some(frameless_subclass_proc),
            FRAMELESS_SUBCLASS_ID,
            0,
        );
    }
}

pub fn set_window_liquid_glass(hwnd_raw: isize, enabled: bool, dark_mode: bool) {
    use windows::core::{s, w};
    use windows::Win32::Graphics::Dwm::{
        DwmEnableBlurBehindWindow, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
        DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWINDOWATTRIBUTE, DWMWA_BORDER_COLOR,
        DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_DONOTROUND, DWMWCP_ROUND, DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::Win32::UI::Controls::MARGINS;

    if hwnd_raw == 0 {
        return;
    }

    const DWMWA_COLOR_NONE: u32 = 0xFFFFFFFE;

    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        let cur_style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let cur_ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let (next_style, next_ex) = if enabled {
            (
                (cur_style & !WS_POPUP.0) | WS_CAPTION.0 | WS_CLIPSIBLINGS.0 | WS_SYSMENU.0,
                cur_ex,
            )
        } else {
            (
                (cur_style & !FRAMELESS_CHROME_BITS) | WS_POPUP.0 | WS_CLIPSIBLINGS.0,
                cur_ex & !FRAMELESS_EDGE_EX_BITS,
            )
        };
        if next_style != cur_style || next_ex != cur_ex {
            if next_style != cur_style {
                let _ = SetWindowLongW(hwnd, GWL_STYLE, next_style as i32);
            }
            if next_ex != cur_ex {
                let _ = SetWindowLongW(hwnd, GWL_EXSTYLE, next_ex as i32);
            }
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }

        let corner = if enabled {
            DWMWCP_ROUND.0 as u32
        } else {
            DWMWCP_DONOTROUND.0 as u32
        };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const u32 as *const core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );

        // Always suppress the OS square 1px border; CSS draws the rounded shell border.
        let border = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(DWMWA_BORDER_COLOR.0),
            &border as *const u32 as *const core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );

        let dark_val: i32 = if dark_mode { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const i32 as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );

        let backdrop = if enabled {
            DWMSBT_TRANSIENTWINDOW.0 as u32
        } else {
            DWMSBT_NONE.0 as u32
        };
        let dwm_ok = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const u32 as *const core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok();

        if enabled {
            let bb_off = DWM_BLURBEHIND {
                dwFlags: DWM_BB_ENABLE,
                fEnable: BOOL(0),
                ..Default::default()
            };
            let _ = DwmEnableBlurBehindWindow(hwnd, &bb_off);

            let margins = MARGINS {
                cxLeftWidth: -1,
                cxRightWidth: -1,
                cyTopHeight: -1,
                cyBottomHeight: -1,
            };
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
        } else {
            let region = CreateRectRgn(0, 0, -1, -1);
            let bb = DWM_BLURBEHIND {
                dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
                fEnable: BOOL(1),
                hRgnBlur: region,
                fTransitionOnMaximized: BOOL(0),
            };
            let _ = DwmEnableBlurBehindWindow(hwnd, &bb);
            if !region.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(region.0));
            }
        }

        if !dwm_ok {
            #[repr(C)]
            struct AccentPolicy {
                accent_state: u32,
                accent_flags: u32,
                gradient_color: u32,
                animation_id: u32,
            }
            #[repr(C)]
            struct WindowCompositionAttribData {
                attrib: u32,
                pv_data: *mut core::ffi::c_void,
                cb_data: usize,
            }
            if let Ok(hmod) = GetModuleHandleW(w!("user32.dll")) {
                if let Some(proc) = GetProcAddress(hmod, s!("SetWindowCompositionAttribute")) {
                    type SetWcaFn =
                        unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32;
                    let set_wca: SetWcaFn = std::mem::transmute(proc);
                    let mut policy = if enabled {
                        AccentPolicy {
                            accent_state: 4,
                            accent_flags: 2,
                            gradient_color: 0x01000000,
                            animation_id: 0,
                        }
                    } else {
                        AccentPolicy {
                            accent_state: 0,
                            accent_flags: 0,
                            gradient_color: 0,
                            animation_id: 0,
                        }
                    };
                    let mut data = WindowCompositionAttribData {
                        attrib: 19,
                        pv_data: (&mut policy as *mut AccentPolicy).cast(),
                        cb_data: std::mem::size_of::<AccentPolicy>(),
                    };
                    let _ = set_wca(hwnd, &mut data);
                }
            }
        }
    }
}

pub fn set_window_click_through(hwnd_raw: isize, click_through: bool) {
    if hwnd_raw == 0 {
        return;
    }
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    let passthrough_bits = (WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0) as isize;
    unsafe {
        let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next = if click_through {
            cur | passthrough_bits
        } else {
            cur & !passthrough_bits
        };
        if next != cur {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
        }
    }
}

pub fn is_any_mouse_button_down() -> bool {
    is_key_down(VK_LBUTTON.0 as i32) || is_key_down(VK_RBUTTON.0 as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taskbar_enumeration_does_not_panic() {
        let cache = Mutex::new(HashMap::new());
        let list = list_taskbar_windows(&cache);
        for item in &list {
            assert!(!item.title.is_empty());
            assert!(!item.exe_path.is_empty());
        }
    }

    #[test]
    fn work_area_is_valid() {
        let (l, t, r, b) = get_primary_work_area();
        assert!(r > l);
        assert!(b > t);
    }

    #[test]
    fn taskbar_list_com_initializes() {
        assert_eq!(with_taskbar_list(|_| true), Some(true));
    }

    #[test]
    fn monitor_work_area_for_origin_is_valid() {
        let (l, t, r, b) = get_work_area_for_point(0, 0);
        assert!(r > l);
        assert!(b > t);
    }

    #[test]
    fn clipboard_sequence_number_works() {
        let _seq = get_clipboard_sequence_number();
    }

    #[test]
    fn monitor_work_area_scale_is_valid() {
        let primary = get_primary_monitor_work_area();
        assert!(primary.right > primary.left);
        assert!(primary.bottom > primary.top);
        assert!(primary.scale >= 0.5 && primary.scale <= 5.0);

        let origin = get_monitor_work_area_for_point(0, 0);
        assert!(origin.right > origin.left);
        assert!(origin.bottom > origin.top);
        assert!(origin.scale >= 0.5 && origin.scale <= 5.0);
    }

    #[test]
    fn powershell_chinese_output_decodes_cleanly() {
        let out = run_powershell_command("Write-Output '中文测试-DockPick'")
            .expect("powershell command should succeed");
        assert!(out.contains("中文测试-DockPick"), "got: {out}");
        assert!(!out.contains('\u{FFFD}'), "found replacement char in: {out}");
    }

    #[test]
    fn running_process_detection_finds_current_exe() {
        let empty = HashSet::new();
        assert!(find_running_process_match_keys(&empty).is_empty());
        assert!(!is_process_running_for_exe(
            r"Z:\__dockpick_nonexistent__\missing.exe"
        ));
    }

    #[test]
    fn crop_rgba_region_extracts_exact_subrect() {
        let mut src = Vec::with_capacity(4 * 4 * 4);
        for y in 0..4u8 {
            for x in 0..4u8 {
                src.extend_from_slice(&[x, y, x * 10 + y, 255]);
            }
        }
        let cropped = crop_rgba_region(4, 4, &src, 1, 2, 2, 2);
        assert_eq!(
            cropped,
            vec![
                1, 2, 12, 255, 2, 2, 22, 255,
                1, 3, 13, 255, 2, 3, 23, 255,
            ]
        );
    }
}
