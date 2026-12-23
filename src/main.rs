#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::WindowBuilderExtWindows,
    window::{Icon, Theme, WindowBuilder},
};
#[cfg(windows)]
use wry::{MemoryUsageLevel, WebViewExtWindows};
use wry::{WebContext, WebViewBuilder};

const THEME_CSS: &str = include_str!("theme.css");
const INIT_JS_TEMPLATE: &str = include_str!("init.js");
const MINI_PLAYER_HTML: &str = include_str!("miniplayer.html");
const WINDOW_ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

#[derive(Debug, Default)]
struct MediaMessage {
    title: String,
    artist: String,
    album: String,
    thumbnail: String,
    is_playing: bool,
    current_time: u64,
    duration: u64,
    window_title: String,
}

const DEFAULT_DISCORD_CLIENT_ID: &str = "1583591693150593046";

#[derive(Debug, Clone)]
struct AppSettings {
    minimize_to_tray: bool,
    close_to_tray: bool,
    track_notify: bool,
    start_with_windows: bool,
    discord_rpc: bool,
    accent: String,
    lang: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            minimize_to_tray: true,
            close_to_tray: true,
            track_notify: true,
            start_with_windows: false,
            discord_rpc: false,
            accent: "wave".to_string(),
            lang: "tr".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
struct HotkeysConfig {
    play_pause: String,
    next: String,
    prev: String,
    mute: String,
    mini: String,
}

impl Default for HotkeysConfig {
    fn default() -> Self {
        Self {
            play_pause: "Ctrl+Alt+Space".to_string(),
            next: "Ctrl+Alt+Right".to_string(),
            prev: "Ctrl+Alt+Left".to_string(),
            mute: "Ctrl+Alt+M".to_string(),
            mini: "Ctrl+Alt+Y".to_string(),
        }
    }
}

enum UserEvent {
    MediaUpdate(MediaMessage),
    SettingsUpdate(AppSettings),
    HotkeysUpdate(HotkeysConfig),
    MediaCommand(&'static str),
    Seek(f64),
    ToggleMiniPlayer,
    HideMiniPlayer,
    CheckAutoHide(u64),
    ShowWindow,
    OpenSettings,
    HideToTray,
    ReRegisterShell,
    UpdateAvailable { version: String, url: String, sha256: String },
    CheckUpdateNow,
    UpdateCheckResult { status: &'static str, version: String },
    AmbientColor(String),
    BatteryUpdate(Option<(String, String, i32)>),
    AudioDevices(Vec<(String, String, bool)>),
    SetAudioDevice(String),
    RefreshAudioDevices,
    ProActivate(String),
    ProRemove,
    OpenBuyUrl,
    ProVerified { active: bool, key: String, status: &'static str },
    TrimTray,
    UiReady,
    DoUpdate,
    QuitApp,
}

fn json_escape_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn extract_json_string(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\":\"", key);
    let start = body.find(&needle)? + needle.len();
    let bytes = body.as_bytes();
    let mut out = String::new();
    let mut i = start;
    while i < bytes.len() {
        let ch = body[i..].chars().next()?;
        if ch == '"' {
            return Some(out);
        } else if ch == '\\' {
            i += 1;
            if i >= bytes.len() {
                break;
            }
            let esc = body[i..].chars().next()?;
            match esc {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'u' if i + 5 <= bytes.len() => {
                    if let Ok(code) = u32::from_str_radix(&body[i + 1..i + 5], 16) {
                        if let Some(c) = char::from_u32(code) {
                            out.push(c);
                        }
                    }
                    i += 4;
                }
                other => out.push(other),
            }
            i += esc.len_utf8();
        } else {
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    None
}

fn extract_json_bool(body: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{}\":", key);
    let start = body.find(&needle)? + needle.len();
    let rest = body[start..].trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn extract_json_number(body: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\":", key);
    let start = body.find(&needle)? + needle.len();
    let rest = body[start..].trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .unwrap_or(rest.len());
    rest[..end].parse::<f64>().ok()
}

fn parse_ipc_message(body: &str) -> Option<UserEvent> {
    if body.contains("\"type\":\"media\"") {
        Some(UserEvent::MediaUpdate(MediaMessage {
            title: extract_json_string(body, "title").unwrap_or_default(),
            artist: extract_json_string(body, "artist").unwrap_or_default(),
            album: extract_json_string(body, "album").unwrap_or_default(),
            thumbnail: extract_json_string(body, "thumbnail").unwrap_or_default(),
            is_playing: extract_json_bool(body, "is_playing").unwrap_or(false),
            current_time: extract_json_number(body, "current_time").unwrap_or(0.0) as u64,
            duration: extract_json_number(body, "duration").unwrap_or(0.0) as u64,
            window_title: extract_json_string(body, "window_title").unwrap_or_default(),
        }))
    } else if body.contains("\"type\":\"settings\"") {
        Some(UserEvent::SettingsUpdate(AppSettings {
            minimize_to_tray: extract_json_bool(body, "minimize_to_tray").unwrap_or(true),
            close_to_tray: extract_json_bool(body, "close_to_tray").unwrap_or(true),
            track_notify: extract_json_bool(body, "track_notify").unwrap_or(true),
            start_with_windows: extract_json_bool(body, "start_with_windows").unwrap_or(false),
            discord_rpc: extract_json_bool(body, "discord_rpc").unwrap_or(false),
            accent: extract_json_string(body, "accent").unwrap_or_else(|| "wave".to_string()),
            lang: extract_json_string(body, "lang").unwrap_or_else(|| "tr".to_string()),
        }))
    } else if body.contains("\"type\":\"ambient\"") {
        let color = extract_json_string(body, "color").unwrap_or_default();
        Some(UserEvent::AmbientColor(color))
    } else if body.contains("\"type\":\"check_update\"") {
        Some(UserEvent::CheckUpdateNow)
    } else if body.contains("\"type\":\"hotkeys\"") {
        Some(UserEvent::HotkeysUpdate(HotkeysConfig {
            play_pause: extract_json_string(body, "play_pause").unwrap_or_default(),
            next: extract_json_string(body, "next").unwrap_or_default(),
            prev: extract_json_string(body, "prev").unwrap_or_default(),
            mute: extract_json_string(body, "mute").unwrap_or_default(),
            mini: extract_json_string(body, "mini").unwrap_or_default(),
        }))
    } else if body.contains("\"type\":\"do_update\"") {
        Some(UserEvent::DoUpdate)
    } else if body.contains("\"type\":\"audio_refresh\"") {
        Some(UserEvent::RefreshAudioDevices)
    } else if body.contains("\"type\":\"ui_ready\"") {
        Some(UserEvent::UiReady)
    } else if body.contains("\"type\":\"pro_activate\"") {
        let key = extract_json_string(body, "key")?;
        Some(UserEvent::ProActivate(key))
    } else if body.contains("\"type\":\"pro_remove\"") {
        Some(UserEvent::ProRemove)
    } else if body.contains("\"type\":\"open_buy_url\"") {
        Some(UserEvent::OpenBuyUrl)
    } else if body.contains("\"type\":\"audio_set\"") {
        let id = extract_json_string(body, "id")?;
        Some(UserEvent::SetAudioDevice(id))
    } else if body.contains("\"type\":\"seek\"") {
        let ratio = extract_json_number(body, "ratio")?.clamp(0.0, 1.0);
        Some(UserEvent::Seek(ratio))
    } else if body.contains("\"type\":\"mini_cmd\"") {
        let cmd = extract_json_string(body, "cmd")?;
        match cmd.as_str() {
            "show" => Some(UserEvent::ShowWindow),
            "hide" => Some(UserEvent::HideMiniPlayer),
            "prev" => Some(UserEvent::MediaCommand(
                "document.querySelector('.previous-button')?.click();",
            )),
            "play" => Some(UserEvent::MediaCommand(
                "document.querySelector('#play-pause-button')?.click();",
            )),
            "next" => Some(UserEvent::MediaCommand(
                "document.querySelector('.next-button')?.click();",
            )),
            _ => None,
        }
    } else {
        None
    }
}

fn data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("ytm-desktop").join("webview")
}

fn build_init_script() -> String {
    let escaped_css = json_escape_str(THEME_CSS);
    INIT_JS_TEMPLATE.replace("__THEME_CSS__", &escaped_css)
}

#[cfg(windows)]
mod pro_license {
    use super::{extract_json_bool, extract_json_string, json_escape_str, UserEvent};
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;
    use tao::event_loop::EventLoopProxy;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const SB_URL: &str = "https://aasdrawgxgextamfmrka.supabase.co";
    const SB_KEY: &str = "sb_publishable_VrYpK_og_2THszjvovxGiA_PNvt9h1o";

    const OFFLINE_GRACE_SECS: u64 = 7 * 24 * 60 * 60; // 7 days

    fn now_secs() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    fn license_dir() -> PathBuf {
        let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join("ytm-desktop");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    pub fn saved_key() -> Option<String> {
        let path = license_dir().join("pro.key");
        let raw = std::fs::read_to_string(path).ok()?;
        let trimmed = raw.trim().to_uppercase();
        if trimmed.is_empty() { None } else { Some(trimmed) }
    }

    fn saved_verified_at() -> u64 {
        let path = license_dir().join("pro.ts");
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0)
    }

    fn within_grace_period() -> bool {
        let ts = saved_verified_at();
        ts > 0 && now_secs().saturating_sub(ts) <= OFFLINE_GRACE_SECS
    }

    pub fn save_key(key: &str) {
        let dir = license_dir();
        let _ = std::fs::write(dir.join("pro.key"), key.trim().to_uppercase());
        let _ = std::fs::write(dir.join("pro.ts"), now_secs().to_string());
    }

    pub fn clear_key() {
        let dir = license_dir();
        let _ = std::fs::remove_file(dir.join("pro.key"));
        let _ = std::fs::remove_file(dir.join("pro.ts"));
    }

    fn device_id() -> String {
        let path = license_dir().join("device.id");
        if let Ok(raw) = std::fs::read_to_string(&path) {
            let t = raw.trim().to_string();
            if !t.is_empty() {
                return t;
            }
        }
        let host = std::env::var("COMPUTERNAME").unwrap_or_default();
        let user = std::env::var("USERNAME").unwrap_or_default();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        // Simple FNV-1a 64-bit hash to avoid storing raw hostname/username
        let mut h: u64 = 0xcbf29ce484222325;
        for b in format!("{}:{}:{}", host, user, nanos).bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        let id = format!("dev-{:016x}", h);
        let _ = std::fs::write(&path, &id);
        id
    }

    fn post_rpc(fn_name: &str, key: &str, dev: &str) -> Option<String> {
        let url = format!("{}/rest/v1/rpc/{}", SB_URL, fn_name);
        let payload = format!(
            "{{\"p_key\":{},\"p_device_id\":{}}}",
            json_escape_str(key),
            json_escape_str(dev)
        );
        let out = Command::new("curl.exe")
            .args([
                "-sS",
                "--max-time",
                "8",
                "-X",
                "POST",
                "-H",
                &format!("apikey: {}", SB_KEY),
                "-H",
                &format!("Authorization: Bearer {}", SB_KEY),
                "-H",
                "Content-Type: application/json",
                "-d",
                &payload,
                &url,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&out.stdout).to_string())
    }

    pub fn spawn_verify_startup(proxy: EventLoopProxy<UserEvent>) {
        let Some(key) = saved_key() else {
            return;
        };
        // Keep paying Pro users unlocked during temporary offline / Supabase outages (up to 7 days)
        if within_grace_period() {
            let _ = proxy.send_event(UserEvent::ProVerified {
                active: true,
                key: key.clone(),
                status: "verified",
            });
        }
        std::thread::spawn(move || {
            let dev = device_id();
            if let Some(body) = post_rpc("verify_pro_license", &key, &dev) {
                let ok = extract_json_bool(&body, "ok").unwrap_or(false);
                let valid = extract_json_bool(&body, "valid").unwrap_or(false);
                if ok && valid {
                    save_key(&key);
                    let _ = proxy.send_event(UserEvent::ProVerified {
                        active: true,
                        key,
                        status: "verified",
                    });
                } else if ok {
                    clear_key();
                    let _ = proxy.send_event(UserEvent::ProVerified {
                        active: false,
                        key: String::new(),
                        status: "revoked",
                    });
                }
            }
        });
    }

    pub fn spawn_activate(proxy: EventLoopProxy<UserEvent>, raw_key: String) {
        let key = raw_key.trim().to_uppercase();
        if key.is_empty() {
            let _ = proxy.send_event(UserEvent::ProVerified {
                active: false,
                key: String::new(),
                status: "empty",
            });
            return;
        }
        std::thread::spawn(move || {
            let dev = device_id();
            let Some(body) = post_rpc("activate_pro_license", &key, &dev) else {
                let _ = proxy.send_event(UserEvent::ProVerified {
                    active: false,
                    key: String::new(),
                    status: "net_error",
                });
                return;
            };
            if extract_json_bool(&body, "ok").unwrap_or(false) {
                save_key(&key);
                let _ = proxy.send_event(UserEvent::ProVerified {
                    active: true,
                    key,
                    status: "ok",
                });
            } else {
                let status = match extract_json_string(&body, "error").as_deref() {
                    Some("revoked") => "revoked",
                    Some("max_activations_reached") => "max_activations_reached",
                    _ => "not_found",
                };
                let _ = proxy.send_event(UserEvent::ProVerified {
                    active: false,
                    key: String::new(),
                    status,
                });
            }
        });
    }
}

#[cfg(windows)]
mod audio_devices {
    use super::UserEvent;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use tao::event_loop::EventLoopProxy;
    use windows::{
        core::{Interface, GUID, PCWSTR},
        Win32::{
            Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
            Media::Audio::{
                eCommunications, eConsole, eMultimedia, eRender, IMMDeviceEnumerator,
                MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
            },
            System::Com::{
                CoCreateInstance, CoInitializeEx, StructuredStorage::PropVariantClear, CLSCTX_ALL,
                COINIT_MULTITHREADED, STGM_READ,
            },
        },
    };

    const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const IID_IPOLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

    #[repr(C)]
    struct IPolicyConfigVtbl {
        // IUnknown (0..2)
        query_interface: usize,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
        // IPolicyConfig methods (3..12)
        get_mix_format: usize,
        get_device_format: usize,
        reset_device_format: usize,
        set_device_format: usize,
        get_processing_period: usize,
        set_processing_period: usize,
        get_share_mode: usize,
        set_share_mode: usize,
        get_property_value: usize,
        set_property_value: usize,
        // slot 13: SetDefaultEndpoint(PCWSTR wszDeviceId, ERole role) -> HRESULT
        set_default_endpoint:
            unsafe extern "system" fn(*mut std::ffi::c_void, *const u16, i32) -> i32,
        set_endpoint_visibility: usize,
    }

    pub fn list_output_devices() -> Vec<(String, String, bool)> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                return Vec::new();
            };

            let default_id = enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .ok()
                .and_then(|d| d.GetId().ok())
                .and_then(|p| p.to_string().ok())
                .unwrap_or_default();

            let Ok(col) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
                return Vec::new();
            };
            let count = col.GetCount().unwrap_or(0);
            let mut out = Vec::with_capacity(count as usize);

