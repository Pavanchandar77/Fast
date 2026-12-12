//! Face moments drawn on the island notch.
//!
//! The outcomes follow windows-face-unlock (MIT, Copyright (c) 2026 Cao Chi Tam):
//! scan, match, spoof, absent strikes, remote skip, camera lease, no enrollment,
//! no credentials. Nexus paints them here. It does not start that project's
//! Python service, tray, or credential-provider DLL, and it never reads or
//! returns a Windows password.

use gpui::{
    canvas, point, px, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, Styled, Window,
};

/// One face outcome. Each value has its own motion on the notch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceScenario {
    /// Notch is quiet.
    Idle,
    /// iOS-style scan while the camera is looking.
    Scanning,
    /// A face is there, but the eyes are not on the screen.
    Attention,
    /// Face is too far from the camera.
    MoveCloser,
    /// Face sits too high in the frame.
    MoveDown,
    /// Something is covering the face.
    Obscured,
    /// Enrolled user was not the face in frame.
    NotRecognized,
    /// Liveness check rejected a photo or screen.
    Spoof,
    /// The enrolled face matched.
    Success,
    /// Match, and an unlock would be submitted by the logon path.
    Unlock,
    /// No face in the frame.
    NoFace,
    /// Capturing enrollment frames.
    Enrolling,
    /// Enrollment embeddings were built.
    Enrolled,
    /// Nothing is enrolled yet.
    NoEnrollment,
    /// Matched, but no sign-in secret is stored.
    NoCredentials,
    /// Presence probe saw the enrolled face.
    Present,
    /// Presence probe missed. Another miss can lock.
    Absent,
    /// Absent strikes reached the limit.
    Locking,
    /// Presence checks are paused.
    Paused,
    /// Remote desktop or a remote-access session. Do not lock.
    RemoteSkip,
    /// The camera is leased, usually to enrollment.
    CameraBusy,
    /// The camera could not be opened.
    CameraError,
    /// The recognizer is not available. Do not lock on this.
    ServiceDown,
    /// Too many failed attempts.
    TooManyAttempts,
}

/// How a scenario moves. Scenarios that share a family still differ in `pose`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceMotion {
    Rest,
    Scan,
    Attention,
    Approach,
    Nudge,
    Cover,
    Shake,
    Reject,
    Check,
    Saved,
    Open,
    Seek,
    Enroll,
    Invite,
    Denied,
    Here,
    Miss,
    Lock,
    Dim,
    Remote,
    Busy,
    Broken,
    Down,
    Passcode,
}

impl FaceScenario {
    pub const ALL: [FaceScenario; 24] = [
        FaceScenario::Idle,
        FaceScenario::Scanning,
        FaceScenario::Attention,
        FaceScenario::MoveCloser,
        FaceScenario::MoveDown,
        FaceScenario::Obscured,
        FaceScenario::NotRecognized,
        FaceScenario::Spoof,
        FaceScenario::Success,
        FaceScenario::Unlock,
        FaceScenario::NoFace,
        FaceScenario::Enrolling,
        FaceScenario::Enrolled,
        FaceScenario::NoEnrollment,
        FaceScenario::NoCredentials,
        FaceScenario::Present,
        FaceScenario::Absent,
        FaceScenario::Locking,
        FaceScenario::Paused,
        FaceScenario::RemoteSkip,
        FaceScenario::CameraBusy,
        FaceScenario::CameraError,
        FaceScenario::ServiceDown,
        FaceScenario::TooManyAttempts,
    ];

    pub fn motion(self) -> FaceMotion {
        match self {
            FaceScenario::Idle => FaceMotion::Rest,
            FaceScenario::Scanning => FaceMotion::Scan,
            FaceScenario::Attention => FaceMotion::Attention,
            FaceScenario::MoveCloser => FaceMotion::Approach,
            FaceScenario::MoveDown => FaceMotion::Nudge,
            FaceScenario::Obscured => FaceMotion::Cover,
            FaceScenario::NotRecognized => FaceMotion::Shake,
            FaceScenario::Spoof => FaceMotion::Reject,
            FaceScenario::Success => FaceMotion::Check,
            FaceScenario::Enrolled => FaceMotion::Saved,
            FaceScenario::Unlock => FaceMotion::Open,
            FaceScenario::NoFace => FaceMotion::Seek,
            FaceScenario::Enrolling => FaceMotion::Enroll,
            FaceScenario::NoEnrollment => FaceMotion::Invite,
            FaceScenario::NoCredentials => FaceMotion::Denied,
            FaceScenario::Present => FaceMotion::Here,
            FaceScenario::Absent => FaceMotion::Miss,
            FaceScenario::Locking => FaceMotion::Lock,
            FaceScenario::Paused => FaceMotion::Dim,
            FaceScenario::RemoteSkip => FaceMotion::Remote,
            FaceScenario::CameraBusy => FaceMotion::Busy,
            FaceScenario::CameraError => FaceMotion::Broken,
            FaceScenario::ServiceDown => FaceMotion::Down,
            FaceScenario::TooManyAttempts => FaceMotion::Passcode,
        }
    }

