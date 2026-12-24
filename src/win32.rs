// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! The few Windows functions the game needs, declared by hand so there's nothing to install.

#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type Handle = *mut c_void;
pub type WindowProc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<WindowProc>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: Handle,
    pub hIcon: Handle,
    pub hCursor: Handle,
    pub hbrBackground: Handle,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: Handle,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: Handle,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
#[derive(Default)]
pub struct PIXELFORMATDESCRIPTOR {
    pub nSize: u16,
    pub nVersion: u16,
    pub dwFlags: u32,
    pub iPixelType: u8,
    pub cColorBits: u8,
    /// Red, green, blue and alpha sizes and positions.
    pub color: [u8; 8],
    /// Accumulation buffer sizes.
    pub accum: [u8; 5],
    pub cDepthBits: u8,
    pub cStencilBits: u8,
    pub cAuxBuffers: u8,
    pub iLayerType: u8,
    pub bReserved: u8,
    pub masks: [u32; 3],
}

#[repr(C)]
pub struct WAVEFORMATEX {
    pub wFormatTag: u16,
    pub nChannels: u16,
    pub nSamplesPerSec: u32,
    pub nAvgBytesPerSec: u32,
    pub nBlockAlign: u16,
    pub wBitsPerSample: u16,
    pub cbSize: u16,
}

#[repr(C)]
pub struct WAVEHDR {
    pub lpData: *mut i16,
    pub dwBufferLength: u32,
    pub dwBytesRecorded: u32,
    pub dwUser: usize,
    pub dwFlags: u32,
    pub dwLoops: u32,
    pub lpNext: *mut WAVEHDR,
    pub reserved: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct XINPUT_STATE {
    pub dwPacketNumber: u32,
    pub wButtons: u16,
    pub bLeftTrigger: u8,
    pub bRightTrigger: u8,
    pub sThumbLX: i16,
    pub sThumbLY: i16,
    pub sThumbRX: i16,
    pub sThumbRY: i16,
}

#[repr(C)]
#[derive(Default)]
pub struct JOYINFOEX {
    pub dwSize: u32,
    pub dwFlags: u32,
    /// Axis positions: X, Y, Z, R, U and V.
    pub axes: [u32; 6],
    pub dwButtons: u32,
    pub dwButtonNumber: u32,
    pub dwPOV: u32,
    pub reserved: [u32; 2],
}

pub const WM_SIZE: u32 = 0x0005;
pub const WM_KILLFOCUS: u32 = 0x0008;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_SYSCOMMAND: u32 = 0x0112;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_MBUTTONUP: u32 = 0x0208;

pub const SC_SCREENSAVE: usize = 0xF140;
pub const SC_MONITORPOWER: usize = 0xF170;
pub const SC_KEYMENU: usize = 0xF100;
pub const SIZE_MINIMIZED: usize = 1;
pub const HTCLIENT: isize = 1;

pub const CS_OWNDC: u32 = 0x0020;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const SW_SHOW: i32 = 5;
pub const PM_REMOVE: u32 = 1;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const IDC_ARROW: *const u16 = 32512 as *const u16;
/// Lets windows use real pixels on scaled displays.
pub const DPI_AWARENESS_PER_MONITOR_V2: isize = -4;

pub const VK_CONTROL: usize = 0x11;
pub const VK_MENU: usize = 0x12;
pub const VK_CAPITAL: usize = 0x14;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_LSHIFT: usize = 0xA0;
pub const VK_RSHIFT: usize = 0xA1;
pub const VK_LCONTROL: usize = 0xA2;
pub const VK_RCONTROL: usize = 0xA3;
pub const MAPVK_VK_TO_VSC_EX: u32 = 4;
/// Keeps ToUnicode from changing what the next key types.
pub const TOUNICODE_KEEP_STATE: u32 = 4;

pub const PFD_DOUBLEBUFFER: u32 = 0x01;
pub const PFD_DRAW_TO_WINDOW: u32 = 0x04;
pub const PFD_SUPPORT_OPENGL: u32 = 0x20;

pub const WAVE_MAPPER: u32 = u32::MAX;
pub const CALLBACK_EVENT: u32 = 0x0005_0000;
pub const WHDR_DONE: u32 = 1;

pub const JOY_RETURNALL: u32 = 0xFF;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
    pub fn CreateEventW(attributes: *const c_void, manual: i32, initial: i32, name: *const u16) -> Handle;
    pub fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    pub fn CloseHandle(handle: Handle) -> i32;
}