            for i in 0..count {
                let Ok(dev) = col.Item(i) else { continue };
                let Ok(id_pwstr) = dev.GetId() else { continue };
                let id = id_pwstr.to_string().unwrap_or_default();
                if id.is_empty() {
                    continue;
                }
                let mut name = String::new();
                if let Ok(store) = dev.OpenPropertyStore(STGM_READ) {
                    if let Ok(mut pv) = store.GetValue(&PKEY_Device_FriendlyName) {
                        name = pv.to_string();
                        let _ = PropVariantClear(&mut pv);
                    }
                }
                if name.is_empty() {
                    name = id.clone();
                }
                let is_default = id == default_id;
                out.push((id, name, is_default));
            }
            out
        }
    }

    pub fn has_bt_output_in_list(devices: &[(String, String, bool)], hint: &str) -> bool {
        let hint_lower = hint.to_lowercase();
        for (_, name, _) in devices {
            let n = name.to_lowercase();
            if (!hint_lower.is_empty() && hint_lower != "airpods" && n.contains(&hint_lower))
                || n.contains("airpods")
                || n.contains("beats")
                || n.contains("bluetooth")
                || n.contains("hands-free")
                || n.contains("buds")
                || n.contains("headset")
            {
                return true;
            }
        }
        false
    }

    pub fn set_default_device(device_id: &str) -> bool {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let mut ptr: *mut std::ffi::c_void = std::ptr::null_mut();
            let hr = windows::Win32::System::Com::CoCreateInstance(
                &CLSID_POLICY_CONFIG_CLIENT,
                None,
                CLSCTX_ALL,
            )
            .and_then(|unk: windows::core::IUnknown| {
                let hr2 = unk.query(&IID_IPOLICY_CONFIG, &mut ptr);
                if hr2.is_ok() {
                    Ok(())
                } else {
                    Err(windows::core::Error::from(hr2))
                }
            });
            if hr.is_err() || ptr.is_null() {
                return false;
            }

            let vtbl_ptr = *(ptr as *const *const IPolicyConfigVtbl);
            let vtbl = &*vtbl_ptr;
            let wide: Vec<u16> = OsStr::new(device_id)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let pc = PCWSTR(wide.as_ptr());
            let mut ok = true;
            for role in [eConsole.0, eMultimedia.0, eCommunications.0] {
                let res = (vtbl.set_default_endpoint)(ptr, pc.as_ptr(), role);
                if res != 0 {
                    ok = false;
                }
            }
            (vtbl.release)(ptr);
            ok
        }
    }

    pub fn spawn_audio_device_watcher(
        proxy: EventLoopProxy<UserEvent>,
        cache: std::sync::Arc<std::sync::Mutex<Vec<(String, String, bool)>>>,
    ) {
        std::thread::spawn(move || {
            let mut last: Vec<(String, String, bool)> = Vec::new();
            loop {
                let current = list_output_devices();
                if let Ok(mut g) = cache.lock() {
                    *g = current.clone();
                }
                if current != last {
                    last = current.clone();
                    if proxy.send_event(UserEvent::AudioDevices(current)).is_err() {
                        break;
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        });
    }
}

#[cfg(windows)]
mod bt_battery {
    use super::UserEvent;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use std::sync::{Arc, Mutex};
    use tao::event_loop::EventLoopProxy;
    use windows::{
        Devices::Bluetooth::Advertisement::{
            BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
            BluetoothLEScanningMode,
        },
        Foundation::TypedEventHandler,
        Storage::Streams::DataReader,
    };

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const BLE_STALE_MS: u64 = 60_000;
    const BLE_POD_TTL_MS: u64 = 60_000;

    #[derive(Default)]
    struct BleState {
        last_seen_ms: u64,
        active: bool,
        last_sent: String,
        last_sent_ms: u64,
        cached_left: Option<(u8, u64)>,
        cached_right: Option<(u8, u64)>,
        cached_case: Option<(u8, u64)>,
    }

    fn now_unix_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    fn decode_apple_nibble(n: u8) -> Option<u8> {
        // Apple encodes battery in 0..10 (10% steps); 0xF (15) means disconnected/unknown.
        if n <= 10 {
            Some(n * 10)
        } else {
            None
        }
    }

    pub fn spawn_battery_poll(
        proxy: EventLoopProxy<UserEvent>,
        pro_flag: Arc<std::sync::atomic::AtomicBool>,
        audio_cache: Arc<Mutex<Vec<(String, String, bool)>>>,
    ) {
        let ble_state = Arc::new(Mutex::new(BleState::default()));
        let bt_name = Arc::new(Mutex::new(String::from("AirPods")));

        // Fetch friendly connected Bluetooth headset name once in background (strips "- Find My")
        let bt_name_init = bt_name.clone();
        std::thread::spawn(move || {
            let output = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    "Get-PnpDevice -Status OK -Class Bluetooth -ErrorAction SilentlyContinue | Where-Object { $_.InstanceId -like 'BTHENUM\\DEV_*' } | Select-Object -First 1 -ExpandProperty FriendlyName",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
            if let Ok(out) = output {
                if out.status.success() {
                    let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    let cleaned = raw.replace(" - Find My", "").trim().to_string();
                    if !cleaned.is_empty() {
                        if let Ok(mut guard) = bt_name_init.lock() {
                            *guard = cleaned;
                        }
                    }
                }
            }
        });

        // 1. Native WinRT BLE Watcher for Apple AirPods & Beats Proximity Pairing (0x004C, type 0x07)
        let ble_proxy = proxy.clone();
        let ble_watchdog_proxy = proxy.clone();
        let ble_state_cb = ble_state.clone();
        let ble_state_wd = ble_state.clone();
        let ble_name = bt_name.clone();
        let ble_name_wd = bt_name.clone();
        let audio_cache_cb = audio_cache.clone();
        let audio_cache_wd = audio_cache.clone();
        let audio_cache_pnp = audio_cache.clone();
        let pro_flag_pnp = pro_flag.clone();
        std::thread::spawn(move || {
            let Ok(watcher) = BluetoothLEAdvertisementWatcher::new() else {
                return;
            };
            let _ = watcher.SetScanningMode(BluetoothLEScanningMode::Active);

            let handler = TypedEventHandler::<
                BluetoothLEAdvertisementWatcher,
                BluetoothLEAdvertisementReceivedEventArgs,
            >::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let Ok(adv) = args.Advertisement() else { return Ok(()) };
                let Ok(mfg_list) = adv.ManufacturerData() else { return Ok(()) };
                let Ok(count) = mfg_list.Size() else { return Ok(()) };

                for i in 0..count {
                    let Ok(mfg) = mfg_list.GetAt(i) else { continue };
                    let Ok(cid) = mfg.CompanyId() else { continue };
                    if cid != 0x004C {
                        continue; // Apple Inc.
                    }
                    let Ok(buf) = mfg.Data() else { continue };
                    let Ok(reader) = DataReader::FromBuffer(&buf) else { continue };
                    let Ok(len) = reader.UnconsumedBufferLength() else { continue };
                    if len < 10 {
                        continue;
                    }
                    let mut bytes = vec![0u8; len as usize];
                    if reader.ReadBytes(&mut bytes).is_err() {
                        continue;
                    }
                    // Proximity Pairing message: type 0x07
                    if bytes[0] != 0x07 || bytes[1] < 0x12 {
                        continue;
                    }

                    let now_ms = now_unix_ms();

                    let is_flipped = (bytes[5] & 0x20) != 0;
                    let raw_a = bytes[6] & 0x0F;
                    let raw_b = (bytes[6] >> 4) & 0x0F;
                    let raw_case = bytes[7] & 0x0F;

                    let (pkt_left, pkt_right) = if is_flipped {
                        (decode_apple_nibble(raw_b), decode_apple_nibble(raw_a))
                    } else {
                        (decode_apple_nibble(raw_a), decode_apple_nibble(raw_b))
                    };
                    let pkt_case = decode_apple_nibble(raw_case);

                    let Ok(mut st) = ble_state_cb.lock() else { continue };
                    if let Some(v) = pkt_left {
                        st.cached_left = Some((v, now_ms));
                    }
                    if let Some(v) = pkt_right {
                        st.cached_right = Some((v, now_ms));
                    }
                    if let Some(v) = pkt_case {
                        st.cached_case = Some((v, now_ms));
                    }

                    let left = st
                        .cached_left
                        .filter(|(_, ts)| now_ms.saturating_sub(*ts) < BLE_POD_TTL_MS)
                        .map(|(v, _)| v);
                    let right = st
                        .cached_right
                        .filter(|(_, ts)| now_ms.saturating_sub(*ts) < BLE_POD_TTL_MS)
                        .map(|(v, _)| v);
                    let case_bat = st
                        .cached_case
                        .filter(|(_, ts)| now_ms.saturating_sub(*ts) < BLE_POD_TTL_MS)
                        .map(|(v, _)| v);

                    let min_pct = [left, right]
                        .into_iter()
                        .flatten()
                        .min()
                        .or(case_bat);
                    let Some(min_v) = min_pct else { continue };

                    st.last_seen_ms = now_ms;

                    let dev_name = ble_name
                        .lock()
                        .map(|g| g.clone())
                        .unwrap_or_else(|_| "AirPods".to_string());

                    // Ignore stray BLE packets if no Bluetooth audio output device is connected
                    let bt_connected = audio_cache_cb
                        .lock()
                        .map(|list| super::audio_devices::has_bt_output_in_list(&list, &dev_name))
                        .unwrap_or(false);
                    if !bt_connected {
                        continue;
                    }

                    let label = match (left, right, case_bat) {
                        (Some(l), Some(r), Some(c)) => {
                            format!("{}  ·  L: {}%  R: {}%  ·  Case: {}%", dev_name, l, r, c)
                        }
                        (Some(l), Some(r), None) => {
                            format!("{}  ·  L: {}%  R: {}%", dev_name, l, r)
                        }
                        (_, _, Some(c)) => {
                            format!("{}  ·  {}%  ·  Case: {}%", dev_name, min_v, c)
                        }
                        (_, _, None) => format!("{}  ·  {}%", dev_name, min_v),
                    };

                    let tooltip = match (left, right, case_bat) {
                        (Some(l), Some(r), Some(c)) => {
                            format!("{} — L: {}%  ·  R: {}%  ·  Case: {}%", dev_name, l, r, c)
                        }
                        (Some(l), Some(r), None) => {
                            format!("{} — L: {}%  ·  R: {}%", dev_name, l, r)
                        }
                        (_, _, Some(c)) => format!("{} — {}%  ·  Case: {}%", dev_name, min_v, c),
                        _ => format!("{} — {}%", dev_name, min_v),
                    };

                    if !st.active || label != st.last_sent || now_ms.saturating_sub(st.last_sent_ms) > 5_000 {
                        st.active = true;
                        st.last_sent = label.clone();
                        st.last_sent_ms = now_ms;
                        drop(st);
                        let _ = ble_proxy.send_event(UserEvent::BatteryUpdate(Some((
                            tooltip,
                            label,
                            min_v as i32,
                        ))));
                    }
                }
                Ok(())
            });

            if watcher.Received(&handler).is_ok() {
                let _ = watcher.Start();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    let now_ms = now_unix_ms();
                    let dev_hint = ble_name_wd
                        .lock()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    let bt_ep_present = audio_cache_wd
                        .lock()
                        .map(|list| super::audio_devices::has_bt_output_in_list(&list, &dev_hint))
                        .unwrap_or(false);
                    let became_stale = if let Ok(mut st) = ble_state_wd.lock() {
                        let timed_out = st.active && now_ms.saturating_sub(st.last_seen_ms) > BLE_STALE_MS;
                        let ep_lost = st.active && !bt_ep_present;
                        if timed_out || ep_lost {
                            st.active = false;
                            st.last_sent.clear();
                            st.last_sent_ms = 0;
                            st.cached_left = None;
                            st.cached_right = None;
                            st.cached_case = None;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    if became_stale
                        && ble_watchdog_proxy
                            .send_event(UserEvent::BatteryUpdate(None))
                            .is_err()
                    {
                        break;
                    }
                }
            }
        });

        // 2. Standard Windows PnP Battery fallback (Sony, JBL, Bose, Sennheiser, Anker, Galaxy Buds, SteelSeries, etc.)
        std::thread::spawn(move || {
            let ps_script = r#"
$found = $null
Get-PnpDevice -Status OK -Class Bluetooth,System,MEDIA -ErrorAction SilentlyContinue | ForEach-Object {
    if ($null -eq $found) {
        $prop = Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName '{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2' -ErrorAction SilentlyContinue
        if ($prop -and $null -ne $prop.Data) {
            $found = "$($_.FriendlyName)|$($prop.Data)"
        }
    }
}
if ($found) { Write-Output $found }
"#;
            let mut last_pnp_active = false;
            loop {
                // Skip PowerShell PnP polling entirely while Free OR while active BLE battery is streaming
                if !pro_flag_pnp.load(std::sync::atomic::Ordering::Relaxed) {
                    if last_pnp_active {
                        last_pnp_active = false;
                        if proxy.send_event(UserEvent::BatteryUpdate(None)).is_err() {
                            break;
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_secs(5));
                    continue;
                }
                if ble_state.lock().map(|s| s.active).unwrap_or(false) {
                    std::thread::sleep(std::time::Duration::from_secs(15));
                    continue;
                }
                let output = Command::new("powershell.exe")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps_script])
                    .creation_flags(CREATE_NO_WINDOW)
                    .output();

                let mut update: Option<(String, String, i32)> = None;
                if let Ok(out) = output {
                    if out.status.success() {
                        let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
                        if let Some((name, pct_str)) = line.rsplit_once('|') {
                            if let Ok(pct) = pct_str.trim().parse::<u8>() {
                                let clamped = pct.min(100);
                                let clean_name = name.trim().replace(" - Find My", "").trim().to_string();
                                if !clean_name.is_empty() {
                                    if let Ok(mut g) = bt_name.lock() {
                                        *g = clean_name.clone();
                                    }
                                }
                                update = Some((
                                    format!("{} — {}%", clean_name, clamped),
                                    format!("{}  ·  {}%", clean_name, clamped),
                                    clamped as i32,
                                ));
                            }
                        }
                    }
                }
                let ble_active = ble_state.lock().map(|s| s.active).unwrap_or(false);
                if update.is_some() {
                    last_pnp_active = true;
                    if proxy.send_event(UserEvent::BatteryUpdate(update)).is_err() {
                        break;
                    }
                } else if !ble_active && last_pnp_active {
                    last_pnp_active = false;
                    if proxy.send_event(UserEvent::BatteryUpdate(None)).is_err() {
                        break;
                    }
                }
                let snapshot = audio_cache_pnp.lock().map(|l| l.clone()).unwrap_or_default();
                for _ in 0..45 {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    if audio_cache_pnp.lock().map(|l| *l != snapshot).unwrap_or(false) {
                        break;
                    }
                }
            }
        });
    }
}