    /// How long the notch stays open for this moment, in seconds.
    pub fn hold_secs(self) -> f64 {
        match self {
            FaceScenario::Idle => 0.0,
            FaceScenario::Scanning => 1.55,
            FaceScenario::Attention => 1.35,
            FaceScenario::MoveCloser => 1.25,
            FaceScenario::MoveDown => 1.2,
            FaceScenario::Obscured => 1.25,
            FaceScenario::NotRecognized => 1.15,
            FaceScenario::Spoof => 1.3,
            FaceScenario::Success => 1.05,
            FaceScenario::Unlock => 1.15,
            FaceScenario::NoFace => 1.2,
            FaceScenario::Enrolling => 1.6,
            FaceScenario::Enrolled => 1.05,
            FaceScenario::NoEnrollment => 1.35,
            FaceScenario::NoCredentials => 1.25,
            FaceScenario::Present => 0.9,
            FaceScenario::Absent => 1.1,
            FaceScenario::Locking => 1.4,
            FaceScenario::Paused => 1.0,
            FaceScenario::RemoteSkip => 1.15,
            FaceScenario::CameraBusy => 1.1,
            FaceScenario::CameraError => 1.25,
            FaceScenario::ServiceDown => 1.2,
            FaceScenario::TooManyAttempts => 1.45,
        }
    }
}

/// Shift, scale and opacity for one frame of a scenario. `phase` is 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacePose {
    pub ox: f32,
    pub oy: f32,
    pub expand: f32,
    pub alpha: f32,
}

pub fn pose(scenario: FaceScenario, phase: f32) -> FacePose {
    let p = phase.clamp(0.0, 1.0);
    let wave = (p * std::f32::consts::TAU * 3.0).sin();
    match scenario {
        FaceScenario::NotRecognized => FacePose {
            ox: wave * 2.6,
            oy: 0.0,
            expand: 0.0,
            alpha: 1.0,
        },
        FaceScenario::Spoof => FacePose {
            ox: wave * 1.8,
            oy: 0.0,
            expand: 0.35,
            alpha: 1.0,
        },
        FaceScenario::MoveCloser => FacePose {
            ox: 0.0,
            oy: 0.0,
            expand: 0.4 + wave.abs() * 1.3,
            alpha: 1.0,
        },
        FaceScenario::MoveDown => FacePose {
            ox: 0.0,
            oy: 1.2 + wave * 1.4,
            expand: 0.0,
            alpha: 1.0,
        },
        FaceScenario::NoFace => FacePose {
            ox: 0.0,
            oy: 0.0,
            expand: wave.abs() * 0.6,
            alpha: 0.4 + 0.6 * wave.abs(),
        },
        FaceScenario::Paused | FaceScenario::ServiceDown => FacePose {
            ox: 0.0,
            oy: 0.0,
            expand: 0.0,
            alpha: 0.32,
        },
        FaceScenario::Obscured => FacePose {
            ox: 0.0,
            oy: 0.0,
            expand: 0.0,
            alpha: 0.75,
        },
        _ => FacePose {
            ox: 0.0,
            oy: 0.0,
            expand: 0.0,
            alpha: 1.0,
        },
    }
}

/// What a presence tick observed. Mapped from the face-unlock probe results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceProbe {
    Match,
    NoMatch { real: bool },
    NoFace,
    Spoof,
    NoEnrollment,
    NoCredentials,
    CameraBusy,
    CameraError,
    Unavailable,
}

/// Reasons the presence loop must not lock the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceSkip {
    Paused,
    Remote,
}

/// Walk-away counter. Two misses lock; a match, a pause, or a remote session clears it.
/// A camera lease, a dead recognizer, or a missing enrollment never increments it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresenceGate {
    pub strikes: u8,
    pub locks: u32,
}

impl Default for PresenceGate {
    fn default() -> Self {
        Self {
            strikes: 0,
            locks: 0,
        }
    }
}

