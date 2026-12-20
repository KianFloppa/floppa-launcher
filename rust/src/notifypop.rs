//! 3.12.0 (Kian, 2026-12-20): the launcher's own notification popup instead of the plain Windows one.
//! Bottom right of the screen, in the look of the tray menu (true black, thin line around), with a gold bar on the
//! left and the FLOPPA MINING label. It fades in, waits about 9 seconds (longer while the mouse is on it), and fades
//! out. It never takes the focus (WS_EX_NOACTIVATE), so it doesn't pull anyone out of a game. A click opens the
//! launcher (`on_click`) and closes it. Elsewhere (Linux) the system notification is used instead.

use std::sync::Arc;

#[cfg(windows)]
pub fn show(title: &str, body: &str, major: bool, on_click: Arc<dyn Fn() + Send + Sync>) {
    let (t, b) = (crate::i18n::tr(title), crate::i18n::tr(body));
    let _ = std::thread::Builder::new().name("notify-popup".into()).spawn(move || unsafe { imp::run(t, b, major, on_click) });
}

#[cfg(not(windows))]
pub fn show(title: &str, body: &str, _major: bool, _on_click: Arc<dyn Fn() + Send + Sync>) {
    crate::core::toast(title, body);
}

#[cfg(windows)]
#[allow(unsafe_op_in_unsafe_fn)] // a small Win32 window: every call in these functions is a plain Win32 call
mod imp {
    use std::sync::Arc;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const W: i32 = 380;
    const H: i32 = 96;
    const ICON: i32 = 44;
    const STAY_MS: u32 = 9000;
    const FADE_STEP: u8 = 26;
    const T_FADE: usize = 1;
    const T_STAY: usize = 2;
    const WM_MOUSELEAVE_CODE: u32 = 0x02A3;

    struct Pop {
        title: String,
        body: String,
        major: bool,
        dpi: u32,
        alpha: u8,
        fading_out: bool,
        hover: bool,
        clicked: bool,
        f_small: HFONT,
        f_title: HFONT,
        f_body: HFONT,
        icon: HICON,
        on_click: Arc<dyn Fn() + Send + Sync>,
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn rgb(r: u8, g: u8, b: u8) -> u32 {
        r as u32 | (g as u32) << 8 | (b as u32) << 16
    }

    fn s(p: &Pop, v: i32) -> i32 {
        v * p.dpi as i32 / 96
    }

    unsafe fn font(p: &Pop, px: i32, bold: bool) -> HFONT {
        let face = wide("Segoe UI");
        CreateFontW(-s(p, px), 0, 0, 0, if bold { FW_BOLD as i32 } else { FW_NORMAL as i32 }, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0,
            CLEARTYPE_QUALITY as u32, 0, face.as_ptr())
    }

