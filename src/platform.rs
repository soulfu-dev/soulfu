// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Everything that talks to the operating system: the window, input devices and sound output.

use crate::playtest;
use crate::scancode::{self, scancode_from};
use crate::sound::Mixer;
use crate::win32::*;
use std::cell::RefCell;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// What the player did, in the order it happened.
#[derive(Debug, PartialEq)]
pub enum Event {
    /// A key went down or up.  `character` is what it types, if anything.
    Key {
        scancode: usize,
        down: bool,
        character: Option<u8>,
    },
    /// Pointer position in pixels.
    MouseMoved {
        x: f32,
        y: f32,
    },
    /// Buttons are 0 for left, 1 for middle and 2 for right.
    MouseButton {
        button: usize,
        down: bool,
    },
    Resized {
        w: i32,
        h: i32,
    },
    Quit,
}

pub struct WindowOptions {
    pub width: u32,
    pub height: u32,
    pub color_bits: u8,
    pub depth_bits: u8,
    pub stencil: bool,
    pub full_screen: bool,
}

#[derive(Default)]
pub struct Platform {
    display: Option<Display>,
    gamepads: Gamepads,
    audio: Option<Audio>,
}

impl Platform {
    /// Size of the main monitor in pixels.
    pub fn desktop_size(&self) -> (u32, u32) {
        if playtest::active() {
            return (1920, 1080);
        }
        // Fails harmlessly if it was already set
        unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_PER_MONITOR_V2) };
        unsafe { (GetSystemMetrics(SM_CXSCREEN) as u32, GetSystemMetrics(SM_CYSCREEN) as u32) }
    }

    /// Opens the game window and makes its OpenGL context current.  Returns the window's size.
    pub fn open_window(&mut self, options: &WindowOptions) -> Result<(u32, u32), String> {
        if playtest::active() {
            return Ok((options.width, options.height));
        }
        self.display = None;
        let desktop = self.desktop_size();
        let display = Display::open(options, desktop)?;
        let size = display.size();
        self.display = Some(display);
        Ok(size)
    }

    /// Shows the finished frame.
    pub fn swap_buffers(&mut self) {
        if let Some(display) = &self.display {
            unsafe { SwapBuffers(display.dc) };
        }
        // Keeps the window alive while the game is loading
        pump();
    }

    /// Moves the pointer to a pixel of the window.
    pub fn warp_mouse(&mut self, x: i32, y: i32) {
        if playtest::active() {
            return;
        }
        let Some(display) = &self.display else { return };
        let mut point = POINT { x, y };
        if unsafe { ClientToScreen(display.window, &mut point) != 0 && SetCursorPos(point.x, point.y) != 0 } {
            QUEUE.with_borrow_mut(|queue| queue.warped_to = Some((x, y)));
        }
    }

    /// Takes the events since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        if playtest::active() {
            return playtest::take_events();
        }
        pump();
        QUEUE.with_borrow_mut(|queue| std::mem::take(&mut queue.events))
    }

    /// TRUE while a mouse button is held.
    pub fn mouse_button_down(&self, button: usize) -> bool {
        if playtest::active() {
            return playtest::mouse_button_down(button);
        }
        QUEUE.with_borrow(|queue| queue.buttons_down.get(button) == Some(&true))
    }

    /// Current state of the game controllers.
    pub fn read_gamepads(&mut self) -> [Option<Gamepad>; MAX_GAMEPAD] {
        if playtest::active() {
            return playtest::gamepads();
        }
        self.gamepads.read()
    }

    /// Starts playing the mixer's output.
    pub fn open_audio(&mut self, mixer: Arc<Mutex<Mixer>>) -> Result<(), String> {
        if playtest::active() {
            playtest::open_audio(mixer);
            return Ok(());
        }
        self.audio = Some(Audio::open(mixer)?);
        Ok(())
    }
}

// ---- window

struct Display {
    window: Handle,
    dc: Handle,
    context: Handle,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Shows an error in a window of its own, because the game doesn't have a console.
pub fn show_error(text: &str) {
    if playtest::active() {
        // Nobody is there to close it
        return;
    }
    const MB_ICONERROR: u32 = 0x10;
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("SoulFu").as_ptr(), MB_ICONERROR) };
}