impl PresenceGate {
    pub fn on_probe(&mut self, needed: u8, skip: Option<FaceSkip>, probe: FaceProbe) -> FaceScenario {
        let needed = needed.max(1);
        if let Some(skip) = skip {
            self.strikes = 0;
            return match skip {
                FaceSkip::Paused => FaceScenario::Paused,
                FaceSkip::Remote => FaceScenario::RemoteSkip,
            };
        }
        match probe {
            FaceProbe::Match => {
                self.strikes = 0;
                FaceScenario::Present
            }
            FaceProbe::CameraBusy => FaceScenario::CameraBusy,
            FaceProbe::CameraError => FaceScenario::CameraError,
            FaceProbe::Unavailable => FaceScenario::ServiceDown,
            FaceProbe::NoEnrollment => FaceScenario::NoEnrollment,
            FaceProbe::NoCredentials => FaceScenario::NoCredentials,
            FaceProbe::Spoof | FaceProbe::NoMatch { real: false } => {
                self.bump(needed, FaceScenario::Spoof)
            }
            FaceProbe::NoFace | FaceProbe::NoMatch { real: true } => {
                self.bump(needed, FaceScenario::Absent)
            }
        }
    }

    /// One unlock attempt. `attempts_after` counts this failure too.
    /// A match never becomes "too many attempts".
    pub fn on_verify(&mut self, probe: FaceProbe, attempts_after: u8, max_attempts: u8) -> FaceScenario {
        let failed = !matches!(probe, FaceProbe::Match);
        if failed && attempts_after >= max_attempts.max(1) {
            return FaceScenario::TooManyAttempts;
        }
        match probe {
            FaceProbe::Match => {
                self.strikes = 0;
                FaceScenario::Unlock
            }
            FaceProbe::NoCredentials => FaceScenario::NoCredentials,
            FaceProbe::Spoof | FaceProbe::NoMatch { real: false } => FaceScenario::Spoof,
            FaceProbe::NoMatch { real: true } => FaceScenario::NotRecognized,
            FaceProbe::NoFace => FaceScenario::NoFace,
            FaceProbe::NoEnrollment => FaceScenario::NoEnrollment,
            FaceProbe::CameraBusy => FaceScenario::CameraBusy,
            FaceProbe::CameraError => FaceScenario::CameraError,
            FaceProbe::Unavailable => FaceScenario::ServiceDown,
        }
    }

    fn bump(&mut self, needed: u8, shown: FaceScenario) -> FaceScenario {
        self.strikes = self.strikes.saturating_add(1);
        if self.strikes >= needed {
            self.strikes = 0;
            self.locks = self.locks.saturating_add(1);
            FaceScenario::Locking
        } else {
            shown
        }
    }
}

/// The moment currently playing on the notch, plus anything queued behind it.
#[derive(Clone, Debug)]
pub struct FaceReel {
    current: FaceScenario,
    started: f64,
    queue: Vec<FaceScenario>,
    pub greeted: bool,
}

impl Default for FaceReel {
    fn default() -> Self {
        Self {
            current: FaceScenario::Idle,
            started: 0.0,
            queue: Vec::new(),
            greeted: false,
        }
    }
}

impl FaceReel {
    pub fn scenario(&self) -> FaceScenario {
        self.current
    }

    pub fn showing(&self, now: f64) -> bool {
        self.current != FaceScenario::Idle && now < self.started + self.current.hold_secs()
    }

    /// Replace whatever is playing.
    pub fn play(&mut self, now: f64, scenario: FaceScenario) {
        self.queue.clear();
        self.current = scenario;
        self.started = now;
    }

    /// Play `scenario` after the current moment finishes.
    pub fn enqueue(&mut self, scenario: FaceScenario) {
        if scenario != FaceScenario::Idle {
            self.queue.push(scenario);
        }
    }

    pub fn tick(&mut self, now: f64) {
        if self.current == FaceScenario::Idle {
            if let Some(next) = self.queue.first().cloned() {
                self.queue.remove(0);
                self.current = next;
                self.started = now;
            }
            return;
        }
        if now < self.started + self.current.hold_secs() {
            return;
        }
        if self.queue.is_empty() {
            self.current = FaceScenario::Idle;
            return;
        }
        self.current = self.queue.remove(0);
        self.started = now;
    }

    /// 0..1, looping for the scan so the line keeps moving.
    pub fn phase(&self, now: f64) -> f32 {
        if self.current == FaceScenario::Idle {
            return 0.0;
        }
        let elapsed = (now - self.started).max(0.0) as f32;
        match self.current.motion() {
            FaceMotion::Scan | FaceMotion::Attention | FaceMotion::Enroll | FaceMotion::Seek => {
                (elapsed / 1.15).fract()
            }
            _ => {
                let hold = self.current.hold_secs() as f32;
                if hold <= 0.0 {
                    1.0
                } else {
                    (elapsed / hold).clamp(0.0, 1.0)
                }
            }
        }
    }
}

