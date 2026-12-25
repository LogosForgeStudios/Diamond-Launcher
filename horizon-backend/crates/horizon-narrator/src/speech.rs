//! Platform TTS backends.
//!
//! Each backend is loaded dynamically at runtime (`dlopen` / `LoadLibrary` /
//! Objective-C runtime / Android JNI TTS queue) so the binary has no hard link-time
//! dependency on optional speech packages.

use std::collections::VecDeque;
use std::sync::Mutex;

static ANDROID_TTS_QUEUE: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
#[allow(dead_code)]
const MAX_ANDROID_TTS_QUEUE: usize = 32;

/// Polls the next queued Android TTS utterance or control command (`"CLEAR"` or
/// `"<interrupt_0_or_1>|<volume>|<text>"`).
pub fn poll_android_tts_request() -> Option<String> {
    let mut guard = ANDROID_TTS_QUEUE.lock().ok()?;
    guard.pop_front()
}

#[allow(dead_code)]
pub fn push_android_tts_request(cmd: String) {
    if let Ok(mut guard) = ANDROID_TTS_QUEUE.lock() {
        if cmd == "CLEAR" {
            guard.clear();
        } else if guard.len() >= MAX_ANDROID_TTS_QUEUE {
            guard.pop_front();
        }
        guard.push_back(cmd);
    }
}

/// Platform speech synthesizer handle owned by the narrator worker thread.
pub trait Speech: Send {
    /// Speak `message` at `volume` (`0.0..=1.0`). When `interrupt` is true, any
    /// in-progress or queued utterance is discarded first.
    fn say(&mut self, message: &str, interrupt: bool, volume: f32);

    /// Stop speaking and discard queued utterances.
    fn clear(&mut self);

    /// Called every 50 ms on the speech thread, for speech that keeps its own queue.
    fn idle(&mut self) {}
}

/// Try to open the platform's speech backend.
pub fn open() -> Result<Box<dyn Speech>, String> {
    #[cfg(windows)]
    {
        windows::Sapi::open().map(|s| Box::new(s) as Box<dyn Speech>)
    }
    #[cfg(target_os = "macos")]
    {
        macos::AvSpeech::open().map(|s| Box::new(s) as Box<dyn Speech>)
    }
    #[cfg(target_os = "linux")]
    {
        linux::LinuxTts::open().map(|s| Box::new(s) as Box<dyn Speech>)
    }
    #[cfg(target_os = "android")]
    {
        android::AndroidTts::open().map(|s| Box::new(s) as Box<dyn Speech>)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux", target_os = "android")))]
    {
        Err(format!("Unsupported platform {}", std::env::consts::OS))
    }
}

use std::sync::mpsc::{self, Receiver, Sender};

/// Speech that is there but makes no sound (`HORIZON_NO_AUDIO`).
struct Silent;
impl Speech for Silent {
    fn say(&mut self, _: &str, _: bool, _: f32) {}
    fn clear(&mut self) {}
}

enum Command {
    Say(String, bool, f32),
    Clear,
}

/// The game's handle on the speech thread.
pub(crate) struct Thread {
    commands: Sender<Command>,
    /// Whether the speech opened, until [`super::Sink::active`] first asks.
    opened: Option<Receiver<bool>>,
    active: bool,
}

impl Thread {
    pub(crate) fn spawn(silent: bool) -> Thread {
        let (commands, receive) = mpsc::channel();
        let (opened, ready) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("Narrator".into())
            .spawn(move || run(silent, &opened, &receive));
        if let Err(e) = spawned {
            log::error!("Error while loading the narrator: {e}");
        }
        Thread {
            commands,
            opened: Some(ready),
            active: false,
        }
    }
}

fn run(silent: bool, opened: &Sender<bool>, commands: &Receiver<Command>) {
    let mut speech: Box<dyn Speech> = if silent {
        Box::new(Silent)
    } else {
        match open() {
            Ok(speech) => speech,
            Err(e) => {
                log::error!("Error while loading the narrator: {e}");
                let _ = opened.send(false);
                return;
            }
        }
    };
    let _ = opened.send(true);
    const IDLE: std::time::Duration = std::time::Duration::from_millis(50);
    let mut last_idle = std::time::Instant::now();
    loop {
        match commands.recv_timeout(IDLE.saturating_sub(last_idle.elapsed())) {
            Ok(Command::Say(message, interrupt, volume)) => speech.say(&message, interrupt, volume),
            Ok(Command::Clear) => speech.clear(),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // `destroy`: the game dropped its handle.
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                speech.clear();
                return;
            }
        }
        // Every 50 ms, however many commands arrive in between.
        if last_idle.elapsed() >= IDLE {
            last_idle = std::time::Instant::now();
            speech.idle();
        }
    }
}