impl Display {
    fn open(options: &WindowOptions, desktop: (u32, u32)) -> Result<Display, String> {
        let error = |what: &str| format!("{what} failed: {}", std::io::Error::last_os_error());
        let (class, title) = (wide("SoulFu"), wide("SoulFu"));
        let (desktop_w, desktop_h) = (desktop.0 as i32, desktop.1 as i32);
        let (style, area) = if options.full_screen {
            (WS_POPUP, RECT { left: 0, top: 0, right: desktop_w, bottom: desktop_h })
        } else {
            let mut area = RECT { left: 0, top: 0, right: options.width as i32, bottom: options.height as i32 };
            unsafe { AdjustWindowRect(&mut area, WS_OVERLAPPEDWINDOW, 0) };
            let (w, h) = (area.right - area.left, area.bottom - area.top);
            let (left, top) = (((desktop_w - w) / 2).max(0), ((desktop_h - h) / 2).max(0));
            (WS_OVERLAPPEDWINDOW, RECT { left, top, right: left + w, bottom: top + h })
        };
        unsafe {
            let instance = GetModuleHandleW(null());
            let icon = window_icon();
            // Registering a second time fails, but then the first one is still there
            RegisterClassExW(&WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_OWNDC,
                lpfnWndProc: Some(window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: instance,
                hIcon: icon,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class.as_ptr(),
                hIconSm: icon,
            });
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                style,
                area.left,
                area.top,
                area.right - area.left,
                area.bottom - area.top,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if window.is_null() {
                return Err(error("CreateWindowEx"));
            }
            // From here on, dropping this cleans up
            let mut display = Display { window, dc: GetDC(window), context: null_mut() };

            // The renderer uses the old fixed function pipeline, so the oldest way of making a
            // context is also the right one
            let format = PIXELFORMATDESCRIPTOR {
                nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
                nVersion: 1,
                dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
                cColorBits: options.color_bits,
                cDepthBits: options.depth_bits,
                cStencilBits: if options.stencil { 8 } else { 0 },
                ..Default::default()
            };
            let index = ChoosePixelFormat(display.dc, &format);
            if index == 0 || SetPixelFormat(display.dc, index, &format) == 0 {
                return Err(error("SetPixelFormat"));
            }
            display.context = wglCreateContext(display.dc);
            if display.context.is_null() || wglMakeCurrent(display.dc, display.context) == 0 {
                return Err(error("wglCreateContext"));
            }

            // Wait for the monitor between frames
            let swap_interval = wglGetProcAddress(c"wglSwapIntervalEXT".as_ptr().cast());
            if !swap_interval.is_null() {
                let swap_interval: extern "system" fn(i32) -> i32 = std::mem::transmute(swap_interval);
                swap_interval(1);
            }
            ShowWindow(window, SW_SHOW);
            SetForegroundWindow(window);
            Ok(display)
        }
    }

    fn size(&self) -> (u32, u32) {
        let mut area = RECT::default();
        unsafe { GetClientRect(self.window, &mut area) };
        (area.right.max(1) as u32, area.bottom.max(1) as u32)
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            if !self.context.is_null() {
                wglMakeCurrent(null_mut(), null_mut());
                wglDeleteContext(self.context);
            }
            ReleaseDC(self.window, self.dc);
            DestroyWindow(self.window);
        }
    }
}

/// The 32x32 true color picture in Chest.ico, for the title bar and task switcher.
fn window_icon() -> Handle {
    let file = include_bytes!("../Chest.ico");
    let count = u16::from_le_bytes([file[4], file[5]]) as usize;
    let number = |bytes: &[u8]| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    file[6..]
        .as_chunks::<16>()
        .0
        .iter()
        .take(count)
        .find(|entry| entry[0] == 32 && entry[6] == 32)
        .and_then(|entry| file.get(number(&entry[12..]) as usize..)?.get(..number(&entry[8..]) as usize))
        .map_or(null_mut(), |image| unsafe {
            CreateIconFromResourceEx(image.as_ptr(), image.len() as u32, 1, 0x0003_0000, 32, 32, 0)
        })
}

// ---- keyboard and mouse

#[derive(Default)]
struct Queue {
    events: Vec<Event>,
    keys_down: Vec<usize>,
    buttons_down: [bool; 3],
    /// Where we just put the pointer: arriving there isn't a movement.
    warped_to: Option<(i32, i32)>,
}

thread_local! {
    static QUEUE: RefCell<Queue> = RefCell::default();
}