/// True when this Windows session is a remote desktop session.
/// A remote session must not walk-away lock.
/// What the launch animation should play after the scan.
/// A camera with no saved face is not a match. No driver is a camera error.
/// `None` means the check itself failed.
pub fn followup_for_camera(found: Option<bool>) -> FaceScenario {
    match found {
        Some(true) => FaceScenario::NoEnrollment,
        Some(false) => FaceScenario::CameraError,
        None => FaceScenario::ServiceDown,
    }
}

/// Image-class drivers (webcams register here). `None` if the key cannot be read.
pub fn camera_attached() -> Option<bool> {
    #[cfg(windows)]
    {
        use windows::core::{PCWSTR, PWSTR};
        use windows::Win32::Foundation::ERROR_SUCCESS;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
        };
        let path: Vec<u16> = r"SYSTEM\CurrentControlSet\Control\Class\{6bdd1fc6-810f-11d0-bec7-08002be2092f}"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(path.as_ptr()),
                0,
                KEY_READ,
                &mut key,
            ) != ERROR_SUCCESS
            {
                return None;
            }
            let mut found = false;
            for index in 0..64u32 {
                let mut buf = [0u16; 64];
                let mut len = buf.len() as u32;
                if RegEnumKeyExW(
                    key,
                    index,
                    PWSTR(buf.as_mut_ptr()),
                    &mut len,
                    None,
                    PWSTR::null(),
                    None,
                    None,
                ) != ERROR_SUCCESS
                {
                    break;
                }
                let name = String::from_utf16_lossy(&buf[..len as usize]);
                if name.chars().all(|c| c.is_ascii_digit()) {
                    found = true;
                    break;
                }
            }
            let _ = RegCloseKey(key);
            Some(found)
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// A key is down in any app. Mouse buttons and bare modifiers do not count.
pub fn typing() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        unsafe {
            for vk in 0x08i32..=0x5A {
                if matches!(vk, 0x01 | 0x02 | 0x04 | 0x05 | 0x06 | 0x10 | 0x11 | 0x12) {
                    continue;
                }
                if (GetAsyncKeyState(vk) as u16) & 0x8000 != 0 {
                    return true;
                }
            }
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// One line from the presence probe. `FACE` means a face is in frame.
/// It is not an identity match and it never unlocks the PC.
pub fn presence_from_line(line: &str) -> FaceScenario {
    match line.trim().to_ascii_uppercase().as_str() {
        "FACE" | "PRESENT" => FaceScenario::Present,
        "NOFACE" | "NO FACE" => FaceScenario::NoFace,
        "BUSY" => FaceScenario::CameraBusy,
        _ => FaceScenario::CameraError,
    }
}

/// Look once for a face in the camera. The process is killed after 8 seconds.
/// The result is Present, NoFace, CameraBusy, or CameraError. Never Unlock.
pub fn presence_probe() -> FaceScenario {
    let scenario = presence_probe_inner();
    match scenario {
        FaceScenario::Present
        | FaceScenario::NoFace
        | FaceScenario::CameraBusy
        | FaceScenario::CameraError => scenario,
        _ => FaceScenario::CameraError,
    }
}

fn presence_probe_inner() -> FaceScenario {
    #[cfg(not(windows))]
    {
        FaceScenario::CameraError
    }
    #[cfg(windows)]
    {
        let script_path = std::env::temp_dir().join("nexus-face-presence.ps1");
        if std::fs::write(&script_path, PRESENCE_PS1).is_err() {
            return FaceScenario::CameraError;
        }
        let script = script_path.to_string_lossy().to_string();
        match run_ps_line(&script, std::time::Duration::from_secs(8)) {
            Some(line) => presence_from_line(&line),
            None => FaceScenario::CameraError,
        }
    }
}

#[cfg(windows)]
const PRESENCE_PS1: &str = r#"
$ErrorActionPreference = 'Stop'
$cap = $null
try {
    Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null
    $null = [Windows.Media.Capture.MediaCapture, Windows.Media.Capture, ContentType = WindowsRuntime]
    $null = [Windows.Media.Capture.MediaCaptureInitializationSettings, Windows.Media.Capture, ContentType = WindowsRuntime]
    $null = [Windows.Media.Capture.StreamingCaptureMode, Windows.Media.Capture, ContentType = WindowsRuntime]
    $null = [Windows.Media.Capture.VideoFrame, Windows.Media.Capture, ContentType = WindowsRuntime]
    $null = [Windows.Media.FaceAnalysis.FaceDetector, Windows.Media.FaceAnalysis, ContentType = WindowsRuntime]
    $null = [Windows.Graphics.Imaging.SoftwareBitmap, Windows.Graphics.Imaging, ContentType = WindowsRuntime]
    $asOp = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
        $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
    })[0]
    $asAct = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
        $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction'
    })[0]
    function AwaitOp($op, $type) {
        $task = $asOp.MakeGenericMethod($type).Invoke($null, @($op))
        if (-not $task.Wait(5000)) { throw 'busy' }
        if ($task.IsFaulted) { throw $task.Exception.GetBaseException().Message }
        $task.Result
    }
    $cap = New-Object Windows.Media.Capture.MediaCapture
    $settings = New-Object Windows.Media.Capture.MediaCaptureInitializationSettings
    $settings.StreamingCaptureMode = [Windows.Media.Capture.StreamingCaptureMode]::Video
    $init = $cap.InitializeAsync($settings)
    $task = $asAct.Invoke($null, @($init))
    if (-not $task.Wait(5000)) { throw 'busy' }
    if ($task.IsFaulted) { throw $task.Exception.GetBaseException().Message }
    $frame = AwaitOp ($cap.GetPreviewFrameAsync()) ([Windows.Media.Capture.VideoFrame])
    $bitmap = $frame.SoftwareBitmap
    if ($null -eq $bitmap) { 'NOFACE'; return }
    $detector = AwaitOp ([Windows.Media.FaceAnalysis.FaceDetector]::CreateAsync()) ([Windows.Media.FaceAnalysis.FaceDetector])
    $faces = AwaitOp ($detector.DetectFacesAsync($bitmap)) ([System.Collections.Generic.IReadOnlyList[Windows.Media.FaceAnalysis.DetectedFace]])
    if ($null -ne $faces -and $faces.Count -gt 0) { 'FACE' } else { 'NOFACE' }
} catch {
    $m = "$_"
    if ($m -match 'busy|in use|0xC00D3704|0x80070020|timeout') { 'BUSY' } else { 'ERROR' }
} finally {
    if ($null -ne $cap) {
        try { $cap.Dispose() } catch {}
    }
}
"#;