#[cfg(windows)]
mod discord_rpc {
    use super::{json_escape_str, MediaMessage};
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::time::{SystemTime, UNIX_EPOCH};

    pub struct DiscordRpc {
        pipe: Option<File>,
        client_id: String,
        last_key: String,
        enabled: bool,
    }

    impl DiscordRpc {
        pub fn new() -> Self {
            Self {
                pipe: None,
                client_id: String::new(),
                last_key: String::new(),
                enabled: false,
            }
        }

        pub fn configure(&mut self, enabled: bool, client_id: &str) {
            let trimmed = client_id.trim();
            if !enabled || trimmed.is_empty() {
                if self.pipe.is_some() {
                    self.clear();
                }
                self.pipe = None;
                self.enabled = false;
                self.client_id.clear();
                self.last_key.clear();
                return;
            }
            if trimmed != self.client_id {
                self.pipe = None;
                self.client_id = trimmed.to_string();
                self.last_key.clear();
            }
            self.enabled = true;
        }

        fn ensure_connected(&mut self) -> bool {
            if !self.enabled || self.client_id.is_empty() {
                return false;
            }
            if self.pipe.is_some() {
                return true;
            }
            for i in 0..10 {
                let path = format!("\\\\.\\pipe\\discord-ipc-{}", i);
                if let Ok(mut f) = OpenOptions::new().read(true).write(true).open(&path) {
                    let payload = format!(
                        "{{\"v\":1,\"client_id\":{}}}",
                        json_escape_str(&self.client_id)
                    );
                    if Self::write_frame(&mut f, 0, &payload).is_ok() {
                        let _ = Self::read_frame(&mut f);
                        self.pipe = Some(f);
                        return true;
                    }
                }
            }
            false
        }

        fn write_frame(f: &mut File, op: u32, payload: &str) -> std::io::Result<()> {
            let bytes = payload.as_bytes();
            let mut buf = Vec::with_capacity(8 + bytes.len());
            buf.extend_from_slice(&op.to_le_bytes());
            buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            buf.extend_from_slice(bytes);
            f.write_all(&buf)?;
            f.flush()
        }

        fn read_frame(f: &mut File) -> std::io::Result<()> {
            let mut hdr = [0u8; 8];
            f.read_exact(&mut hdr)?;
            let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
            if len > 0 && len < 65536 {
                let mut body = vec![0u8; len];
                f.read_exact(&mut body)?;
            }
            Ok(())
        }

        pub fn update(&mut self, msg: &MediaMessage) {
            if !self.enabled {
                return;
            }
            let key = format!("{}|{}|{}", msg.title, msg.artist, msg.is_playing);
            if key == self.last_key {
                return;
            }
            if !self.ensure_connected() {
                return;
            }
            let pid = std::process::id();
            let payload = if msg.is_playing && !msg.title.is_empty() {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let start = now.saturating_sub(msg.current_time);
                let state_str = if msg.artist.is_empty() {
                    "YT Wave Music"
                } else {
                    msg.artist.as_str()
                };
                format!(
                    "{{\"cmd\":\"SET_ACTIVITY\",\"args\":{{\"pid\":{},\"activity\":{{\"type\":2,\"details\":{},\"state\":{},\"timestamps\":{{\"start\":{}}}}}}},\"nonce\":\"ytm-{}\"}}",
                    pid,
                    json_escape_str(&msg.title),
                    json_escape_str(state_str),
                    start,
                    now
                )
            } else {
                format!(
                    "{{\"cmd\":\"SET_ACTIVITY\",\"args\":{{\"pid\":{},\"activity\":null}},\"nonce\":\"ytm-clr\"}}",
                    pid
                )
            };

            let ok = if let Some(ref mut f) = self.pipe {
                Self::write_frame(f, 1, &payload).is_ok()
            } else {
                false
            };
            if ok {
                self.last_key = key;
            } else {
                self.pipe = None;
            }
        }

        pub fn clear(&mut self) {
            if let Some(ref mut f) = self.pipe {
                let pid = std::process::id();
                let payload = format!(
                    "{{\"cmd\":\"SET_ACTIVITY\",\"args\":{{\"pid\":{},\"activity\":null}},\"nonce\":\"ytm-exit\"}}",
                    pid
                );
                let _ = Self::write_frame(f, 1, &payload);
            }
            self.pipe = None;
        }
    }
}

#[cfg(windows)]
mod updater {
    use super::{extract_json_string, UserEvent};
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use tao::event_loop::EventLoopProxy;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const GITHUB_API_LATEST: &str =
        "https://api.github.com/repos/northywonder/yt-wave-music/releases/latest";

    fn parse_semver(v: &str) -> (u32, u32, u32) {
        let clean = v.trim().trim_start_matches(['v', 'V']);
        let mut parts = clean.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    }

