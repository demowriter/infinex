use serde::Serialize;
use std::collections::HashMap;
use windows::core::Interface;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Win32::Foundation::{HWND, RPC_E_CHANGED_MODE, S_OK};
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl2,
    IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

use crate::win32::{extract_icon_data_url, query_process_image_path};

#[derive(Debug, Clone, Serialize)]
pub struct AudioSessionInfo {
    pub pid: u32,
    pub name: String,
    pub exe_path: String,
    pub icon_data_url: Option<String>,
    pub volume: f32,
    pub muted: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MediaInfo {
    pub has_session: bool,
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub app_id: String,
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn new() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self {
            should_uninit: hr.is_ok() && hr != RPC_E_CHANGED_MODE,
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe { CoUninitialize() };
        }
    }
}

fn friendly_exe_name(exe_path: &str) -> String {
    std::path::Path::new(exe_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "应用".to_string())
}

pub fn list_audio_sessions() -> Vec<AudioSessionInfo> {
    let _com = ComGuard::new();
    let mut by_pid: HashMap<u32, AudioSessionInfo> = HashMap::new();

    unsafe {
        let Ok(enumerator) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return Vec::new();
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) else {
            return Vec::new();
        };
        let Ok(mgr) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return Vec::new();
        };
        let Ok(sessions) = mgr.GetSessionEnumerator() else {
            return Vec::new();
        };
        let count = sessions.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else {
                continue;
            };
            let state = ctrl.GetState().unwrap_or(AudioSessionStateExpired);
            if state == AudioSessionStateExpired {
                continue;
            }
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            if ctrl2.IsSystemSoundsSession() == S_OK {
                continue;
            }
            let pid = ctrl2.GetProcessId().unwrap_or(0);
            if pid == 0 {
                continue;
            }
            let Ok(vol_iface) = ctrl.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let volume = vol_iface.GetMasterVolume().unwrap_or(1.0).clamp(0.0, 1.0);
            let muted = vol_iface.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            let is_active = state == AudioSessionStateActive;

            if let Some(existing) = by_pid.get_mut(&pid) {
                if is_active {
                    existing.active = true;
                }
                continue;
            }

            let Some(exe_path) = query_process_image_path(pid) else {
                continue;
            };
            let name = friendly_exe_name(&exe_path);
            let icon_data_url = extract_icon_data_url(&exe_path, HWND::default());

            by_pid.insert(
                pid,
                AudioSessionInfo {
                    pid,
                    name,
                    exe_path,
                    icon_data_url,
                    volume,
                    muted,
                    active: is_active,
                },
            );
        }
    }

    let mut list: Vec<AudioSessionInfo> = by_pid.into_values().collect();
    list.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

pub fn set_app_volume(pid: u32, volume: f32) -> Result<(), String> {
    let _com = ComGuard::new();
    let clamped = volume.clamp(0.0, 1.0);
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("音频设备初始化失败: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|e| format!("获取默认扬声器失败: {e}"))?;
        let mgr: IAudioSessionManager2 = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("获取音频会话管理器失败: {e}"))?;
        let sessions = mgr
            .GetSessionEnumerator()
            .map_err(|e| format!("枚举音频会话失败: {e}"))?;
        let count = sessions.GetCount().unwrap_or(0);
        let mut updated = false;
        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            if ctrl2.GetProcessId().unwrap_or(0) != pid {
                continue;
            }
            if let Ok(vol_iface) = ctrl.cast::<ISimpleAudioVolume>() {
                if vol_iface.SetMasterVolume(clamped, std::ptr::null()).is_ok() {
                    updated = true;
                }
            }
        }
        if updated {
            Ok(())
        } else {
            Err("未找到对应应用的音频会话".to_string())
        }
    }
}

pub fn set_app_mute(pid: u32, muted: bool) -> Result<(), String> {
    let _com = ComGuard::new();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("音频设备初始化失败: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|e| format!("获取默认扬声器失败: {e}"))?;
        let mgr: IAudioSessionManager2 = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("获取音频会话管理器失败: {e}"))?;
        let sessions = mgr
            .GetSessionEnumerator()
            .map_err(|e| format!("枚举音频会话失败: {e}"))?;
        let count = sessions.GetCount().unwrap_or(0);
        let mut updated = false;
        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            if ctrl2.GetProcessId().unwrap_or(0) != pid {
                continue;
            }
            if let Ok(vol_iface) = ctrl.cast::<ISimpleAudioVolume>() {
                if vol_iface.SetMute(muted, std::ptr::null()).is_ok() {
                    updated = true;
                }
            }
        }
        if updated {
            Ok(())
        } else {
            Err("未找到对应应用的音频会话".to_string())
        }
    }
}

pub fn get_media_info() -> MediaInfo {
    let empty = MediaInfo {
        has_session: false,
        playing: false,
        title: String::new(),
        artist: String::new(),
        app_id: String::new(),
    };
    let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else {
        return empty;
    };
    let Ok(mgr) = op.get() else {
        return empty;
    };
    let Ok(session) = mgr.GetCurrentSession() else {
        return empty;
    };
    let playing = session
        .GetPlaybackInfo()
        .and_then(|p| p.PlaybackStatus())
        .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);
    let app_id = session
        .SourceAppUserModelId()
        .map(|h| h.to_string_lossy())
        .unwrap_or_default();
    let (title, artist) = session
        .TryGetMediaPropertiesAsync()
        .ok()
        .and_then(|p| p.get().ok())
        .map(|props| {
            (
                props.Title().map(|h| h.to_string_lossy()).unwrap_or_default(),
                props.Artist().map(|h| h.to_string_lossy()).unwrap_or_default(),
            )
        })
        .unwrap_or_default();

    MediaInfo {
        has_session: !title.is_empty() || !app_id.is_empty(),
        playing,
        title,
        artist,
        app_id,
    }
}

pub fn media_action(action: &str) -> Result<(), String> {
    let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("媒体控制不可用: {e}"))?
        .get()
        .map_err(|e| format!("媒体控制获取失败: {e}"))?;
    let session = mgr
        .GetCurrentSession()
        .map_err(|_| "当前没有正在播放的媒体会话".to_string())?;
    match action {
        "toggle" => {
            let _ = session
                .TryTogglePlayPauseAsync()
                .map_err(|e| format!("切换播放失败: {e}"))?
                .get();
        }
        "next" => {
            let _ = session
                .TrySkipNextAsync()
                .map_err(|e| format!("切下一首失败: {e}"))?
                .get();
        }
        "prev" => {
            let _ = session
                .TrySkipPreviousAsync()
                .map_err(|e| format!("切上一首失败: {e}"))?
                .get();
        }
        _ => return Err("不支持的媒体操作".to_string()),
    }
    Ok(())
}