    pub unsafe fn run(title: String, body: String, major: bool, on_click: Arc<dyn Fn() + Send + Sync>) {
        let hinst = GetModuleHandleW(std::ptr::null());
        let class = wide("FloppaLauncherNotify");
        let wc = WNDCLASSW {
            style: CS_DROPSHADOW,
            lpfnWndProc: Some(proc_),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_HAND),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
        };
        RegisterClassW(&wc);
        let pop = Box::into_raw(Box::new(Pop {
            title, body, major, dpi: 96, alpha: 0, fading_out: false, hover: false, clicked: false,
            f_small: std::ptr::null_mut(), f_title: std::ptr::null_mut(), f_body: std::ptr::null_mut(), icon: std::ptr::null_mut(), on_click,
        }));
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0, 0, 10, 10,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            pop as _,
        );
        if hwnd.is_null() {
            drop(Box::from_raw(pop));
            return;
        }
        let p = &mut *pop;
        p.dpi = GetDpiForWindow(hwnd).max(96);
        p.f_small = font(p, 11, true);
        p.f_title = font(p, 17, true);
        p.f_body = font(p, 14, false);
        // the Floppa Mining logo (resource 2, set by build.rs), at the size of this screen
        p.icon = LoadImageW(hinst, 2 as _, IMAGE_ICON, s(p, ICON), s(p, ICON), LR_DEFAULTCOLOR) as HICON;
        // bottom right of the main screen's work area (above the taskbar)
        let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        let a = mi.rcWork;
        let (w, h, m) = (s(p, W), s(p, H), s(p, 16));
        SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
        SetWindowPos(hwnd, HWND_TOPMOST, a.right - w - m, a.bottom - h - m, w, h, SWP_NOACTIVATE);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, T_FADE, 16, None);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    unsafe fn pop(hwnd: HWND) -> *mut Pop {
        GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Pop
    }

    unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_NCCREATE => {
                let cs = lp as *const CREATESTRUCTW;
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            WM_TIMER => {
                let p = pop(hwnd);
                if p.is_null() {
                    return 0;
                }
                let p = &mut *p;
                if wp == T_STAY {
                    KillTimer(hwnd, T_STAY);
                    if p.hover {
                        SetTimer(hwnd, T_STAY, 1500, None); // stays while the mouse is on it
                    } else {
                        p.fading_out = true;
                        SetTimer(hwnd, T_FADE, 16, None);
                    }
                } else if p.fading_out {
                    p.alpha = p.alpha.saturating_sub(FADE_STEP);
                    SetLayeredWindowAttributes(hwnd, 0, p.alpha, LWA_ALPHA);
                    if p.alpha == 0 {
                        DestroyWindow(hwnd);
                    }
                } else {
                    p.alpha = p.alpha.saturating_add(FADE_STEP).min(250);
                    SetLayeredWindowAttributes(hwnd, 0, p.alpha, LWA_ALPHA);
                    if p.alpha >= 250 {
                        KillTimer(hwnd, T_FADE);
                        SetTimer(hwnd, T_STAY, STAY_MS, None);
                    }
                }
                0
            }
            WM_MOUSEMOVE => {
                let p = pop(hwnd);
                if !p.is_null() && !(*p).hover {
                    (*p).hover = true;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                    TrackMouseEvent(&mut t);
                }
                0
            }
            WM_MOUSELEAVE_CODE => {
                let p = pop(hwnd);
                if !p.is_null() {
                    (*p).hover = false;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_LBUTTONUP => {
                let p = pop(hwnd);
                if !p.is_null() {
                    (*p).clicked = true;
                }
                DestroyWindow(hwnd);
                0
            }
            WM_RBUTTONUP => {
                DestroyWindow(hwnd); // right click: just close it
                0
            }
            WM_PAINT => {
                paint(hwnd);
                0
            }
            WM_DESTROY => {
                let p = pop(hwnd);
                if !p.is_null() {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    let p = Box::from_raw(p);
                    if !p.icon.is_null() {
                        DestroyIcon(p.icon);
                    }
                    for f in [p.f_small, p.f_title, p.f_body] {
                        if !f.is_null() {
                            DeleteObject(f as _);
                        }
                    }
                    if p.clicked {
                        (p.on_click)();
                    }
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    unsafe fn text(dc: HDC, f: HFONT, color: u32, s: &str, r: &mut RECT, flags: u32) {
        let old = SelectObject(dc, f as _);
        SetTextColor(dc, color);
        let w = wide(s);
        DrawTextW(dc, w.as_ptr(), -1, r, flags | DT_NOPREFIX);
        SelectObject(dc, old);
    }

    unsafe fn paint(hwnd: HWND) {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        let p = pop(hwnd);
        if !p.is_null() {
            let p = &*p;
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let bg = CreateSolidBrush(if p.hover { rgb(0x12, 0x12, 0x12) } else { 0 });
            FillRect(dc, &rc, bg);
            DeleteObject(bg as _);
            let gold = if p.major { rgb(0xff, 0xc8, 0x4a) } else { rgb(0x6c, 0xb4, 0xff) };
            let frame = CreateSolidBrush(if p.hover { gold } else { rgb(0x2a, 0x2a, 0x2a) });
            FrameRect(dc, &rc, frame);
            DeleteObject(frame as _);
            // the colored bar on the left: gold for major updates and the daily reward, blue for small updates
            let bar = CreateSolidBrush(gold);
            let br = RECT { left: 0, top: 0, right: s(p, 5), bottom: rc.bottom };
            FillRect(dc, &br, bar);
            DeleteObject(bar as _);
            SetBkMode(dc, TRANSPARENT as _);
            if !p.icon.is_null() {
                DrawIconEx(dc, s(p, 20), (rc.bottom - s(p, ICON)) / 2, p.icon, s(p, ICON), s(p, ICON), 0, std::ptr::null_mut(), DI_NORMAL);
            }
            let (x, r) = (s(p, if p.icon.is_null() { 22 } else { 78 }), rc.right - s(p, 16));
            let mut lr = RECT { left: x, top: s(p, 11), right: r, bottom: s(p, 27) };
            text(dc, p.f_small, gold, "FLOPPA MINING", &mut lr, DT_SINGLELINE | DT_LEFT);
            let mut cr = RECT { left: x, top: s(p, 11), right: r, bottom: s(p, 27) };
            text(dc, p.f_small, rgb(0x80, 0x80, 0x80), "click to open", &mut cr, DT_SINGLELINE | DT_RIGHT);
            let mut tr = RECT { left: x, top: s(p, 27), right: r, bottom: s(p, 52) };
            text(dc, p.f_title, rgb(0xff, 0xff, 0xff), &p.title, &mut tr, DT_SINGLELINE | DT_END_ELLIPSIS);
            let mut br2 = RECT { left: x, top: s(p, 53), right: r, bottom: rc.bottom - s(p, 6) };
            text(dc, p.f_body, rgb(0xc8, 0xc8, 0xc8), &p.body, &mut br2, DT_WORDBREAK | DT_END_ELLIPSIS);
        }
        EndPaint(hwnd, &ps);
    }
}