/// Handles waiting window messages.
fn pump() {
    let mut message = MSG { hwnd: null_mut(), message: 0, wParam: 0, lParam: 0, time: 0, pt: POINT::default() };
    unsafe {
        while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&message);
        }
    }

    // Windows forgets to mention one of the shift keys when both were held
    for (scancode, key) in [(scancode::SCANCODE_LSHIFT, VK_LSHIFT), (scancode::SCANCODE_RSHIFT, VK_RSHIFT)] {
        if unsafe { GetKeyState(key as i32) } >= 0 {
            QUEUE.with_borrow_mut(|queue| queue.key_up(scancode));
        }
    }
}

unsafe extern "system" fn window_proc(window: Handle, message: u32, w: usize, l: isize) -> isize {
    // The queue must not be borrowed while calling Windows, which may call us again
    let push = |event: Event| QUEUE.with_borrow_mut(|queue| queue.events.push(event));
    let button = |button: usize, down: bool| {
        let any_down = QUEUE.with_borrow_mut(|queue| {
            queue.buttons_down[button] = down;
            queue.events.push(Event::MouseButton { button, down });
            queue.buttons_down.contains(&true)
        });
        // Keep hearing about the mouse when it's dragged out of the window
        if any_down {
            SetCapture(window);
        } else {
            ReleaseCapture();
        }
        0
    };
    match message {
        WM_CLOSE => push(Event::Quit),
        WM_ERASEBKGND => return 1,
        WM_SIZE if w != SIZE_MINIMIZED => {
            let (width, height) = ((l & 0xFFFF) as i32, (l >> 16 & 0xFFFF) as i32);
            if width > 0 && height > 0 {
                push(Event::Resized { w: width, h: height });
            }
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            key_down(w as u32, l);
            // Alt+F4 and such
            if message == WM_SYSKEYDOWN {
                return DefWindowProcW(window, message, w, l);
            }
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if let Some(scancode) = message_scancode(w as u32, l) {
                QUEUE.with_borrow_mut(|queue| queue.key_up(scancode));
            }
        }
        WM_KILLFOCUS => QUEUE.with_borrow_mut(Queue::release_all),
        // Alt and F10 are ordinary keys here, and people with gamepads don't touch the keyboard
        WM_SYSCOMMAND if matches!(w & 0xFFF0, SC_KEYMENU | SC_SCREENSAVE | SC_MONITORPOWER) => {}
        WM_MOUSEMOVE => {
            let (x, y) = (l as i16 as i32, (l >> 16) as i16 as i32);
            QUEUE.with_borrow_mut(|queue| {
                if queue.warped_to.take() != Some((x, y)) {
                    queue.events.push(Event::MouseMoved { x: x as f32, y: y as f32 });
                }
            });
        }
        WM_LBUTTONDOWN => return button(0, true),
        WM_LBUTTONUP => return button(0, false),
        WM_MBUTTONDOWN => return button(1, true),
        WM_MBUTTONUP => return button(1, false),
        WM_RBUTTONDOWN => return button(2, true),
        WM_RBUTTONUP => return button(2, false),
        // The game draws its own cursor
        WM_SETCURSOR if l & 0xFFFF == HTCLIENT => {
            SetCursor(null_mut());
            return 1;
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

/// Which key a keyboard message is about.
fn message_scancode(key: u32, l: isize) -> Option<usize> {
    let mut code = (l >> 16 & 0x1FF) as u32;
    if code & 0xFF == 0 {
        // Made up by a program, like an on-screen keyboard
        let mapped = unsafe { MapVirtualKeyW(key, MAPVK_VK_TO_VSC_EX) };
        code = mapped & 0xFF | if mapped & 0xFF00 != 0 { 0x100 } else { 0 };
    }
    scancode_from(code)
}

fn key_down(key: u32, l: isize) {
    let Some(scancode) = message_scancode(key, l) else { return };
    let keypad = (scancode::SCANCODE_KP_FIRST..=scancode::SCANCODE_KP_LAST).contains(&scancode);
    let character = if keypad { None } else { typed_character(key, (l >> 16 & 0xFF) as u32) };
    QUEUE.with_borrow_mut(|queue| {
        if !queue.keys_down.contains(&scancode) {
            queue.keys_down.push(scancode);
        }
        queue.events.push(Event::Key { scancode, down: true, character });
    });
}

/// The ASCII character a key types on the player's keyboard layout.
fn typed_character(key: u32, scancode: u32) -> Option<u8> {
    if key == VK_DELETE {
        return Some(127);
    }
    let mut state = [0u8; 256];
    unsafe { GetKeyboardState(state.as_mut_ptr()) };
    // Caps lock never did anything, and Ctrl+C is still a C.  Ctrl+Alt is how AltGr looks
    state[VK_CAPITAL] = 0;
    if state[VK_MENU] & 0x80 == 0 {
        for control in [VK_CONTROL, VK_LCONTROL, VK_RCONTROL] {
            state[control] = 0;
        }
    }
    let mut text = [0u16; 8];
    let length = unsafe { ToUnicode(key, scancode, state.as_ptr(), text.as_mut_ptr(), 8, TOUNICODE_KEEP_STATE) };
    match (length, text[0]) {
        (1, c @ (8 | 13 | 32..=126)) => Some(c as u8),
        _ => None,
    }
}

impl Queue {
    fn key_up(&mut self, scancode: usize) {
        if let Some(i) = self.keys_down.iter().position(|key| *key == scancode) {
            self.keys_down.remove(i);
            self.events.push(Event::Key { scancode, down: false, character: None });
        }
    }

    /// Nobody tells us about keys that are let go in other windows.
    fn release_all(&mut self) {
        for scancode in std::mem::take(&mut self.keys_down) {
            self.events.push(Event::Key { scancode, down: false, character: None });
        }
        for button in 0..self.buttons_down.len() {
            if std::mem::take(&mut self.buttons_down[button]) {
                self.events.push(Event::MouseButton { button, down: false });
            }
        }
    }
}

// ---- game controllers

/// Button numbers start at 1, in the order of an Xbox controller: A, B, X, Y, LB, RB, Back,
/// Start, left stick, right stick.  These act like buttons too:
pub const PAD_BUTTON_UP: u32 = 20;
pub const PAD_BUTTON_DOWN: u32 = 21;
pub const PAD_BUTTON_LEFT: u32 = 22;
pub const PAD_BUTTON_RIGHT: u32 = 23;
pub const PAD_BUTTON_LEFT_TRIGGER: u32 = 26;
pub const PAD_BUTTON_RIGHT_TRIGGER: u32 = 29;

pub const MAX_GAMEPAD: usize = 4;

#[derive(Clone, Copy, Default)]
pub struct Gamepad {
    /// Bit 1 is button 1.
    pub buttons: u32,
    /// Stick positions from -1.0 to 1.0, where positive y is down.
    pub left: [f32; 2],
    pub right: [f32; 2],
}

/// XInput has four controllers.  Other kinds are only used when there are none of those, because
/// Windows lists every XInput controller a second time as a plain joystick.
#[derive(Default)]
struct Gamepads {
    pads: [Option<Gamepad>; MAX_GAMEPAD],
    /// TRUE if these are plain joysticks.
    plain: bool,
    last_search: Option<Instant>,
}

/// XInput button bits, and the button numbers they get.
const XINPUT_BUTTONS: [(u16, u32); 14] = [
    (0x1000, 1),
    (0x2000, 2),
    (0x4000, 3),
    (0x8000, 4),
    (0x0100, 5),
    (0x0200, 6),
    (0x0020, 7),
    (0x0010, 8),
    (0x0040, 9),
    (0x0080, 10),
    (0x0001, PAD_BUTTON_UP),
    (0x0002, PAD_BUTTON_DOWN),
    (0x0004, PAD_BUTTON_LEFT),
    (0x0008, PAD_BUTTON_RIGHT),
];

fn read_xinput(user: u32) -> Option<Gamepad> {
    let mut state = XINPUT_STATE::default();
    if unsafe { XInputGetState(user, &mut state) } != 0 {
        return None;
    }
    let mut buttons = 0;
    for (bit, button) in XINPUT_BUTTONS {
        buttons |= ((state.wButtons & bit != 0) as u32) << button;
    }
    buttons |= ((state.bLeftTrigger > 133) as u32) << PAD_BUTTON_LEFT_TRIGGER;
    buttons |= ((state.bRightTrigger > 133) as u32) << PAD_BUTTON_RIGHT_TRIGGER;
    let axis = |value: i16| (value as f32 / 32767.0).max(-1.0);
    Some(Gamepad {
        buttons,
        left: [axis(state.sThumbLX), -axis(state.sThumbLY)],
        right: [axis(state.sThumbRX), -axis(state.sThumbRY)],
    })
}

fn read_joystick(joystick: u32) -> Option<Gamepad> {
    let mut info = JOYINFOEX { dwSize: size_of::<JOYINFOEX>() as u32, dwFlags: JOY_RETURNALL, ..Default::default() };
    if unsafe { joyGetPosEx(joystick, &mut info) } != 0 {
        return None;
    }
    // The hat's angle in hundredths of degrees, clockwise from up
    let mut buttons = (info.dwButtons & 0x7FFFF) << 1 & 0xFFFFF;
    if info.dwPOV < 36000 {
        let direction = (info.dwPOV + 2250) / 4500 % 8;
        buttons |= (matches!(direction, 7 | 0 | 1) as u32) << PAD_BUTTON_UP;
        buttons |= (matches!(direction, 1..=3) as u32) << PAD_BUTTON_RIGHT;
        buttons |= (matches!(direction, 3..=5) as u32) << PAD_BUTTON_DOWN;
        buttons |= (matches!(direction, 5..=7) as u32) << PAD_BUTTON_LEFT;
    }
    let axis = |value: u32| (value as f32 - 32767.5) / 32767.5;
    Some(Gamepad { buttons, left: [axis(info.axes[0]), axis(info.axes[1])], right: [0.0; 2] })
}

impl Gamepads {
    fn read(&mut self) -> [Option<Gamepad>; MAX_GAMEPAD] {
        // Asking about controllers that aren't there is slow, so look for new ones now and then
        let search = self.last_search.is_none_or(|time| time.elapsed() > Duration::from_secs(2));
        if search {
            self.last_search = Some(Instant::now());
            self.pads = std::array::from_fn(|i| read_xinput(i as u32));
            self.plain = self.pads.iter().all(Option::is_none);
        }
        for (i, pad) in self.pads.iter_mut().enumerate() {
            if self.plain && search || pad.is_some() {
                *pad = if self.plain { read_joystick(i as u32) } else { read_xinput(i as u32) };
            }
        }
        self.pads
    }
}

// ---- sound

/// A thread that keeps the sound card supplied.
struct Audio {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

const AUDIO_BLOCKS: usize = 4;
/// Samples per block, counting left and right.
const AUDIO_BLOCK_SIZE: usize = 1024;

impl Audio {
    fn open(mixer: Arc<Mutex<Mixer>>) -> Result<Audio, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let (stopped, (opened, result)) = (stop.clone(), std::sync::mpsc::channel());
        let thread = std::thread::spawn(move || match WaveOut::open() {
            Ok(mut out) => {
                let _ = opened.send(Ok(()));
                while !stopped.load(Ordering::Relaxed) {
                    out.refill(&mixer);
                }
            }
            Err(e) => {
                let _ = opened.send(Err(e));
            }
        });
        result.recv().unwrap_or_else(|_| Err("audio thread died".into()))?;
        Ok(Audio { stop, thread: Some(thread) })
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct WaveOut {
    out: Handle,
    /// Signaled whenever a block has finished playing.
    event: Handle,
    /// Windows holds pointers to both of these while a block is queued, so they never move.
    headers: Box<[WAVEHDR]>,
    samples: Box<[[i16; AUDIO_BLOCK_SIZE]]>,
}

const HEADER_SIZE: u32 = size_of::<WAVEHDR>() as u32;

impl WaveOut {
    fn open() -> Result<WaveOut, String> {
        let format = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 2,
            nSamplesPerSec: 22050,
            nAvgBytesPerSec: 22050 * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut samples = vec![[0; AUDIO_BLOCK_SIZE]; AUDIO_BLOCKS].into_boxed_slice();
        let headers = samples.iter_mut().map(|block| WAVEHDR {
            lpData: block.as_mut_ptr(),
            dwBufferLength: AUDIO_BLOCK_SIZE as u32 * 2,
            dwBytesRecorded: 0,
            dwUser: 0,
            dwFlags: 0,
            dwLoops: 0,
            lpNext: null_mut(),
            reserved: 0,
        });
        let headers = headers.collect();
        let mut out = null_mut();
        unsafe {
            let event = CreateEventW(null(), 0, 0, null());
            let error = waveOutOpen(&mut out, WAVE_MAPPER, &format, event as usize, 0, CALLBACK_EVENT);
            if error != 0 {
                CloseHandle(event);
                return Err(format!("waveOutOpen gave error {error}"));
            }
            let mut wave = WaveOut { out, event, headers, samples };
            for header in wave.headers.iter_mut() {
                waveOutPrepareHeader(out, header, HEADER_SIZE);
                header.dwFlags |= WHDR_DONE;
            }
            Ok(wave)
        }
    }

    /// Queues more samples in the blocks that are done, then waits for the next one.
    fn refill(&mut self, mixer: &Mutex<Mixer>) {
        for i in 0..AUDIO_BLOCKS {
            // Windows changes the flags from another thread
            let header: *mut WAVEHDR = &mut self.headers[i];
            unsafe {
                if (&raw const (*header).dwFlags).read_volatile() & WHDR_DONE == 0 {
                    continue;
                }
                if let Ok(mut mixer) = mixer.lock() {
                    mixer.read(&mut self.samples[i]);
                }
                waveOutWrite(self.out, header, HEADER_SIZE);
            }
        }
        unsafe { WaitForSingleObject(self.event, 100) };
    }
}

impl Drop for WaveOut {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.out);
            for header in self.headers.iter_mut() {
                waveOutUnprepareHeader(self.out, header, HEADER_SIZE);
            }
            waveOutClose(self.out);
            CloseHandle(self.event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gl;

    #[link(name = "user32")]
    extern "system" {
        fn SendMessageW(window: Handle, message: u32, w: usize, l: isize) -> isize;
    }

    fn small_window(platform: &mut Platform) -> Handle {
        let options = WindowOptions {
            width: 320,
            height: 240,
            color_bits: 24,
            depth_bits: 24,
            stencil: true,
            full_screen: false,
        };
        assert_eq!(platform.open_window(&options), Ok((320, 240)));
        platform.display.as_ref().unwrap().window
    }

    #[test]
    #[ignore = "opens a window for a moment"]
    fn messages_become_events() {
        let mut platform = Platform::default();
        let window = small_window(&mut platform);
        platform.take_events();
        let send = |message, w, l| unsafe { SendMessageW(window, message, w, l) };
        let at = |x: i32, y: i32| (y << 16 | x & 0xFFFF) as isize;

        send(WM_KEYDOWN, 'W' as usize, 0x11 << 16 | 1);
        send(WM_KEYUP, 'W' as usize, 0x11 << 16 | 1);
        send(WM_KEYDOWN, 0x26, 0x148 << 16 | 1);
        send(WM_KILLFOCUS, 0, 0);
        send(WM_MOUSEMOVE, 0, at(12, 34));
        send(WM_RBUTTONDOWN, 0, at(12, 34));
        assert!(platform.mouse_button_down(2) && !platform.mouse_button_down(0));
        send(WM_MOUSEMOVE, 0, at(-5, 7));
        send(WM_RBUTTONUP, 0, at(-5, 7));
        send(WM_CLOSE, 0, 0);
        let events: Vec<Event> =
            platform.take_events().into_iter().filter(|event| !matches!(event, Event::Resized { .. })).collect();
        let key = |scancode, down, character| Event::Key { scancode, down, character };
        assert_eq!(
            events,
            [
                key(scancode::SCANCODE_W, true, Some(b'w')),
                key(scancode::SCANCODE_W, false, None),
                key(scancode::SCANCODE_UP, true, None),
                key(scancode::SCANCODE_UP, false, None),
                Event::MouseMoved { x: 12.0, y: 34.0 },
                Event::MouseButton { button: 2, down: true },
                Event::MouseMoved { x: -5.0, y: 7.0 },
                Event::MouseButton { button: 2, down: false },
                Event::Quit,
            ]
        );
    }

    #[test]
    #[ignore = "plays silence for a moment"]
    fn audio_asks_for_sound() {
        let mut platform = Platform::default();
        platform.open_audio(Arc::default()).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        platform.audio = None;
    }

    #[test]
    #[ignore = "opens a window for a moment"]
    fn windows_can_be_reopened_and_drawn_on() {
        for _ in 0..2 {
            let mut platform = Platform::default();
            small_window(&mut platform);
            gl::clear_color(1.0, 0.0, 0.0, 1.0);
            platform.swap_buffers();
            assert!(!gl::get_string(gl::VERSION).is_empty());
        }
    }
}