    pub fn spawn_update_check(proxy: EventLoopProxy<UserEvent>, manual: bool) {
        std::thread::spawn(move || {
            let output = Command::new("curl.exe")
                .args([
                    "-sL",
                    "-m",
                    "10",
                    "-H",
                    "User-Agent: YT-Wave-Music-Updater",
                    "-H",
                    "Accept: application/vnd.github+json",
                    GITHUB_API_LATEST,
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();

            let Ok(out) = output else {
                if manual {
                    let _ = proxy.send_event(UserEvent::UpdateCheckResult {
                        status: "error",
                        version: String::new(),
                    });
                }
                return;
            };
            if !out.status.success() {
                if manual {
                    let _ = proxy.send_event(UserEvent::UpdateCheckResult {
                        status: "error",
                        version: String::new(),
                    });
                }
                return;
            }
            let body = String::from_utf8_lossy(&out.stdout);
            let Some(tag) = extract_json_string(&body, "tag_name") else {
                if manual {
                    let _ = proxy.send_event(UserEvent::UpdateCheckResult {
                        status: "error",
                        version: String::new(),
                    });
                }
                return;
            };
            let current = parse_semver(env!("CARGO_PKG_VERSION"));
            let remote = parse_semver(&tag);
            if remote <= current {
                if manual {
                    let _ = proxy.send_event(UserEvent::UpdateCheckResult {
                        status: "latest",
                        version: tag,
                    });
                }
                return;
            }

            // Find browser_download_url ending with YT-Wave-Music.exe (fallback: ytm-desktop.exe)
            // and extract GitHub's automatic SHA-256 digest if present
            let marker = "\"browser_download_url\":\"";
            let mut rest = body.as_ref();
            let mut exe_url: Option<String> = None;
            let mut exe_sha256: String = String::new();
            while let Some(idx) = rest.find(marker) {
                let before_slice = &rest[..idx];
                let after = &rest[idx + marker.len()..];
                if let Some(end) = after.find('"') {
                    let candidate = &after[..end];
                    let is_primary = candidate.ends_with("YT-Wave-Music.exe");
                    let is_fallback = candidate.ends_with("ytm-desktop.exe") && exe_url.is_none();
                    if is_primary || is_fallback {
                        exe_url = Some(candidate.to_string());
                        // Look for "digest":"sha256:<64hex>" within the same asset JSON object
                        let d_marker = "\"digest\":\"sha256:";
                        let search_start = before_slice.len().saturating_sub(600);
                        let window = &rest[search_start..idx];
                        if let Some(di) = window.rfind(d_marker) {
                            let da = &window[di + d_marker.len()..];
                            if let Some(de) = da.find('"') {
                                let h = &da[..de];
                                if h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()) {
                                    exe_sha256 = h.to_lowercase();
                                }
                            }
                        }
                        if is_primary {
                            break;
                        }
                    }
                    rest = &after[end + 1..];
                } else {
                    break;
                }
            }

            if let Some(url) = exe_url {
                let _ = proxy.send_event(UserEvent::UpdateAvailable {
                    version: tag.clone(),
                    url,
                    sha256: exe_sha256,
                });
                if manual {
                    let _ = proxy.send_event(UserEvent::UpdateCheckResult {
                        status: "available",
                        version: tag,
                    });
                }
            }
        });
    }

    fn file_sha256_hex(path: &std::path::Path) -> Option<String> {
        let out = Command::new("certutil.exe")
            .args(["-hashfile", path.to_str()?, "SHA256"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let clean = line.trim().replace(' ', "").to_lowercase();
            if clean.len() == 64 && clean.chars().all(|c| c.is_ascii_hexdigit()) {
                return Some(clean);
            }
        }
        None
    }

    pub fn download_and_install(url: &str, expected_sha256: &str) -> bool {
        let Ok(current_exe) = std::env::current_exe() else {
            return false;
        };
        let temp_exe = std::env::temp_dir().join("YT-Wave-Music-update.exe");
        let _ = std::fs::remove_file(&temp_exe);

        let dl = Command::new("curl.exe")
            .args([
                "-sL",
                "-m",
                "60",
                "-H",
                "User-Agent: YT-Wave-Music-Updater",
                "-o",
                temp_exe.to_str().unwrap_or(""),
                url,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status();

        let Ok(status) = dl else { return false };
        if !status.success() {
            let _ = std::fs::remove_file(&temp_exe);
            return false;
        }
        let Ok(meta) = std::fs::metadata(&temp_exe) else {
            let _ = std::fs::remove_file(&temp_exe);
            return false;
        };
        if meta.len() < 100_000 {
            let _ = std::fs::remove_file(&temp_exe);
            return false;
        }

        // Strictly require a valid 64-hex SHA-256 digest from GitHub Release API
        let expected = expected_sha256.trim().to_lowercase();
        if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
            let _ = std::fs::remove_file(&temp_exe);
            return false;
        }
        match file_sha256_hex(&temp_exe) {
            Some(actual) if actual == expected => {}
            _ => {
                let _ = std::fs::remove_file(&temp_exe);
                return false;
            }
        }

        let pid = std::process::id();
        let src = temp_exe.to_string_lossy().replace('\'', "''");
        let dst = current_exe.to_string_lossy().replace('\'', "''");
        let bak = format!("{}.bak", dst);
        let ps_cmd = format!(
            "Wait-Process -Id {} -Timeout 15 -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 300; try {{ if (Test-Path -LiteralPath '{}') {{ Copy-Item -LiteralPath '{}' -Destination '{}' -Force }}; Move-Item -LiteralPath '{}' -Destination '{}' -Force; Start-Process -LiteralPath '{}' }} catch {{ if (Test-Path -LiteralPath '{}') {{ Copy-Item -LiteralPath '{}' -Destination '{}' -Force; Start-Process -LiteralPath '{}' }} }}",
            pid, dst, dst, bak, src, dst, dst, bak, bak, dst, dst
        );

        Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .is_ok()
    }
}

#[cfg(windows)]
mod win_integration {
    use super::{AppSettings, HotkeysConfig, MediaMessage, UserEvent};
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    };
    use tao::event_loop::EventLoopProxy;
    use tao::platform::windows::WindowExtWindows;
    use tao::window::Window;
    use windows::{
        core::{w, HSTRING, PCWSTR},
        Foundation::{TypedEventHandler, Uri},
        Media::{
            MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls,
            SystemMediaTransportControlsButton,
            SystemMediaTransportControlsButtonPressedEventArgs,
        },
        Storage::Streams::RandomAccessStreamReference,
        Win32::{
            Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
            Graphics::Gdi::{
                CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER,
                BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC,
            },
            System::{
                Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
                LibraryLoader::GetModuleHandleW,
                WinRT::ISystemMediaTransportControlsInterop,
            },
            UI::{
                Input::KeyboardAndMouse::{
                    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL,
                    MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
                },
                Shell::{
                    ITaskbarList3, SetCurrentProcessExplicitAppUserModelID, Shell_NotifyIconW,
                    TaskbarList, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD,
                    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, THBF_ENABLED, THB_FLAGS, THB_ICON,
                    THB_TOOLTIP, THBN_CLICKED, THUMBBUTTON,
                },
                WindowsAndMessaging::{
                    AppendMenuW, CallWindowProcW, CreateIconIndirect, CreatePopupMenu,
                    DestroyIcon, DestroyMenu, GetCursorPos, LoadIconW, RegisterWindowMessageW,
                    SetForegroundWindow, SetMenuItemBitmaps, SetWindowLongPtrW, ShowWindow,
                    TrackPopupMenu, GWLP_WNDPROC, HICON, ICONINFO, MF_BYCOMMAND, MF_SEPARATOR,
                    MF_STRING, SIZE_MINIMIZED, SW_HIDE, SW_RESTORE, SW_SHOWNOACTIVATE,
                    TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP, WM_COMMAND, WM_HOTKEY,
                    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_SIZE, WNDPROC,
                },
            },
        },
    };

    const WM_TRAYICON: u32 = WM_APP + 100;
    const TRAY_ID: u32 = 1;

    const CMD_SHOW: usize = 2001;
    const CMD_PLAY_PAUSE: usize = 2002;
    const CMD_NEXT: usize = 2003;
    const CMD_PREV: usize = 2004;
    const CMD_SETTINGS: usize = 2005;
    const CMD_QUIT: usize = 2006;

    const THUMB_PREV: u32 = 1001;
    const THUMB_PLAY: u32 = 1002;
    const THUMB_NEXT: u32 = 1003;

    const HK_PLAY_PAUSE: i32 = 3001;
    const HK_NEXT: i32 = 3002;
    const HK_PREV: i32 = 3003;
    const HK_MUTE: i32 = 3004;
    const HK_MINI: i32 = 3005;

    fn parse_hotkey_combo(combo: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
        let trimmed = combo.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut mods = MOD_NOREPEAT;
        let mut vk: Option<u32> = None;
        for part in trimmed.split('+').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => mods |= MOD_CONTROL,
                "alt" => mods |= MOD_ALT,
                "shift" => mods |= MOD_SHIFT,
                "win" | "meta" | "super" => mods |= MOD_WIN,
                "space" => vk = Some(0x20),
                "enter" | "return" => vk = Some(0x0D),
                "tab" => vk = Some(0x09),
                "esc" | "escape" => vk = Some(0x1B),
                "backspace" => vk = Some(0x08),
                "delete" | "del" => vk = Some(0x2E),
                "insert" | "ins" => vk = Some(0x2D),
                "home" => vk = Some(0x24),
                "end" => vk = Some(0x23),
                "pageup" | "pgup" => vk = Some(0x21),
                "pagedown" | "pgdn" => vk = Some(0x22),
                "left" | "arrowleft" => vk = Some(0x25),
                "up" | "arrowup" => vk = Some(0x26),
                "right" | "arrowright" => vk = Some(0x27),
                "down" | "arrowdown" => vk = Some(0x28),
                "mediaplaypause" => vk = Some(0xB3),
                "mediatracknext" => vk = Some(0xB0),
                "mediatrackprevious" => vk = Some(0xB1),
                "mediastop" => vk = Some(0xB2),
                k if k.starts_with('f') && k.len() >= 2 && k.len() <= 3 => {
                    if let Ok(n) = k[1..].parse::<u32>() {
                        if (1..=24).contains(&n) {
                            vk = Some(0x6F + n);
                        }
                    }
                }
                k if k.len() == 1 => {
                    let b = k.as_bytes()[0].to_ascii_uppercase();
                    if b.is_ascii_alphanumeric() {
                        vk = Some(b as u32);
                    }
                }
                _ => {}
            }
        }
        vk.map(|code| (mods, code))
    }

    static ORIG_WNDPROC: OnceLock<isize> = OnceLock::new();
    static PROXY: OnceLock<Mutex<EventLoopProxy<UserEvent>>> = OnceLock::new();
    static TASKBAR_CREATED_MSG: OnceLock<u32> = OnceLock::new();
    static MINIMIZE_TO_TRAY: AtomicBool = AtomicBool::new(true);
    static LANG_IS_EN: AtomicBool = AtomicBool::new(false);

    struct Glyphs {
        prev: HICON,
        play: HICON,
        pause: HICON,
        next: HICON,
    }