impl super::Sink for Thread {
    fn say(&mut self, message: &str, interrupt: bool, volume: f32) {
        let _ = self
            .commands
            .send(Command::Say(message.to_owned(), interrupt, volume));
    }
    fn clear(&mut self) {
        let _ = self.commands.send(Command::Clear);
    }
    /// Waits for the speech to open the first time it is asked (vanilla opens
    /// it in `Minecraft`'s constructor, before anything asks).
    fn active(&mut self) -> bool {
        if let Some(opened) = self.opened.take() {
            self.active = opened.recv().unwrap_or(false);
        }
        self.active
    }
}


#[cfg(any(target_os = "android", test))]
mod android {
    use super::{Speech, push_android_tts_request};

    pub struct AndroidTts;

    impl AndroidTts {
        pub fn open() -> Result<Self, String> {
            Ok(Self)
        }
    }

    impl Speech for AndroidTts {
        fn say(&mut self, message: &str, interrupt: bool, volume: f32) {
            let clean = message.trim();
            if clean.is_empty() || volume <= 0.0 {
                return;
            }
            let vol = volume.clamp(0.0, 1.0);
            let intr = u8::from(interrupt);
            if interrupt {
                push_android_tts_request("CLEAR".to_string());
            }
            push_android_tts_request(format!("{intr}|{vol:.2}|{clean}"));
        }