#[cfg(windows)]
fn run_ps_line(script: &str, timeout: std::time::Duration) -> Option<String> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut command = Command::new("powershell.exe");
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            script,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(0x0800_0000);
    let mut child = command.spawn().ok()?;
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() >= timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(40)),
            Err(_) => return None,
        }
    };
    if !status.success() {
        return None;
    }
    let mut stdout = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut stdout);
    }
    stdout.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_string)
}

pub fn remote_session() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_REMOTESESSION};
        unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn ink(a: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a,
    }
}

/// The Face ID mark for `scenario` at `phase` (0..1).
pub fn face_glyph(scenario: FaceScenario, phase: f32) -> impl IntoElement {
    canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| paint_face(window, bounds, scenario, phase),
    )
    .w(px(20.0))
    .h(px(20.0))
    .flex_shrink_0()
}

fn map(bounds: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    let w = f32::from(bounds.size.width).max(1.0);
    let h = f32::from(bounds.size.height).max(1.0);
    point(
        bounds.origin.x + px(x / 24.0 * w),
        bounds.origin.y + px(y / 24.0 * h),
    )
}

fn stroke(window: &mut Window, color: Hsla, width: f32, build: impl FnOnce(&mut PathBuilder)) {
    let mut path = PathBuilder::stroke(px(width));
    build(&mut path);
    if let Ok(built) = path.build() {
        window.paint_path(built, color);
    }
}