    unsafe fn make_glyph_icon(draw: impl Fn(usize, usize) -> bool) -> HICON {
        const SIZE: i32 = 16;
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let color_bmp: HBITMAP =
            CreateDIBSection(HDC::default(), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
                .unwrap_or_default();
        if !bits.is_null() {
            let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (SIZE * SIZE) as usize);
            for y in 0..SIZE as usize {
                for x in 0..SIZE as usize {
                    pixels[y * SIZE as usize + x] = if draw(x, y) { 0xFFFFFFFF } else { 0x00000000 };
                }
            }
        }
        let mask_bmp = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let icon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color_bmp);
        let _ = DeleteObject(mask_bmp);
        icon
    }

    fn create_glyphs() -> Glyphs {
        unsafe {
            let prev = make_glyph_icon(|x, y| {
                // Left bar + left-pointing triangle
                if (3..=4).contains(&x) && (3..=12).contains(&y) {
                    return true;
                }
                let dy = (y as isize - 7).unsigned_abs();
                x >= 6 && x <= 12 && dy <= (x - 6) && y >= 3 && y <= 12
            });
            let next = make_glyph_icon(|x, y| {
                // Right bar + right-pointing triangle
                if (11..=12).contains(&x) && (3..=12).contains(&y) {
                    return true;
                }
                let dy = (y as isize - 7).unsigned_abs();
                x >= 3 && x <= 9 && dy <= (9 - x) && y >= 3 && y <= 12
            });
            let play = make_glyph_icon(|x, y| {
                let dy = (y as isize - 7).unsigned_abs();
                x >= 4 && x <= 12 && dy <= (12 - x) && y >= 3 && y <= 12
            });
            let pause = make_glyph_icon(|x, y| {
                y >= 3 && y <= 12 && ((x >= 4 && x <= 6) || (x >= 9 && x <= 11))
            });
            Glyphs { prev, play, pause, next }
        }
    }

    fn set_tooltip(buf: &mut [u16; 260], text: &str) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let len = wide.len().min(buf.len() - 1);
        buf[..len].copy_from_slice(&wide[..len]);
        buf[len] = 0;
    }

    pub fn ensure_single_instance() -> bool {
        #[link(name = "kernel32")]
        extern "system" {
            fn CreateMutexW(
                lp_mutex_attributes: *const std::ffi::c_void,
                b_initial_owner: i32,
                lp_name: *const u16,
            ) -> isize;
            fn GetLastError() -> u32;
        }
        #[link(name = "user32")]
        extern "system" {
            fn EnumWindows(
                lp_enum_func: extern "system" fn(isize, isize) -> i32,
                l_param: isize,
            ) -> i32;
            fn GetWindowTextW(h_wnd: isize, lp_string: *mut u16, n_max_count: i32) -> i32;
        }
        extern "system" fn enum_find_yt_wave(hwnd: isize, lparam: isize) -> i32 {
            let mut buf = [0u16; 256];
            let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), 256) };
            if len > 0 {
                let title = String::from_utf16_lossy(&buf[..len as usize]);
                if title.contains("YT Wave Music") {
                    unsafe {
                        let out = lparam as *mut isize;
                        *out = hwnd;
                    }
                    return 0; // stop
                }
            }
            1
        }
        const ERROR_ALREADY_EXISTS: u32 = 183;
        unsafe {
            let name: Vec<u16> = "Local\\YTMusicWaveSingleInstance\0".encode_utf16().collect();
            let handle = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
            if handle != 0 && GetLastError() == ERROR_ALREADY_EXISTS {
                let mut found: isize = 0;
                EnumWindows(enum_find_yt_wave, &mut found as *mut isize as isize);
                if found != 0 {
                    let hwnd = HWND(found as _);
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
                return false;
            }
        }
        true
    }

    pub fn trim_working_set() {
        #[repr(C)]
        struct ProcessEntry32W {
            dw_size: u32,
            cnt_usage: u32,
            th32_process_id: u32,
            th32_default_heap_id: usize,
            th32_module_id: u32,
            cnt_threads: u32,
            th32_parent_process_id: u32,
            pc_pri_class_base: i32,
            dw_flags: u32,
            sz_exe_file: [u16; 260],
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> isize;
            fn GetCurrentProcessId() -> u32;
            fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> isize;
            fn CloseHandle(h_object: isize) -> i32;
            fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> isize;
            fn Process32FirstW(h_snapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
            fn Process32NextW(h_snapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
            fn SetProcessWorkingSetSize(
                h_process: isize,
                dw_minimum_working_set_size: usize,
                dw_maximum_working_set_size: usize,
            ) -> i32;
        }
        const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
        const PROCESS_SET_QUOTA: u32 = 0x0100;
        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
        unsafe {
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);

            // Also trim child WebView2 (msedgewebview2.exe) processes belonging to this app
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == -1 || snap == 0 {
                return;
            }
            let my_pid = GetCurrentProcessId();
            let mut entries: Vec<(u32, u32)> = Vec::new();
            let mut pe = ProcessEntry32W {
                dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
                cnt_usage: 0,
                th32_process_id: 0,
                th32_default_heap_id: 0,
                th32_module_id: 0,
                cnt_threads: 0,
                th32_parent_process_id: 0,
                pc_pri_class_base: 0,
                dw_flags: 0,
                sz_exe_file: [0u16; 260],
            };
            if Process32FirstW(snap, &mut pe) != 0 {
                loop {
                    entries.push((pe.th32_process_id, pe.th32_parent_process_id));
                    if Process32NextW(snap, &mut pe) == 0 {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);

            let mut target_pids = std::collections::HashSet::new();
            target_pids.insert(my_pid);
            // Collect direct children and grandchildren (browser -> renderer/gpu/utility)
            for _ in 0..3 {
                let mut added = false;
                for &(pid, ppid) in &entries {
                    if target_pids.contains(&ppid) && target_pids.insert(pid) {
                        added = true;
                    }
                }
                if !added {
                    break;
                }
            }
            for pid in target_pids {
                if pid == my_pid {
                    continue;
                }
                let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if h != 0 {
                    let _ = SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
                    let _ = CloseHandle(h);
                }
            }
        }
    }

    pub fn set_app_user_model_id() {
        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(w!("YTMusic.Desktop"));
        }
    }

    pub fn set_start_with_windows(enabled: bool) {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let key = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
        if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let val = format!("\"{}\"", exe.to_string_lossy());
                let _ = Command::new("reg.exe")
                    .args(["add", key, "/v", "YTMusicWave", "/t", "REG_SZ", "/d", &val, "/f"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status();
            }
        } else {
            let _ = Command::new("reg.exe")
                .args(["delete", key, "/v", "YTMusicWave", "/f"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
    }

    pub fn update_settings_flags(s: &AppSettings) {
        MINIMIZE_TO_TRAY.store(s.minimize_to_tray, Ordering::Relaxed);
        LANG_IS_EN.store(s.lang == "en", Ordering::Relaxed);
    }

    pub fn show_and_focus(window: &Window) {
        unsafe {
            let hwnd = HWND(window.hwnd() as _);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }

    pub fn apply_rounded_corners(window: &Window) {
        #[link(name = "dwmapi")]
        extern "system" {
            fn DwmSetWindowAttribute(
                hwnd: isize,
                dw_attribute: u32,
                pv_attribute: *const std::ffi::c_void,
                cb_attribute: u32,
            ) -> i32;
        }
        const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
        const DWMWCP_ROUND: u32 = 2;
        const DWMWA_BORDER_COLOR: u32 = 34;
        const BORDER_COLORREF: u32 = 0x00262220; // subtle dark slate border (BGR)
        unsafe {
            let hwnd = window.hwnd() as isize;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &DWMWCP_ROUND as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &BORDER_COLORREF as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }

    pub fn show_no_activate(window: &Window) {
        unsafe {
            let hwnd = HWND(window.hwnd() as _);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub fn hide_to_tray(window: &Window) {
        unsafe {
            let hwnd = HWND(window.hwnd() as _);
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        trim_working_set();
    }

    pub struct NativeIntegration {
        hwnd: HWND,
        smtc: Option<SystemMediaTransportControls>,
        taskbar: Option<ITaskbarList3>,
        glyphs: Glyphs,
        thumb_added: bool,
        last_thumb_url: String,
        last_tooltip: String,
        last_battery_tip: String,
        last_playing: Option<bool>,
    }

    impl NativeIntegration {
        pub fn new(window: &Window, proxy: EventLoopProxy<UserEvent>) -> Self {
            let hwnd = HWND(window.hwnd() as _);
            let _ = PROXY.set(Mutex::new(proxy.clone()));

            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }

            // Register TaskbarButtonCreated message
            let tb_msg = unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) };
            let _ = TASKBAR_CREATED_MSG.set(tb_msg);

            // Subclass window procedure
            unsafe {
                let prev = SetWindowLongPtrW(
                    hwnd,
                    GWLP_WNDPROC,
                    custom_wndproc as *const () as isize,
                );
                let _ = ORIG_WNDPROC.set(prev);
            }

            // Add System Tray Icon
            Self::add_tray_icon(hwnd);

            // Create Taskbar interface
            let taskbar: Option<ITaskbarList3> =
                unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER).ok() };
            if let Some(ref tb) = taskbar {
                unsafe {
                    let _ = tb.HrInit();
                }
            }

            let glyphs = create_glyphs();

            // Initialize Native SMTC
            let smtc = Self::init_smtc(hwnd, proxy);

            let mut inst = Self {
                hwnd,
                smtc,
                taskbar,
                glyphs,
                thumb_added: false,
                last_thumb_url: String::new(),
                last_tooltip: String::new(),
                last_battery_tip: String::new(),
                last_playing: None,
            };
            inst.ensure_thumb_buttons(false);
            let _ = inst.apply_hotkeys(&HotkeysConfig::default());
            inst
        }

        fn add_tray_icon(hwnd: HWND) {
            unsafe {
                let hmod = GetModuleHandleW(None).unwrap_or_default();
                let hicon = LoadIconW(hmod, PCWSTR(1 as *const u16)).unwrap_or_default();
                let mut nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: TRAY_ID,
                    uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                    uCallbackMessage: WM_TRAYICON,
                    hIcon: hicon,
                    ..Default::default()
                };
                let tip: Vec<u16> = "YT Wave Music".encode_utf16().collect();
                for (i, c) in tip.iter().take(nid.szTip.len() - 1).enumerate() {
                    nid.szTip[i] = *c;
                }
                let _ = Shell_NotifyIconW(NIM_ADD, &nid);
            }
        }

        pub fn reregister_shell_ui(&mut self) {
            Self::add_tray_icon(self.hwnd);
            self.thumb_added = false;
            let playing = self.last_playing.unwrap_or(false);
            self.ensure_thumb_buttons(playing);
        }

        pub fn apply_hotkeys(&self, cfg: &HotkeysConfig) -> Vec<&'static str> {
            let mut failed = Vec::new();
            unsafe {
                for id in [HK_PLAY_PAUSE, HK_NEXT, HK_PREV, HK_MUTE, HK_MINI] {
                    let _ = UnregisterHotKey(self.hwnd, id);
                }
                let is_en = LANG_IS_EN.load(Ordering::Relaxed);
                let entries = if is_en {
                    [
                        (HK_PLAY_PAUSE, "Play/Pause", cfg.play_pause.as_str()),
                        (HK_NEXT, "Next", cfg.next.as_str()),
                        (HK_PREV, "Previous", cfg.prev.as_str()),
                        (HK_MUTE, "Mute", cfg.mute.as_str()),
                        (HK_MINI, "Mini-Player", cfg.mini.as_str()),
                    ]
                } else {
                    [
                        (HK_PLAY_PAUSE, "Oynat/Duraklat", cfg.play_pause.as_str()),
                        (HK_NEXT, "Sonraki", cfg.next.as_str()),
                        (HK_PREV, "Önceki", cfg.prev.as_str()),
                        (HK_MUTE, "Sessiz", cfg.mute.as_str()),
                        (HK_MINI, "Mini Oynatıcı", cfg.mini.as_str()),
                    ]
                };
                for (id, label, combo) in entries {
                    if let Some((mods, vk)) = parse_hotkey_combo(combo) {
                        if RegisterHotKey(self.hwnd, id, mods, vk).is_err() {
                            failed.push(label);
                        }
                    }
                }
            }
            failed
        }

        fn init_smtc(
            hwnd: HWND,
            proxy: EventLoopProxy<UserEvent>,
        ) -> Option<SystemMediaTransportControls> {
            let interop: ISystemMediaTransportControlsInterop = windows::core::factory::<
                SystemMediaTransportControls,
                ISystemMediaTransportControlsInterop,
            >()
            .ok()?;
            let controls: SystemMediaTransportControls =
                unsafe { interop.GetForWindow(hwnd).ok()? };

            let _ = controls.SetIsEnabled(true);
            let _ = controls.SetIsPlayEnabled(true);
            let _ = controls.SetIsPauseEnabled(true);
            let _ = controls.SetIsNextEnabled(true);
            let _ = controls.SetIsPreviousEnabled(true);
            let _ = controls.SetPlaybackStatus(MediaPlaybackStatus::Stopped);

            let handler = TypedEventHandler::<
                SystemMediaTransportControls,
                SystemMediaTransportControlsButtonPressedEventArgs,
            >::new(move |_, args| {
                if let Some(args) = args {
                    if let Ok(button) = args.Button() {
                        let cmd = match button {
                            SystemMediaTransportControlsButton::Play
                            | SystemMediaTransportControlsButton::Pause => {
                                Some("document.querySelector('#play-pause-button')?.click();")
                            }
                            SystemMediaTransportControlsButton::Next => {
                                Some("document.querySelector('.next-button')?.click();")
                            }
                            SystemMediaTransportControlsButton::Previous => {
                                Some("document.querySelector('.previous-button')?.click();")
                            }
                            _ => None,
                        };
                        if let Some(script) = cmd {
                            let _ = proxy.send_event(UserEvent::MediaCommand(script));
                        }
                    }
                }
                Ok(())
            });

            let _ = controls.ButtonPressed(&handler);
            Some(controls)
        }

        pub fn refresh_thumb_buttons(&mut self) {
            let playing = self.last_playing.unwrap_or(false);
            self.ensure_thumb_buttons(playing);
        }

        pub fn ensure_thumb_buttons(&mut self, is_playing: bool) {
            if let Some(ref tb) = self.taskbar {
                let mut buttons = [
                    THUMBBUTTON {
                        dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                        iId: THUMB_PREV,
                        hIcon: self.glyphs.prev,
                        dwFlags: THBF_ENABLED,
                        ..Default::default()
                    },
                    THUMBBUTTON {
                        dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                        iId: THUMB_PLAY,
                        hIcon: if is_playing {
                            self.glyphs.pause
                        } else {
                            self.glyphs.play
                        },
                        dwFlags: THBF_ENABLED,
                        ..Default::default()
                    },
                    THUMBBUTTON {
                        dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                        iId: THUMB_NEXT,
                        hIcon: self.glyphs.next,
                        dwFlags: THBF_ENABLED,
                        ..Default::default()
                    },
                ];
                let is_en = LANG_IS_EN.load(Ordering::Relaxed);
                set_tooltip(&mut buttons[0].szTip, if is_en { "Previous" } else { "Önceki" });
                set_tooltip(
                    &mut buttons[1].szTip,
                    if is_playing {
                        if is_en { "Pause" } else { "Duraklat" }
                    } else if is_en {
                        "Play"
                    } else {
                        "Oynat"
                    },
                );
                set_tooltip(&mut buttons[2].szTip, if is_en { "Next" } else { "Sonraki" });

                unsafe {
                    if !self.thumb_added {
                        if tb.ThumbBarAddButtons(self.hwnd, &buttons).is_ok() {
                            self.thumb_added = true;
                        }
                    } else {
                        let _ = tb.ThumbBarUpdateButtons(self.hwnd, &buttons);
                    }
                }
            }
        }

        pub fn update_battery_tooltip(&mut self, bat: Option<&str>) {
            self.last_battery_tip = bat.unwrap_or("").to_string();
        }

        pub fn update_media(&mut self, msg: &MediaMessage) {
            if self.last_playing != Some(msg.is_playing) {
                self.last_playing = Some(msg.is_playing);
                self.ensure_thumb_buttons(msg.is_playing);
            }

            // Update System Tray tooltip only when song, artist, or battery text actually changed
            let base_tip = if !msg.title.is_empty() && !msg.artist.is_empty() {
                format!("{} - {}", msg.title, msg.artist)
            } else if !msg.title.is_empty() {
                msg.title.clone()
            } else {
                "YT Wave Music".to_string()
            };
            let tip_text = if !self.last_battery_tip.is_empty() {
                format!("{}\n{}", base_tip, self.last_battery_tip)
            } else {
                base_tip
            };
            if tip_text != self.last_tooltip {
                self.last_tooltip = tip_text.clone();
                unsafe {
                    let mut nid = NOTIFYICONDATAW {
                        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                        hWnd: self.hwnd,
                        uID: TRAY_ID,
                        uFlags: NIF_TIP,
                        ..Default::default()
                    };
                    let wide: Vec<u16> = tip_text.encode_utf16().collect();
                    let len = wide.len().min(nid.szTip.len() - 1);
                    nid.szTip[..len].copy_from_slice(&wide[..len]);
                    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                }
            }

            if let Some(ref controls) = self.smtc {
                let status = if msg.title.is_empty() {
                    MediaPlaybackStatus::Stopped
                } else if msg.is_playing {
                    MediaPlaybackStatus::Playing
                } else {
                    MediaPlaybackStatus::Paused
                };
                let _ = controls.SetPlaybackStatus(status);

                if let Ok(updater) = controls.DisplayUpdater() {
                    let _ = updater.SetType(MediaPlaybackType::Music);
                    if let Ok(props) = updater.MusicProperties() {
                        let safe_title = if msg.title.is_empty() {
                            "YT Wave Music"
                        } else {
                            msg.title.as_str()
                        };
                        let _ = props.SetTitle(&HSTRING::from(safe_title));
                        let _ = props.SetArtist(&HSTRING::from(msg.artist.as_str()));
                        let _ = props.SetAlbumTitle(&HSTRING::from(msg.album.as_str()));
                    }

                    if msg.thumbnail.starts_with("https://")
                        && msg.thumbnail != self.last_thumb_url
                    {
                        if let Ok(uri) = Uri::CreateUri(&HSTRING::from(msg.thumbnail.as_str())) {
                            if let Ok(stream_ref) =
                                RandomAccessStreamReference::CreateFromUri(&uri)
                            {
                                let _ = updater.SetThumbnail(&stream_ref);
                                self.last_thumb_url = msg.thumbnail.clone();
                            }
                        }
                    }

                    let _ = updater.Update();
                }
            }
        }

        pub fn show_tray_hint_once(&self) {
            let flag_path = super::data_dir()
                .parent()
                .map(|p| p.join("tray_hint_shown"))
                .unwrap_or_else(|| std::path::PathBuf::from("tray_hint_shown"));
            if flag_path.exists() {
                return;
            }
            let _ = std::fs::write(&flag_path, b"1");

            let is_en = LANG_IS_EN.load(Ordering::Relaxed);
            let title = "YT Wave Music";
            let body = if is_en {
                "Minimized to the system tray. Playback continues in the background — you can disable this in Settings."
            } else {
                "Uygulama sistem tepsisine küçültüldü. Arka planda çalmaya devam eder — bu ayarı Ayarlar'dan kapatabilirsiniz."
            };
            unsafe {
                let mut nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: TRAY_ID,
                    uFlags: NIF_INFO,
                    dwInfoFlags: NIIF_INFO,
                    ..Default::default()
                };
                let t_wide: Vec<u16> = title.encode_utf16().collect();
                let t_len = t_wide.len().min(nid.szInfoTitle.len() - 1);
                nid.szInfoTitle[..t_len].copy_from_slice(&t_wide[..t_len]);
                let b_wide: Vec<u16> = body.encode_utf16().collect();
                let b_len = b_wide.len().min(nid.szInfo.len() - 1);
                nid.szInfo[..b_len].copy_from_slice(&b_wide[..b_len]);
                let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        }

        pub fn cleanup(&self) {
            unsafe {
                for id in [HK_PLAY_PAUSE, HK_NEXT, HK_PREV, HK_MUTE, HK_MINI] {
                    let _ = UnregisterHotKey(self.hwnd, id);
                }
                let nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: TRAY_ID,
                    ..Default::default()
                };
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                for hicon in [self.glyphs.prev, self.glyphs.play, self.glyphs.pause, self.glyphs.next] {
                    if !hicon.is_invalid() {
                        let _ = DestroyIcon(hicon);
                    }
                }
            }
        }
    }

    fn send_event(ev: UserEvent) {
        if let Some(lock) = PROXY.get() {
            if let Ok(proxy) = lock.lock() {
                let _ = proxy.send_event(ev);
            }
        }
    }

    unsafe fn make_menu_bitmap(draw: impl Fn(usize, usize) -> bool) -> HBITMAP {
        const SIZE: i32 = 16;
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let bmp: HBITMAP =
            CreateDIBSection(HDC::default(), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
                .unwrap_or_default();
        if !bits.is_null() {
            let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (SIZE * SIZE) as usize);
            // Crisp dark-neutral icon with premultiplied alpha for light/dark Win32 menus
            for y in 0..SIZE as usize {
                for x in 0..SIZE as usize {
                    pixels[y * SIZE as usize + x] = if draw(x, y) { 0xFFEAEAEA } else { 0x00000000 };
                }
            }
        }
        bmp
    }

    unsafe fn show_tray_menu(hwnd: HWND) {
        let Ok(menu) = CreatePopupMenu() else { return };
        if LANG_IS_EN.load(Ordering::Relaxed) {
            let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW, w!("Show / Open"));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(menu, MF_STRING, CMD_PLAY_PAUSE, w!("Play / Pause"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_PREV, w!("Previous Track"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_NEXT, w!("Next Track"));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(menu, MF_STRING, CMD_SETTINGS, w!("Settings"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT, w!("Quit"));
        } else {
            let _ = AppendMenuW(menu, MF_STRING, CMD_SHOW, w!("Göster / Aç"));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(menu, MF_STRING, CMD_PLAY_PAUSE, w!("Oynat / Duraklat"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_PREV, w!("Önceki Şarkı"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_NEXT, w!("Sonraki Şarkı"));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(menu, MF_STRING, CMD_SETTINGS, w!("Ayarlar"));
            let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT, w!("Çıkış"));
        }

        // Crisp, pixel-aligned native Win32 16x16 menu bitmaps
        let bmp_show = make_menu_bitmap(|x, y| {
            // Clean window frame icon
            (x >= 2 && x <= 13 && (y == 3 || y == 4 || y == 12))
                || (y >= 3 && y <= 12 && (x == 2 || x == 13))
        });
        let bmp_play = make_menu_bitmap(|x, y| {
            let dy = (y as isize - 7).unsigned_abs();
            x >= 4 && x <= 12 && dy <= (12 - x) && y >= 3 && y <= 12
        });
        let bmp_prev = make_menu_bitmap(|x, y| {
            if (3..=4).contains(&x) && (3..=12).contains(&y) {
                return true;
            }
            let dy = (y as isize - 7).unsigned_abs();
            x >= 6 && x <= 12 && dy <= (x - 6) && y >= 3 && y <= 12
        });
        let bmp_next = make_menu_bitmap(|x, y| {
            if (11..=12).contains(&x) && (3..=12).contains(&y) {
                return true;
            }
            let dy = (y as isize - 7).unsigned_abs();
            x >= 3 && x <= 9 && dy <= (9 - x) && y >= 3 && y <= 12
        });
        let bmp_settings = make_menu_bitmap(|x, y| {
            let dx = x as f32 - 7.5;
            let dy = y as f32 - 7.5;
            let dist = (dx * dx + dy * dy).sqrt();
            (dist >= 2.2 && dist <= 4.3)
                || (dist >= 4.3 && dist <= 6.2 && ((dx.abs() < 1.3) || (dy.abs() < 1.3)))
        });
        let bmp_quit = make_menu_bitmap(|x, y| {
            if !(3..=12).contains(&x) || !(3..=12).contains(&y) {
                return false;
            }
            let d1 = (x as isize - y as isize).unsigned_abs();
            let d2 = (x as isize + y as isize - 15).unsigned_abs();
            d1 <= 1 || d2 <= 1
        });

        let pairs = [
            (CMD_SHOW as u32, bmp_show),
            (CMD_PLAY_PAUSE as u32, bmp_play),
            (CMD_PREV as u32, bmp_prev),
            (CMD_NEXT as u32, bmp_next),
            (CMD_SETTINGS as u32, bmp_settings),
            (CMD_QUIT as u32, bmp_quit),
        ];
        for (cmd, bmp) in pairs {
            let _ = SetMenuItemBitmaps(menu, cmd, MF_BYCOMMAND, bmp, bmp);
        }

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, None);
        let _ = DestroyMenu(menu);
        for (_, bmp) in pairs {
            let _ = DeleteObject(bmp);
        }
    }

    unsafe extern "system" fn custom_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if let Some(&tb_msg) = TASKBAR_CREATED_MSG.get() {
            if tb_msg != 0 && msg == tb_msg {
                send_event(UserEvent::ReRegisterShell);
                return LRESULT(0);
            }
        }

        if msg == WM_HOTKEY {
            match wparam.0 as i32 {
                HK_PLAY_PAUSE => send_event(UserEvent::MediaCommand(
                    "document.querySelector('#play-pause-button')?.click();",
                )),
                HK_NEXT => send_event(UserEvent::MediaCommand(
                    "document.querySelector('.next-button')?.click();",
                )),
                HK_PREV => send_event(UserEvent::MediaCommand(
                    "document.querySelector('.previous-button')?.click();",
                )),
                HK_MUTE => send_event(UserEvent::MediaCommand(
                    "document.querySelector('.volume')?.click();",
                )),
                HK_MINI => send_event(UserEvent::ToggleMiniPlayer),
                _ => {}
            }
            return LRESULT(0);
        }

        if msg == WM_SIZE && wparam.0 == SIZE_MINIMIZED as usize {
            if MINIMIZE_TO_TRAY.load(Ordering::Relaxed) {
                send_event(UserEvent::HideToTray);
                return LRESULT(0);
            }
        }

        if msg == WM_TRAYICON {
            let ev = (lparam.0 & 0xFFFF) as u32;
            if ev == WM_LBUTTONUP {
                send_event(UserEvent::ToggleMiniPlayer);
            } else if ev == WM_LBUTTONDBLCLK {
                // Handled by the clean 3-state toggle on WM_LBUTTONUP to avoid
                // double-click immediately hiding the restored window.
            } else if ev == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            return LRESULT(0);
        }

        if msg == WM_COMMAND {
            let id = (wparam.0 & 0xFFFF) as u32;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if code == THBN_CLICKED {
                match id {
                    THUMB_PREV => send_event(UserEvent::MediaCommand(
                        "document.querySelector('.previous-button')?.click();",
                    )),
                    THUMB_PLAY => send_event(UserEvent::MediaCommand(
                        "document.querySelector('#play-pause-button')?.click();",
                    )),
                    THUMB_NEXT => send_event(UserEvent::MediaCommand(
                        "document.querySelector('.next-button')?.click();",
                    )),
                    _ => {}
                }
                return LRESULT(0);
            } else if code == 0 {
                match id as usize {
                    CMD_SHOW => send_event(UserEvent::ShowWindow),
                    CMD_PLAY_PAUSE => send_event(UserEvent::MediaCommand(
                        "document.querySelector('#play-pause-button')?.click();",
                    )),
                    CMD_PREV => send_event(UserEvent::MediaCommand(
                        "document.querySelector('.previous-button')?.click();",
                    )),
                    CMD_NEXT => send_event(UserEvent::MediaCommand(
                        "document.querySelector('.next-button')?.click();",
                    )),
                    CMD_SETTINGS => send_event(UserEvent::OpenSettings),
                    CMD_QUIT => send_event(UserEvent::QuitApp),
                    _ => {}
                }
            }
        }

        if let Some(&orig) = ORIG_WNDPROC.get() {
            let proc: WNDPROC = std::mem::transmute(orig);
            CallWindowProcW(proc, hwnd, msg, wparam, lparam)
        } else {
            LRESULT(0)
        }
    }
}

fn main() -> wry::Result<()> {
    #[cfg(windows)]
    {
        if !win_integration::ensure_single_instance() {
            return Ok(());
        }
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            concat!(
                "--disable-features=HardwareMediaKeyHandling,MediaRouter,Translate,OptimizationHints,AutofillServerCommunication ",
                "--disable-extensions ",
                "--disable-background-networking ",
                "--disable-component-update ",
                "--disable-default-apps ",
                "--disable-sync ",
                "--disable-translate ",
                "--disable-breakpad ",
                "--no-default-browser-check ",
                "--disable-gpu ",
                "--disable-software-rasterizer ",
                "--enable-low-end-device-mode ",
                "--disk-cache-size=33554432 ",
                "--js-flags=--max-old-space-size=160 ",
                "--renderer-process-limit=1"
            ),
        );
        win_integration::set_app_user_model_id();
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window_icon = Icon::from_rgba(WINDOW_ICON_RGBA.to_vec(), 64, 64).ok();

    let window = WindowBuilder::new()
        .with_title("YT Wave Music")
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(1000.0, 660.0))
        .with_theme(Some(Theme::Dark))
        .with_window_icon(window_icon)
        .build(&event_loop)
        .expect("Failed to create window");

    #[cfg(windows)]
    let mut win_int = win_integration::NativeIntegration::new(&window, proxy.clone());

    #[cfg(windows)]
    let mut rpc = discord_rpc::DiscordRpc::new();

    let mut settings = AppSettings::default();

    let user_data_dir = data_dir();
    let _ = std::fs::create_dir_all(&user_data_dir);
    let mut web_context = WebContext::new(Some(user_data_dir));

    let init_script = build_init_script();

    let mini_window = WindowBuilder::new()
        .with_title("YT Music Mini")
        .with_inner_size(LogicalSize::new(388.0, 152.0))
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true)
        .with_visible(false)
        .with_skip_taskbar(true)
        .with_theme(Some(Theme::Dark))
        .build(&event_loop)
        .expect("Failed to create mini player window");

    #[cfg(windows)]
    win_integration::apply_rounded_corners(&mini_window);

    let main_id = window.id();

    let mini_proxy = proxy.clone();
    let mini_webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_html(MINI_PLAYER_HTML)
        .with_background_color((14, 14, 19, 255))
        .with_ipc_handler(move |req| {
            if let Some(ev) = parse_ipc_message(req.body()) {
                let _ = mini_proxy.send_event(ev);
            }
        })
        .build(&mini_window)?;

    let main_proxy_for_timer = proxy.clone();
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_url("https://music.youtube.com")
        .with_background_color((11, 11, 14, 255))
        .with_initialization_script(&init_script)
        .with_ipc_handler(move |req| {
            if let Some(ev) = parse_ipc_message(req.body()) {
                let _ = proxy.send_event(ev);
            }
        })
        .build(&window)?;

    let mut mini_visible = false;
    let mut last_track_title = String::new();
    let mut auto_hide_at: Option<std::time::Instant> = None;
    let mut notify_gen: u64 = 0;
    let mut pending_update: Option<(String, String, String)> = None;
    let mut last_battery_info: Option<(String, String, i32)> = None;
    let mut last_audio_devices: Vec<(String, String, bool)> = Vec::new();
    let mut pro_active = false;
    let mut was_hidden = false;
    let mut was_mini_hidden = false;
    let mut pro_key_cached = String::new();
    let pro_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let audio_cache: std::sync::Arc<std::sync::Mutex<Vec<(String, String, bool)>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    #[cfg(windows)]
    updater::spawn_update_check(main_proxy_for_timer.clone(), false);

    #[cfg(windows)]
    audio_devices::spawn_audio_device_watcher(main_proxy_for_timer.clone(), audio_cache.clone());

    #[cfg(windows)]
    bt_battery::spawn_battery_poll(
        main_proxy_for_timer.clone(),
        pro_flag.clone(),
        audio_cache.clone(),
    );

    #[cfg(windows)]
    pro_license::spawn_verify_startup(main_proxy_for_timer.clone());

    #[cfg(windows)]
    {
        let trim_proxy = main_proxy_for_timer.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            if trim_proxy.send_event(UserEvent::TrimTray).is_err() {
                break;
            }
        });
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } if window_id == main_id => {
                if settings.close_to_tray {
                    #[cfg(windows)]
                    {
                        win_integration::hide_to_tray(&window);
                        win_int.show_tray_hint_once();
                    }
                } else {
                    let _ = webview.evaluate_script("window.__ytmMarkOffline && window.__ytmMarkOffline();");
                    #[cfg(windows)]
                    {
                        rpc.clear();
                        win_int.cleanup();
                    }
                    *control_flow = ControlFlow::Exit;
                }
            }

            Event::UserEvent(UserEvent::MediaUpdate(msg)) => {
                if !msg.window_title.is_empty() {
                    window.set_title(&msg.window_title);
                }
                #[cfg(windows)]
                {
                    win_int.update_media(&msg);
                    rpc.update(&msg);
                }

                let mini_json = format!(
                    "{{\"title\":{},\"artist\":{},\"thumbnail\":{},\"is_playing\":{},\"current_time\":{},\"duration\":{}}}",
                    json_escape_str(&msg.title),
                    json_escape_str(&msg.artist),
                    json_escape_str(&msg.thumbnail),
                    if msg.is_playing { "true" } else { "false" },
                    msg.current_time,
                    msg.duration
                );
                let _ = mini_webview.evaluate_script(&format!(
                    "window.__updateMini && window.__updateMini({});",
                    mini_json
                ));

                // Show 3-second non-intrusive popup when track changes in background
                if !msg.title.is_empty() && msg.title != last_track_title {
                    let was_initial = last_track_title.is_empty();
                    last_track_title = msg.title.clone();
                    if !was_initial
                        && settings.track_notify
                        && !window.is_visible()
                        && !mini_visible
                    {
                        if let Some(monitor) = window.current_monitor() {
                            let size = monitor.size();
                            let pos = monitor.position();
                            let win_size = mini_window.outer_size();
                            let x = pos.x + size.width as i32 - win_size.width as i32 - 16;
                            let y = pos.y + size.height as i32 - win_size.height as i32 - 60;
                            mini_window.set_outer_position(PhysicalPosition::new(x, y));
                        }
                        let _ = mini_webview.evaluate_script(&format!(
                            "window.__setMiniAccent && window.__setMiniAccent({}); window.__setMiniLang && window.__setMiniLang({}); window.__setMiniMode && window.__setMiniMode('toast');",
                            json_escape_str(&settings.accent),
                            json_escape_str(&settings.lang)
                        ));
                        #[cfg(windows)]
                        win_integration::show_no_activate(&mini_window);
                        auto_hide_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(3));
                        notify_gen = notify_gen.wrapping_add(1);
                        let gen = notify_gen;
                        let p = main_proxy_for_timer.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(std::time::Duration::from_millis(3100));
                            let _ = p.send_event(UserEvent::CheckAutoHide(gen));
                        });
                    }
                }
            }
            Event::UserEvent(UserEvent::CheckAutoHide(gen)) => {
                if gen == notify_gen {
                    if let Some(deadline) = auto_hide_at {
                        if std::time::Instant::now() >= deadline && !mini_visible {
                            #[cfg(windows)]
                            win_integration::hide_to_tray(&mini_window);
                            mini_window.set_visible(false);
                            auto_hide_at = None;
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::ReRegisterShell) => {
                #[cfg(windows)]
                win_int.reregister_shell_ui();
            }
            Event::UserEvent(UserEvent::UpdateAvailable { version, url, sha256 }) => {
                pending_update = Some((version.clone(), url, sha256));
                if pro_active {
                    let _ = webview.evaluate_script(&format!(
                        "window.__ytmShowUpdate && window.__ytmShowUpdate({});",
                        json_escape_str(&version)
                    ));
                }
            }
            Event::UserEvent(UserEvent::CheckUpdateNow) => {
                if pro_active {
                    #[cfg(windows)]
                    updater::spawn_update_check(main_proxy_for_timer.clone(), true);
                } else {
                    let _ = webview.evaluate_script(
                        "window.__ytmUpdateCheckStatus && window.__ytmUpdateCheckStatus('pro_required', '');",
                    );
                }
            }
            Event::UserEvent(UserEvent::UpdateCheckResult { status, version }) => {
                let _ = webview.evaluate_script(&format!(
                    "window.__ytmUpdateCheckStatus && window.__ytmUpdateCheckStatus({}, {});",
                    json_escape_str(status),
                    json_escape_str(&version)
                ));
            }
            Event::UserEvent(UserEvent::AmbientColor(color)) => {
                let _ = mini_webview.evaluate_script(&format!(
                    "window.__setMiniAmbient && window.__setMiniAmbient({});",
                    json_escape_str(&color)
                ));
            }
            Event::UserEvent(UserEvent::BatteryUpdate(info)) => {
                last_battery_info = info.clone();
                let effective = if pro_active { info } else { None };
                let (js, mini_js) = match effective {
                    Some((tooltip, label, pct)) => {
                        #[cfg(windows)]
                        win_int.update_battery_tooltip(Some(&tooltip));
                        (
                            format!(
                                "window.__ytmSetBattery && window.__ytmSetBattery({}, {}, {});",
                                json_escape_str(&tooltip),
                                json_escape_str(&label),
                                pct
                            ),
                            format!(
                                "window.__setMiniBattery && window.__setMiniBattery({}, {}, {});",
                                json_escape_str(&tooltip),
                                json_escape_str(&label),
                                pct
                            ),
                        )
                    }
                    None => {
                        #[cfg(windows)]
                        win_int.update_battery_tooltip(None);
                        (
                            "window.__ytmSetBattery && window.__ytmSetBattery('', '', -1);".to_string(),
                            "window.__setMiniBattery && window.__setMiniBattery('', '', -1);".to_string(),
                        )
                    }
                };
                let _ = webview.evaluate_script(&js);
                let _ = mini_webview.evaluate_script(&mini_js);
            }
            Event::UserEvent(UserEvent::AudioDevices(devices)) => {
                last_audio_devices = devices.clone();
                let mut arr = String::from("[");
                for (i, (id, name, is_def)) in devices.iter().enumerate() {
                    if i > 0 {
                        arr.push(',');
                    }
                    arr.push_str(&format!(
                        "{{\"id\":{},\"name\":{},\"active\":{}}}",
                        json_escape_str(id),
                        json_escape_str(name),
                        if *is_def { "true" } else { "false" }
                    ));
                }
                arr.push(']');
                let js = format!("window.__ytmSetAudioDevices && window.__ytmSetAudioDevices({});", arr);
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(UserEvent::UiReady) => {
                #[cfg(windows)]
                {
                    let devices = if last_audio_devices.is_empty() {
                        audio_devices::list_output_devices()
                    } else {
                        last_audio_devices.clone()
                    };
                    let _ = main_proxy_for_timer.send_event(UserEvent::AudioDevices(devices));
                }
                if pro_active {
                    if let Some(info) = last_battery_info.clone() {
                        let _ = main_proxy_for_timer.send_event(UserEvent::BatteryUpdate(Some(info)));
                    }
                }
                let _ = webview.evaluate_script(&format!(
                    "window.__ytmProState && window.__ytmProState({}, {}, 'sync');",
                    if pro_active { "true" } else { "false" },
                    json_escape_str(&pro_key_cached)
                ));
            }
            Event::UserEvent(UserEvent::ProActivate(key)) => {
                #[cfg(windows)]
                pro_license::spawn_activate(main_proxy_for_timer.clone(), key);
            }
            Event::UserEvent(UserEvent::OpenBuyUrl) => {
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("rundll32.exe")
                        .args(["url.dll,FileProtocolHandler", "https://www.shopier.com/northwonder/54418032"])
                        .creation_flags(0x08000000)
                        .spawn();
                }
            }
            Event::UserEvent(UserEvent::ProRemove) => {
                #[cfg(windows)]
                pro_license::clear_key();
                pro_active = false;
                pro_key_cached.clear();
                pro_flag.store(false, std::sync::atomic::Ordering::Relaxed);
                #[cfg(windows)]
                win_int.update_battery_tooltip(None);
                let _ = webview.evaluate_script(
                    "window.__ytmSetBattery && window.__ytmSetBattery('', '', -1); window.__ytmHideUpdateBadge && window.__ytmHideUpdateBadge(); window.__ytmProState && window.__ytmProState(false, '', 'removed');",
                );
                let _ = mini_webview.evaluate_script(
                    "window.__setMiniBattery && window.__setMiniBattery('', '', -1);",
                );
            }
            Event::UserEvent(UserEvent::ProVerified { active, key, status }) => {
                pro_active = active;
                pro_key_cached = if active { key } else { String::new() };
                pro_flag.store(active, std::sync::atomic::Ordering::Relaxed);
                if pro_active {
                    if let Some(info) = last_battery_info.clone() {
                        let _ = main_proxy_for_timer.send_event(UserEvent::BatteryUpdate(Some(info)));
                    }
                    if let Some((ref ver, _, _)) = pending_update {
                        let _ = webview.evaluate_script(&format!(
                            "window.__ytmShowUpdate && window.__ytmShowUpdate({});",
                            json_escape_str(ver)
                        ));
                    }
                } else {
                    #[cfg(windows)]
                    win_int.update_battery_tooltip(None);
                    let _ = webview.evaluate_script(
                        "window.__ytmSetBattery && window.__ytmSetBattery('', '', -1); window.__ytmHideUpdateBadge && window.__ytmHideUpdateBadge();",
                    );
                    let _ = mini_webview.evaluate_script(
                        "window.__setMiniBattery && window.__setMiniBattery('', '', -1);",
                    );
                }
                let _ = webview.evaluate_script(&format!(
                    "window.__ytmProState && window.__ytmProState({}, {}, {});",
                    if pro_active { "true" } else { "false" },
                    json_escape_str(&pro_key_cached),
                    json_escape_str(status)
                ));
            }
            Event::UserEvent(UserEvent::RefreshAudioDevices) => {
                #[cfg(windows)]
                {
                    let devices = audio_devices::list_output_devices();
                    let _ = main_proxy_for_timer.send_event(UserEvent::AudioDevices(devices));
                }
            }
            Event::UserEvent(UserEvent::SetAudioDevice(id)) => {
                #[cfg(windows)]
                {
                    let _ = audio_devices::set_default_device(&id);
                    let devices = audio_devices::list_output_devices();
                    let _ = main_proxy_for_timer.send_event(UserEvent::AudioDevices(devices));
                }
            }
            Event::UserEvent(UserEvent::TrimTray) => {
                #[cfg(windows)]
                if !window.is_visible() && !mini_visible {
                    win_integration::trim_working_set();
                }
            }
            Event::UserEvent(UserEvent::DoUpdate) => {
                if pro_active {
                    if let Some((_ver, url, sha256)) = pending_update.clone() {
                        #[cfg(windows)]
                        if updater::download_and_install(&url, &sha256) {
                            win_int.cleanup();
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::SettingsUpdate(new_settings)) => {
                let startup_changed = new_settings.start_with_windows != settings.start_with_windows;
                settings = new_settings;
                #[cfg(windows)]
                {
                    win_integration::update_settings_flags(&settings);
                    win_int.refresh_thumb_buttons();
                    rpc.configure(settings.discord_rpc, DEFAULT_DISCORD_CLIENT_ID);
                    if startup_changed {
                        win_integration::set_start_with_windows(settings.start_with_windows);
                    }
                }
                let _ = mini_webview.evaluate_script(&format!(
                    "window.__setMiniAccent && window.__setMiniAccent({}); window.__setMiniLang && window.__setMiniLang({});",
                    json_escape_str(&settings.accent),
                    json_escape_str(&settings.lang)
                ));
            }
            Event::UserEvent(UserEvent::HotkeysUpdate(cfg)) => {
                #[cfg(windows)]
                {
                    let failed = win_int.apply_hotkeys(&cfg);
                    if !failed.is_empty() {
                        let msg = if settings.lang == "en" {
                            format!("Conflict (failed to register): {}", failed.join(", "))
                        } else {
                            format!("Çakışma (kayıt edilemedi): {}", failed.join(", "))
                        };
                        let _ = webview.evaluate_script(&format!(
                            "window.__ytmHotkeyError && window.__ytmHotkeyError({});",
                            json_escape_str(&msg)
                        ));
                    }
                }
            }
            Event::UserEvent(UserEvent::MediaCommand(script)) => {
                let _ = webview.evaluate_script(script);
            }
            Event::UserEvent(UserEvent::Seek(ratio)) => {
                let js = format!(
                    "(() => {{ const v = document.querySelector('video'); if (v && isFinite(v.duration) && v.duration > 0) v.currentTime = v.duration * {}; }})();",
                    ratio
                );
                let _ = webview.evaluate_script(&js);
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Focused(true),
                ..
            } if window_id == main_id && mini_visible => {
                #[cfg(windows)]
                win_integration::hide_to_tray(&mini_window);
                mini_window.set_visible(false);
                mini_visible = false;
            }
            Event::UserEvent(UserEvent::ToggleMiniPlayer) => {
                if mini_visible {
                    #[cfg(windows)]
                    win_integration::hide_to_tray(&mini_window);
                    mini_window.set_visible(false);
                    mini_visible = false;
                    #[cfg(windows)]
                    win_integration::show_and_focus(&window);
                } else if window.is_visible() {
                    #[cfg(windows)]
                    win_integration::hide_to_tray(&window);
                } else {
                    if let Some(monitor) = window.current_monitor() {
                        let size = monitor.size();
                        let pos = monitor.position();
                        let win_size = mini_window.outer_size();
                        let x = pos.x + size.width as i32 - win_size.width as i32 - 16;
                        let y = pos.y + size.height as i32 - win_size.height as i32 - 60;
                        mini_window.set_outer_position(PhysicalPosition::new(x, y));
                    }
                    let _ = mini_webview.evaluate_script(
                        "window.__setMiniMode && window.__setMiniMode('player');",
                    );
                    mini_window.set_visible(true);
                    mini_window.set_focus();
                    mini_visible = true;
                    auto_hide_at = None;
                }
            }
            Event::UserEvent(UserEvent::HideMiniPlayer) => {
                #[cfg(windows)]
                win_integration::hide_to_tray(&mini_window);
                mini_window.set_visible(false);
                mini_visible = false;
                auto_hide_at = None;
            }
            Event::UserEvent(UserEvent::ShowWindow) => {
                #[cfg(windows)]
                win_integration::hide_to_tray(&mini_window);
                mini_window.set_visible(false);
                mini_visible = false;
                #[cfg(windows)]
                win_integration::show_and_focus(&window);
            }
            Event::UserEvent(UserEvent::HideToTray) => {
                #[cfg(windows)]
                {
                    win_integration::hide_to_tray(&window);
                    win_int.show_tray_hint_once();
                }
            }
            Event::UserEvent(UserEvent::OpenSettings) => {
                mini_window.set_visible(false);
                mini_visible = false;
                #[cfg(windows)]
                win_integration::show_and_focus(&window);
                let _ = webview.evaluate_script("window.__ytmOpenSettings && window.__ytmOpenSettings();");
            }
            Event::UserEvent(UserEvent::QuitApp) => {
                let _ = webview.evaluate_script("window.__ytmMarkOffline && window.__ytmMarkOffline();");
                std::thread::sleep(std::time::Duration::from_millis(120));
                #[cfg(windows)]
                {
                    rpc.clear();
                    win_int.cleanup();
                }
                *control_flow = ControlFlow::Exit;
            }
            Event::MainEventsCleared => {
                #[cfg(windows)]
                {
                    let hidden = !window.is_visible() || window.is_minimized();
                    if hidden != was_hidden {
                        was_hidden = hidden;
                        let _ = webview.set_visible(!hidden);
                        let _ = webview.set_memory_usage_level(if hidden {
                            MemoryUsageLevel::Low
                        } else {
                            MemoryUsageLevel::Normal
                        });
                    }
                    let mini_hidden = !mini_window.is_visible();
                    if mini_hidden != was_mini_hidden {
                        was_mini_hidden = mini_hidden;
                        let _ = mini_webview.set_visible(!mini_hidden);
                    }
                }
            }
            _ => {}
        }
    });
}