        fn clear(&mut self) {
            push_android_tts_request("CLEAR".to_string());
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::Speech;
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::process::{Child, Command, Stdio};

    const RTLD_LAZY: c_int = 1;

    unsafe extern "C" {
        fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    #[allow(dead_code)]
    enum SpdPriority {
        Important = 1,
        Message = 2,
        Text = 3,
        Notification = 4,
        Progress = 5,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    enum SpdDataMode {
        PlainText = 0,
    }

    type SpdGetDefaultAddress = unsafe extern "C" fn(*mut *mut c_char) -> *mut c_void;
    type SpdOpen2 = unsafe extern "C" fn(
        *const c_char,
        *const c_char,
        *const c_char,
        c_int,
        *mut c_void,
        c_int,
        *mut *mut c_char,
    ) -> *mut c_void;
    type SpdClose = unsafe extern "C" fn(*mut c_void);
    type SpdSay = unsafe extern "C" fn(*mut c_void, SpdPriority, *const c_char) -> c_int;
    type SpdStop = unsafe extern "C" fn(*mut c_void) -> c_int;
    type SpdCancel = unsafe extern "C" fn(*mut c_void) -> c_int;
    type SpdSetVolume = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
    type SpdSetDataMode = unsafe extern "C" fn(*mut c_void, SpdDataMode) -> c_int;

    pub(crate) struct SpdLib {
        handle: *mut c_void,
        conn: *mut c_void,
        spd_close: SpdClose,
        spd_say: SpdSay,
        spd_stop: SpdStop,
        spd_cancel: SpdCancel,
        spd_set_volume: SpdSetVolume,
    }

    // SAFETY: `SpdLib` is owned exclusively by the single narrator worker thread.
    unsafe impl Send for SpdLib {}

    impl Drop for SpdLib {
        fn drop(&mut self) {
            unsafe {
                if !self.conn.is_null() {
                    (self.spd_close)(self.conn);
                }
                if !self.handle.is_null() {
                    dlclose(self.handle);
                }
            }
        }
    }

    pub(crate) enum LinuxTts {
        SpeechDispatcher(SpdLib),
        SpdSayCli { current: Option<Child> },
        EspeakCli { bin: &'static str, current: Option<Child> },
    }

    impl LinuxTts {
        pub fn open() -> Result<Self, String> {
            if let Ok(spd) = Self::open_libspeechd() {
                return Ok(Self::SpeechDispatcher(spd));
            }
            if Self::command_exists("spd-say") {
                return Ok(Self::SpdSayCli { current: None });
            }
            for bin in ["espeak-ng", "espeak"] {
                if Self::command_exists(bin) {
                    return Ok(Self::EspeakCli { bin, current: None });
                }
            }
            Err(
                "Unable to find libspeechd.so.2, spd-say, espeak-ng, or espeak on this system"
                    .to_string(),
            )
        }

        fn command_exists(bin: &str) -> bool {
            Command::new(bin)
                .arg("--version")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok()
        }

        fn open_libspeechd() -> Result<SpdLib, String> {
            let candidates = [
                c"libspeechd.so.2",
                c"libspeechd.so",
                c"/usr/lib/x86_64-linux-gnu/libspeechd.so.2",
                c"/usr/lib64/libspeechd.so.2",
                c"/usr/lib/aarch64-linux-gnu/libspeechd.so.2",
            ];
            let mut handle = std::ptr::null_mut();
            for name in candidates {
                handle = unsafe { dlopen(name.as_ptr(), RTLD_LAZY) };
                if !handle.is_null() {
                    break;
                }
            }
            if handle.is_null() {
                return Err("dlopen(libspeechd.so.2) failed".to_string());
            }

            unsafe {
                let get_addr: SpdGetDefaultAddress =
                    Self::sym(handle, c"spd_get_default_address")?;
                let spd_open2: SpdOpen2 = Self::sym(handle, c"spd_open2")?;
                let spd_close: SpdClose = Self::sym(handle, c"spd_close")?;
                let spd_say: SpdSay = Self::sym(handle, c"spd_say")?;
                let spd_stop: SpdStop = Self::sym(handle, c"spd_stop")?;
                let spd_cancel: SpdCancel = Self::sym(handle, c"spd_cancel")?;
                let spd_set_volume: SpdSetVolume = Self::sym(handle, c"spd_set_volume")?;
                let spd_set_data_mode: Option<SpdSetDataMode> =
                    Self::sym(handle, c"spd_set_data_mode").ok();

                let mut err_str: *mut c_char = std::ptr::null_mut();
                let addr = get_addr(&mut err_str);
                if addr.is_null() {
                    let msg = if !err_str.is_null() {
                        CStr::from_ptr(err_str).to_string_lossy().into_owned()
                    } else {
                        "spd_get_default_address returned null".to_string()
                    };
                    dlclose(handle);
                    return Err(msg);
                }

                let conn = spd_open2(
                    c"Minecraft".as_ptr(),
                    c"game_narrator".as_ptr(),
                    std::ptr::null(),
                    1, // SPD_MODE_THREADED
                    addr,
                    1, // autospawn
                    &mut err_str,
                );
                if conn.is_null() {
                    let msg = if !err_str.is_null() {
                        CStr::from_ptr(err_str).to_string_lossy().into_owned()
                    } else {
                        "spd_open2 returned null".to_string()
                    };
                    dlclose(handle);
                    return Err(msg);
                }

                if let Some(set_mode) = spd_set_data_mode {
                    let _ = set_mode(conn, SpdDataMode::PlainText);
                }

                Ok(SpdLib {
                    handle,
                    conn,
                    spd_close,
                    spd_say,
                    spd_stop,
                    spd_cancel,
                    spd_set_volume,
                })
            }
        }

        unsafe fn sym<T: Copy>(handle: *mut c_void, name: &CStr) -> Result<T, String> {
            let raw = unsafe { dlsym(handle, name.as_ptr()) };
            if raw.is_null() {
                unsafe { dlclose(handle) };
                return Err(format!("Missing symbol {:?}", name));
            }
            Ok(unsafe { std::mem::transmute_copy(&raw) })
        }

        fn kill_child(slot: &mut Option<Child>) {
            if let Some(mut child) = slot.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    impl Speech for LinuxTts {
        fn say(&mut self, message: &str, interrupt: bool, volume: f32) {
            if message.trim().is_empty() || volume <= 0.0 {
                return;
            }
            match self {
                Self::SpeechDispatcher(spd) => unsafe {
                    if interrupt {
                        let _ = (spd.spd_stop)(spd.conn);
                        let _ = (spd.spd_cancel)(spd.conn);
                    }
                    // Speech Dispatcher volume range is -100..=100.
                    let spd_vol = ((volume.clamp(0.0, 1.0) - 0.5) * 200.0).round() as c_int;
                    let _ = (spd.spd_set_volume)(spd.conn, spd_vol.clamp(-100, 100));
                    if let Ok(c_msg) = CString::new(message) {
                        let priority = if interrupt {
                            SpdPriority::Important
                        } else {
                            SpdPriority::Text
                        };
                        let _ = (spd.spd_say)(spd.conn, priority, c_msg.as_ptr());
                    }
                },
                Self::SpdSayCli { current } => {
                    if interrupt {
                        Self::kill_child(current);
                        let _ = Command::new("spd-say")
                            .arg("--cancel")
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .status();
                    }
                    let spd_vol = ((volume.clamp(0.0, 1.0) - 0.5) * 200.0).round() as i32;
                    let mut cmd = Command::new("spd-say");
                    cmd.arg("-i")
                        .arg(spd_vol.clamp(-100, 100).to_string())
                        .arg("--")
                        .arg(message)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null());
                    if let Ok(child) = cmd.spawn() {
                        *current = Some(child);
                    }
                }
                Self::EspeakCli { bin, current } => {
                    if interrupt {
                        Self::kill_child(current);
                    } else if let Some(child) = current.as_mut() {
                        let _ = child.wait();
                        *current = None;
                    }
                    // espeak amplitude is 0..=200.
                    let amp = (volume.clamp(0.0, 1.0) * 200.0).round() as i32;
                    if let Ok(child) = Command::new(*bin)
                        .arg("-a")
                        .arg(amp.clamp(0, 200).to_string())
                        .arg("--")
                        .arg(message)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn()
                    {
                        *current = Some(child);
                    }
                }
            }
        }

        fn clear(&mut self) {
            match self {
                Self::SpeechDispatcher(spd) => unsafe {
                    let _ = (spd.spd_stop)(spd.conn);
                    let _ = (spd.spd_cancel)(spd.conn);
                },
                Self::SpdSayCli { current } => {
                    Self::kill_child(current);
                    let _ = Command::new("spd-say")
                        .arg("--cancel")
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                }
                Self::EspeakCli { current, .. } => {
                    Self::kill_child(current);
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::Speech;
    use std::process::{Child, Command, Stdio};

    pub struct AvSpeech {
        current: Option<Child>,
    }

    impl AvSpeech {
        pub fn open() -> Result<Self, String> {
            Ok(Self { current: None })
        }

        fn stop_current(&mut self) {
            if let Some(mut child) = self.current.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    impl Speech for AvSpeech {
        fn say(&mut self, message: &str, interrupt: bool, volume: f32) {
            if message.trim().is_empty() || volume <= 0.0 {
                return;
            }
            if interrupt {
                self.stop_current();
            } else if let Some(child) = self.current.as_mut() {
                if child.try_wait().ok().flatten().is_some() {
                    self.current = None;
                }
            }
            let vol_pref = format!("[[volm {:.2}]] {}", volume.clamp(0.0, 1.0), message);
            if let Ok(child) = Command::new("/usr/bin/say")
                .arg(vol_pref)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                self.current = Some(child);
            }
        }

        fn clear(&mut self) {
            self.stop_current();
        }
    }

    impl Drop for AvSpeech {
        fn drop(&mut self) {
            self.stop_current();
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::Speech;
    use std::ffi::c_void;
    use std::ptr;

    type Hresult = i32;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    // CLSID_SpVoice: {96749377-3391-11D2-9EE3-00C04F797396}
    const CLSID_SP_VOICE: Guid = Guid {
        data1: 0x9674_9377,
        data2: 0x3391,
        data3: 0x11d2,
        data4: [0x9e, 0xe3, 0x00, 0xc0, 0x4f, 0x79, 0x73, 0x96],
    };

    // IID_ISpVoice: {6C44DF74-72B9-4992-A1EC-EF996E0422D4}
    const IID_ISP_VOICE: Guid = Guid {
        data1: 0x6c44_df74,
        data2: 0x72b9,
        data3: 0x4992,
        data4: [0xa1, 0xec, 0xef, 0x99, 0x6e, 0x04, 0x22, 0xd4],
    };

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const CLSCTX_ALL: u32 = 1 | 2 | 4 | 16;

    // SAPI SpeakFlags: SPF_ASYNC (1) | SPF_IS_NOT_XML (16)
    const SPF_ASYNC: u32 = 1;
    const SPF_PURGEBEFORESPEAK: u32 = 2;
    const SPF_IS_NOT_XML: u32 = 16;

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> Hresult;
        fn CoUninitialize();
        fn CoCreateInstance(
            rclsid: *const Guid,
            p_unk_outer: *mut c_void,
            dw_cls_context: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> Hresult;
    }

    /// Minimal COM vtable layout for `ISpVoice` (inherits `IUnknown` -> `ISpNotifySource` -> `ISpEventSource` -> `ISpVoice`).
    ///
    /// Method indices on `ISpVoice`:
    /// - 0..3: `IUnknown` (`QueryInterface`, `AddRef`, `Release`)
    /// - 3..10: `ISpNotifySource` (7 methods)
    /// - 10..13: `ISpEventSource` (3 methods)
    /// - 13: `SetOutput`
    /// - 14: `GetOutputObjectToken`
    /// - 15: `GetOutputStream`
    /// - 16: `Pause`
    /// - 17: `Resume`
    /// - 18: `SetVoice`
    /// - 19: `GetVoice`
    /// - 20: `Speak`
    /// - 21: `SpeakCompleteEvent`
    /// - 22: `GetStatus`
    /// - 23: `Skip`
    /// - 24: `SetPriority`
    /// - 25: `GetPriority`
    /// - 26: `SetAlertBoundary`
    /// - 27: `GetAlertBoundary`
    /// - 28: `SetRate`
    /// - 29: `GetRate`
    /// - 30: `SetVolume`
    /// - 31: `GetVolume`
    #[repr(C)]
    struct ISpVoiceVtbl {
        entries: [*const c_void; 32],
    }

    #[repr(C)]
    struct ISpVoice {
        vtbl: *const ISpVoiceVtbl,
    }

    type ReleaseFn = unsafe extern "system" fn(*mut ISpVoice) -> u32;
    type SpeakFn = unsafe extern "system" fn(
        *mut ISpVoice,
        *const u16,
        u32,
        *mut u32,
    ) -> Hresult;
    type SetVolumeFn = unsafe extern "system" fn(*mut ISpVoice, u16) -> Hresult;

    pub struct Sapi {
        voice: *mut ISpVoice,
        com_initialized: bool,
    }

    // SAFETY: `Sapi` is created and used exclusively on the dedicated narrator thread.
    unsafe impl Send for Sapi {}

    impl Sapi {
        pub fn open() -> Result<Self, String> {
            unsafe {
                let hr = CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);
                let com_initialized = hr >= 0;
                let mut voice_ptr: *mut c_void = ptr::null_mut();
                let hr_create = CoCreateInstance(
                    &CLSID_SP_VOICE,
                    ptr::null_mut(),
                    CLSCTX_ALL,
                    &IID_ISP_VOICE,
                    &mut voice_ptr,
                );
                if hr_create < 0 || voice_ptr.is_null() {
                    if com_initialized {
                        CoUninitialize();
                    }
                    return Err(format!("CoCreateInstance(CLSID_SpVoice) failed: 0x{hr_create:08x}"));
                }
                Ok(Self {
                    voice: voice_ptr.cast::<ISpVoice>(),
                    com_initialized,
                })
            }
        }

        unsafe fn speak_raw(&mut self, wide: *const u16, flags: u32) {
            unsafe {
                let vtbl = &*(*self.voice).vtbl;
                let speak: SpeakFn = std::mem::transmute(vtbl.entries[20]);
                let mut stream_num: u32 = 0;
                let _ = speak(self.voice, wide, flags, &mut stream_num);
            }
        }

        unsafe fn set_volume_raw(&mut self, volume: u16) {
            unsafe {
                let vtbl = &*(*self.voice).vtbl;
                let set_vol: SetVolumeFn = std::mem::transmute(vtbl.entries[30]);
                let _ = set_vol(self.voice, volume);
            }
        }
    }

    impl Speech for Sapi {
        fn say(&mut self, message: &str, interrupt: bool, volume: f32) {
            if message.trim().is_empty() || volume <= 0.0 {
                return;
            }
            let vol = (volume.clamp(0.0, 1.0) * 100.0).round() as u16;
            let mut wide: Vec<u16> = message.encode_utf16().collect();
            wide.push(0);
            let mut flags = SPF_ASYNC | SPF_IS_NOT_XML;
            if interrupt {
                flags |= SPF_PURGEBEFORESPEAK;
            }
            unsafe {
                self.set_volume_raw(vol.min(100));
                self.speak_raw(wide.as_ptr(), flags);
            }
        }

        fn clear(&mut self) {
            unsafe {
                self.speak_raw(ptr::null(), SPF_ASYNC | SPF_PURGEBEFORESPEAK);
            }
        }
    }

    impl Drop for Sapi {
        fn drop(&mut self) {
            unsafe {
                if !self.voice.is_null() {
                    let vtbl = &*(*self.voice).vtbl;
                    let release: ReleaseFn = std::mem::transmute(vtbl.entries[2]);
                    let _ = release(self.voice);
                    self.voice = ptr::null_mut();
                }
                if self.com_initialized {
                    CoUninitialize();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_tts_queues_and_clears_utterances() {
        while poll_android_tts_request().is_some() {}
        let mut tts = android::AndroidTts::open().expect("AndroidTts::open should succeed");
        tts.say("Narrator Ready", false, 0.85);
        assert_eq!(
            poll_android_tts_request().as_deref(),
            Some("0|0.85|Narrator Ready")
        );
        tts.say("Interrupted Line", true, 1.25);
        assert_eq!(poll_android_tts_request().as_deref(), Some("CLEAR"));
        assert_eq!(
            poll_android_tts_request().as_deref(),
            Some("1|1.00|Interrupted Line")
        );
        tts.clear();
        assert_eq!(poll_android_tts_request().as_deref(), Some("CLEAR"));
        assert_eq!(poll_android_tts_request(), None);
    }
}