fn paint_face(window: &mut Window, b: Bounds<Pixels>, scenario: FaceScenario, phase: f32) {
    if scenario == FaceScenario::Idle {
        return;
    }
    let pose = pose(scenario, phase);
    let color = ink(pose.alpha);
    let width = (f32::from(b.size.width) / 14.0).clamp(1.15, 2.1);
    let p = phase.clamp(0.0, 1.0);

    match scenario {
        FaceScenario::Success => {
            draw_check(window, b, color, width, p);
            return;
        }
        FaceScenario::Present => {
            draw_brackets(
                window,
                b,
                ink(0.35),
                width,
                FacePose {
                    ox: 0.0,
                    oy: 0.0,
                    expand: 0.0,
                    alpha: 0.35,
                },
            );
            draw_check(window, b, color, width, p);
            return;
        }
        FaceScenario::Enrolled => {
            draw_ring(window, b, ink(0.4), width * 0.65, 1.0);
            draw_check(window, b, color, width, p);
            return;
        }
        FaceScenario::Unlock => {
            draw_ring(window, b, ink(0.45), width * 0.7, p);
            draw_check(window, b, color, width, p);
            return;
        }
        FaceScenario::Locking => {
            draw_lock(window, b, color, width, false);
            return;
        }
        FaceScenario::TooManyAttempts => {
            draw_lock(window, b, color, width, true);
            return;
        }
        FaceScenario::NoCredentials => {
            draw_check(window, b, ink(0.45), width, 1.0);
            draw_slash(window, b, color, width);
            return;
        }
        _ => {}
    }

    draw_brackets(window, b, color, width, pose);
    match scenario {
        FaceScenario::Scanning => draw_scan(window, b, ink(1.0), width, p),
        FaceScenario::Attention => draw_eyes(window, b, color, p),
        FaceScenario::Obscured => draw_band(window, b, ink(0.9)),
        FaceScenario::Spoof => draw_cross(window, b, color, width),
        FaceScenario::Enrolling => draw_ring(window, b, color, width * 0.8, p),
        FaceScenario::NoEnrollment => draw_plus(window, b, color, width),
        FaceScenario::Absent => draw_dots(window, b, color, 1 + (p > 0.45) as i32),
        FaceScenario::RemoteSkip => draw_link(window, b, color, width),
        FaceScenario::CameraBusy => draw_bars(window, b, color, width),
        FaceScenario::CameraError | FaceScenario::ServiceDown => draw_slash(window, b, color, width),
        FaceScenario::Paused => draw_bars(window, b, color, width),
        _ => {}
    }
}

fn draw_brackets(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32, pose: FacePose) {
    let s = 5.2 - pose.expand;
    let e = 18.8 + pose.expand;
    let arm = 4.2;
    let (ox, oy) = (pose.ox, pose.oy);
    let corners = [
        [(s, s + arm), (s, s), (s + arm, s)],
        [(e - arm, s), (e, s), (e, s + arm)],
        [(e, e - arm), (e, e), (e - arm, e)],
        [(s + arm, e), (s, e), (s, e - arm)],
    ];
    for corner in corners {
        stroke(window, color, width, |path| {
            path.move_to(map(b, corner[0].0 + ox, corner[0].1 + oy));
            path.line_to(map(b, corner[1].0 + ox, corner[1].1 + oy));
            path.line_to(map(b, corner[2].0 + ox, corner[2].1 + oy));
        });
    }
}

fn draw_scan(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32, phase: f32) {
    let y = 7.0 + phase * 10.0;
    stroke(window, color, width, |path| {
        path.move_to(map(b, 7.4, y));
        path.line_to(map(b, 16.6, y));
    });
}

fn draw_check(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32, phase: f32) {
    let p1 = (7.0, 12.6);
    let p2 = (10.6, 16.3);
    let p3 = (17.4, 8.2);
    let t = phase.clamp(0.0, 1.0);
    if t < 0.42 {
        let u = t / 0.42;
        segment(window, b, color, width, p1, lerp2(p1, p2, u));
    } else {
        segment(window, b, color, width, p1, p2);
        let u = ((t - 0.42) / 0.58).min(1.0);
        segment(window, b, color, width, p2, lerp2(p2, p3, u));
    }
}

fn draw_slash(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32) {
    segment(window, b, color, width, (6.5, 17.5), (17.5, 6.5));
}

fn draw_cross(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32) {
    segment(window, b, color, width, (8.2, 8.2), (15.8, 15.8));
    segment(window, b, color, width, (15.8, 8.2), (8.2, 15.8));
}

fn draw_band(window: &mut Window, b: Bounds<Pixels>, color: Hsla) {
    stroke(window, color, 2.4, |path| {
        path.move_to(map(b, 6.0, 12.0));
        path.line_to(map(b, 18.0, 12.0));
    });
}

fn draw_eyes(window: &mut Window, b: Bounds<Pixels>, color: Hsla, phase: f32) {
    let open = if phase < 0.72 { 1.0 } else { 0.25 };
    for cx in [9.2, 14.8] {
        stroke(window, color, 1.3, |path| {
            path.move_to(map(b, cx - 1.3, 12.0));
            path.line_to(map(b, cx + 1.3, 12.0));
        });
        if open > 0.5 {
            stroke(window, color, 1.6, |path| {
                path.move_to(map(b, cx, 10.6));
                path.line_to(map(b, cx, 13.2));
            });
        }
    }
}