#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: *const c_void,
    ) -> Handle;
    pub fn MessageBoxW(window: Handle, text: *const u16, title: *const u16, kind: u32) -> i32;
    pub fn DestroyWindow(window: Handle) -> i32;
    pub fn DefWindowProcW(window: Handle, message: u32, w: usize, l: isize) -> isize;
    pub fn AdjustWindowRect(rect: *mut RECT, style: u32, menu: i32) -> i32;
    pub fn ShowWindow(window: Handle, command: i32) -> i32;
    pub fn SetForegroundWindow(window: Handle) -> i32;
    pub fn GetClientRect(window: Handle, rect: *mut RECT) -> i32;
    pub fn PeekMessageW(message: *mut MSG, window: Handle, first: u32, last: u32, remove: u32) -> i32;
    pub fn DispatchMessageW(message: *const MSG) -> isize;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn GetKeyboardState(state: *mut u8) -> i32;
    pub fn MapVirtualKeyW(code: u32, map: u32) -> u32;
    pub fn ToUnicode(key: u32, scancode: u32, state: *const u8, text: *mut u16, size: i32, flags: u32) -> i32;
    pub fn SetCapture(window: Handle) -> Handle;
    pub fn ReleaseCapture() -> i32;
    pub fn ClientToScreen(window: Handle, point: *mut POINT) -> i32;
    pub fn SetCursorPos(x: i32, y: i32) -> i32;
    pub fn SetCursor(cursor: Handle) -> Handle;
    pub fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    pub fn CreateIconFromResourceEx(
        bits: *const u8,
        size: u32,
        icon: i32,
        version: u32,
        w: i32,
        h: i32,
        flags: u32,
    ) -> Handle;
    pub fn GetDC(window: Handle) -> Handle;
    pub fn ReleaseDC(window: Handle, dc: Handle) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn ChoosePixelFormat(dc: Handle, format: *const PIXELFORMATDESCRIPTOR) -> i32;
    pub fn SetPixelFormat(dc: Handle, index: i32, format: *const PIXELFORMATDESCRIPTOR) -> i32;
    pub fn SwapBuffers(dc: Handle) -> i32;
}

#[link(name = "opengl32")]
extern "system" {
    pub fn wglCreateContext(dc: Handle) -> Handle;
    pub fn wglMakeCurrent(dc: Handle, context: Handle) -> i32;
    pub fn wglDeleteContext(context: Handle) -> i32;
    pub fn wglGetProcAddress(name: *const u8) -> *const c_void;
}

#[link(name = "winmm")]
extern "system" {
    pub fn waveOutOpen(
        out: *mut Handle,
        device: u32,
        format: *const WAVEFORMATEX,
        callback: usize,
        user: usize,
        flags: u32,
    ) -> u32;
    pub fn waveOutPrepareHeader(out: Handle, header: *mut WAVEHDR, size: u32) -> u32;
    pub fn waveOutUnprepareHeader(out: Handle, header: *mut WAVEHDR, size: u32) -> u32;
    pub fn waveOutWrite(out: Handle, header: *mut WAVEHDR, size: u32) -> u32;
    pub fn waveOutReset(out: Handle) -> u32;
    pub fn waveOutClose(out: Handle) -> u32;
    pub fn joyGetPosEx(joystick: u32, info: *mut JOYINFOEX) -> u32;
}

#[link(name = "xinput")]
extern "system" {
    pub fn XInputGetState(user: u32, state: *mut XINPUT_STATE) -> u32;
}