fn draw_ring(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32, phase: f32) {
    let sweep = 40.0 + phase * 280.0;
    let a0 = -90.0_f32;
    let a1 = a0 + sweep;
    let (s0, c0) = a0.to_radians().sin_cos();
    let (s1, c1) = a1.to_radians().sin_cos();
    let r = 7.2;
    let rr = px(r * f32::from(b.size.width) / 24.0);
    stroke(window, color, width, |path| {
        path.move_to(map(b, 12.0 + r * c0, 12.0 + r * s0));
        path.arc_to(
            point(rr, rr),
            px(0.0),
            sweep.abs() > 180.0,
            true,
            map(b, 12.0 + r * c1, 12.0 + r * s1),
        );
    });
}

fn draw_lock(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32, dots: bool) {
    stroke(window, color, width, |path| {
        path.move_to(map(b, 8.0, 11.5));
        path.line_to(map(b, 8.0, 18.5));
        path.line_to(map(b, 16.0, 18.5));
        path.line_to(map(b, 16.0, 11.5));
        path.line_to(map(b, 8.0, 11.5));
    });
    let r = 3.2;
    let rr = px(r * f32::from(b.size.width) / 24.0);
    stroke(window, color, width, |path| {
        path.move_to(map(b, 9.0, 11.5));
        path.arc_to(
            point(rr, rr),
            px(0.0),
            false,
            true,
            map(b, 15.0, 11.5),
        );
    });
    if dots {
        draw_dots(window, b, color, 3);
    }
}

fn draw_plus(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32) {
    segment(window, b, color, width, (12.0, 9.2), (12.0, 14.8));
    segment(window, b, color, width, (9.2, 12.0), (14.8, 12.0));
}

fn draw_dots(window: &mut Window, b: Bounds<Pixels>, color: Hsla, n: i32) {
    let n = n.clamp(1, 3);
    let start = 12.0 - (n - 1) as f32 * 1.6;
    for i in 0..n {
        let x = start + i as f32 * 3.2;
        segment(window, b, color, 2.2, (x, 12.0), (x + 0.1, 12.0));
    }
}

fn draw_link(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32) {
    segment(window, b, color, width, (9.0, 12.0), (15.0, 12.0));
    for cx in [8.2_f32, 15.8] {
        let r = 1.7;
        let rr = px(r * f32::from(b.size.width) / 24.0);
        stroke(window, color, width * 0.8, |path| {
            path.move_to(map(b, cx + r, 12.0));
            path.arc_to(
                point(rr, rr),
                px(0.0),
                true,
                true,
                map(b, cx - r, 12.0),
            );
            path.arc_to(
                point(rr, rr),
                px(0.0),
                true,
                true,
                map(b, cx + r, 12.0),
            );
        });
    }
}

fn draw_bars(window: &mut Window, b: Bounds<Pixels>, color: Hsla, width: f32) {
    segment(window, b, color, width, (10.2, 9.0), (10.2, 15.0));
    segment(window, b, color, width, (13.8, 9.0), (13.8, 15.0));
}

fn segment(
    window: &mut Window,
    b: Bounds<Pixels>,
    color: Hsla,
    width: f32,
    from: (f32, f32),
    to: (f32, f32),
) {
    stroke(window, color, width, |path| {
        path.move_to(map(b, from.0, from.1));
        path.line_to(map(b, to.0, to.1));
    });
}

fn lerp2(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scenario_has_its_own_motion_and_a_short_hold() {
        let mut seen = std::collections::HashSet::new();
        for scenario in FaceScenario::ALL {
            assert!(
                seen.insert(scenario.motion()),
                "shared motion for {scenario:?}"
            );
            if scenario == FaceScenario::Idle {
                assert_eq!(scenario.hold_secs(), 0.0);
            } else {
                let hold = scenario.hold_secs();
                assert!((0.8..=1.7).contains(&hold), "{scenario:?} held {hold}");
            }
        }
        assert_eq!(seen.len(), FaceScenario::ALL.len());
    }

    #[test]
    fn shake_approach_and_dim_poses_differ() {
        let shake = pose(FaceScenario::NotRecognized, 0.2);
        let approach = pose(FaceScenario::MoveCloser, 0.2);
        let dim = pose(FaceScenario::Paused, 0.2);
        let spoof = pose(FaceScenario::Spoof, 0.2);
        assert!(shake.ox.abs() > 0.5);
        assert!(approach.expand > 0.4);
        assert!(dim.alpha < 0.5);
        assert!(spoof.expand > 0.0);
        assert_ne!(shake.ox, spoof.ox);
    }

    #[test]
    fn two_absences_lock_and_a_match_or_skip_clears_the_count() {
        let mut gate = PresenceGate::default();
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::NoFace),
            FaceScenario::Absent
        );
        assert_eq!(gate.strikes, 1);
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::NoMatch { real: true }),
            FaceScenario::Locking
        );
        assert_eq!(gate.locks, 1);
        assert_eq!(gate.strikes, 0);

        assert_eq!(
            gate.on_probe(2, None, FaceProbe::NoFace),
            FaceScenario::Absent
        );
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::Match),
            FaceScenario::Present
        );
        assert_eq!(gate.strikes, 0);

        assert_eq!(
            gate.on_probe(2, Some(FaceSkip::Remote), FaceProbe::NoFace),
            FaceScenario::RemoteSkip
        );
        assert_eq!(gate.strikes, 0);
        assert_eq!(
            gate.on_probe(2, Some(FaceSkip::Paused), FaceProbe::NoFace),
            FaceScenario::Paused
        );
    }

    #[test]
    fn spoof_counts_as_a_miss_but_a_dead_camera_does_not_lock() {
        let mut gate = PresenceGate::default();
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::Spoof),
            FaceScenario::Spoof
        );
        assert_eq!(gate.locks, 0);
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::Unavailable),
            FaceScenario::ServiceDown
        );
        assert_eq!(gate.strikes, 1);
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::CameraBusy),
            FaceScenario::CameraBusy
        );
        assert_eq!(gate.strikes, 1);
        assert_eq!(gate.locks, 0);
        assert_eq!(
            gate.on_probe(2, None, FaceProbe::NoEnrollment),
            FaceScenario::NoEnrollment
        );
        assert_eq!(gate.locks, 0);
    }

    #[test]
    fn verify_maps_match_spoof_and_too_many_tries() {
        let mut gate = PresenceGate::default();
        assert_eq!(
            gate.on_verify(FaceProbe::Match, 1, 5),
            FaceScenario::Unlock
        );
        assert_eq!(
            gate.on_verify(FaceProbe::NoMatch { real: true }, 1, 5),
            FaceScenario::NotRecognized
        );
        assert_eq!(
            gate.on_verify(FaceProbe::NoMatch { real: false }, 2, 5),
            FaceScenario::Spoof
        );
        assert_eq!(
            gate.on_verify(FaceProbe::NoCredentials, 1, 5),
            FaceScenario::NoCredentials
        );
        assert_eq!(
            gate.on_verify(FaceProbe::NoFace, 5, 5),
            FaceScenario::TooManyAttempts
        );
        assert_eq!(
            gate.on_verify(FaceProbe::Match, 5, 5),
            FaceScenario::Unlock
        );
    }

    #[test]
    fn a_reel_plays_the_queue_then_returns_to_idle() {
        let mut reel = FaceReel::default();
        reel.play(10.0, FaceScenario::Scanning);
        reel.enqueue(FaceScenario::NoEnrollment);
        assert!(reel.showing(10.2));
        assert_eq!(reel.scenario(), FaceScenario::Scanning);
        reel.tick(10.0 + FaceScenario::Scanning.hold_secs() + 0.01);
        assert_eq!(reel.scenario(), FaceScenario::NoEnrollment);
        reel.tick(10.0 + FaceScenario::Scanning.hold_secs() + FaceScenario::NoEnrollment.hold_secs() + 0.05);
        assert_eq!(reel.scenario(), FaceScenario::Idle);
        assert!(!reel.showing(100.0));
    }

    #[test]
    fn a_late_followup_still_plays_after_idle() {
        let mut reel = FaceReel::default();
        reel.enqueue(FaceScenario::CameraError);
        reel.tick(3.0);
        assert_eq!(reel.scenario(), FaceScenario::CameraError);
    }

    #[test]
    fn camera_followup_never_pretends_to_match() {
        assert_eq!(followup_for_camera(Some(true)), FaceScenario::NoEnrollment);
        assert_eq!(followup_for_camera(Some(false)), FaceScenario::CameraError);
        assert_eq!(followup_for_camera(None), FaceScenario::ServiceDown);
    }

    #[test]
    fn presence_line_never_unlocks() {
        assert_eq!(presence_from_line("FACE"), FaceScenario::Present);
        assert_eq!(presence_from_line("NOFACE"), FaceScenario::NoFace);
        assert_eq!(presence_from_line("BUSY"), FaceScenario::CameraBusy);
        assert_eq!(presence_from_line("ERROR"), FaceScenario::CameraError);
        assert_eq!(presence_from_line("MATCH"), FaceScenario::CameraError);
        assert_ne!(presence_from_line("FACE"), FaceScenario::Unlock);
    }
}
