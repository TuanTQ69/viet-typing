//! Frontend macOS: event tap bắt phím + icon thanh menu, chạy trong NSApplication.

mod menubar;
mod objc;
mod prefs;

use std::cell::RefCell;
use std::ffi::c_void;
use std::os::raw::c_ulong;
use std::ptr;

use viet_typing::{Engine, Method, Options, Output};

use objc::{class, msg, sel, Id};

type CGEventRef = *mut c_void;
type CGEventTapProxy = *mut c_void;
type CFMachPortRef = *mut c_void;
type CFTypeRef = *const c_void;
type CGEventTapCallBack = extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut c_void) -> CGEventRef;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventTapPostEvent(proxy: CGEventTapProxy, event: CGEventRef);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventSetFlags(event: CGEventRef, flags: u64);
    fn CGEventKeyboardGetUnicodeString(
        event: CGEventRef,
        max_len: c_ulong,
        actual_len: *mut c_ulong,
        buf: *mut u16,
    );
    fn CGEventKeyboardSetUnicodeString(event: CGEventRef, len: c_ulong, buf: *const u16);
    fn CGEventCreateKeyboardEvent(source: *mut c_void, keycode: u16, down: bool) -> CGEventRef;
    fn CGEventSourceCreate(state: i32) -> *mut c_void;
    fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> u8;
    static kAXTrustedCheckOptionPrompt: CFTypeRef;
}

/// Kiểu "không rõ cấu trúc" cho các biến toàn cục của C mà ta chỉ cần lấy địa chỉ.
#[repr(C)]
struct Opaque {
    _private: [u8; 0],
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: CFTypeRef;
    static kCFBooleanTrue: CFTypeRef;
    static kCFTypeDictionaryKeyCallBacks: Opaque;
    static kCFTypeDictionaryValueCallBacks: Opaque;
    fn CFDictionaryCreate(
        alloc: CFTypeRef,
        keys: *const CFTypeRef,
        values: *const CFTypeRef,
        count: isize,
        key_callbacks: *const Opaque,
        value_callbacks: *const Opaque,
    ) -> CFTypeRef;
    fn CFMachPortCreateRunLoopSource(alloc: CFTypeRef, port: CFMachPortRef, order: isize) -> *mut c_void;
    fn CFRunLoopGetMain() -> *mut c_void;
    fn CFRunLoopAddSource(rl: *mut c_void, source: *mut c_void, mode: CFTypeRef);
    fn CFRelease(cf: CFTypeRef);
}

// CGEventType
const LEFT_MOUSE_DOWN: u32 = 1;
const RIGHT_MOUSE_DOWN: u32 = 3;
const KEY_DOWN: u32 = 10;
const FLAGS_CHANGED: u32 = 12;
const OTHER_MOUSE_DOWN: u32 = 25;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

// CGEventField
const KEYBOARD_EVENT_KEYCODE: u32 = 9;
const EVENT_SOURCE_USER_DATA: u32 = 42;

// CGEventFlags
const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_OPTION: u64 = 0x0008_0000;
const FLAG_COMMAND: u64 = 0x0010_0000;
const MODIFIERS: u64 = FLAG_SHIFT | FLAG_CONTROL | FLAG_OPTION | FLAG_COMMAND;

const KC_DELETE: u16 = 51;
const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const TAP_OPTION_DEFAULT: u32 = 0;
const SOURCE_STATE_PRIVATE: i32 = -1;
const NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY: i64 = 1; // không hiện icon trên Dock

/// Đánh dấu các phím do chính Viet Typing gửi đi, để không tự xử lý lại.
const MAGIC: i64 = 0x676F_7669; // mã nhận diện tuỳ ý

struct App {
    engine: Engine,
    tap: CFMachPortRef,
    source: *mut c_void,
    /// Đang giữ Ctrl+Shift mà chưa gõ phím nào khác.
    chord_armed: bool,
    ui: Option<menubar::Ui>,
}

thread_local! {
    /// Trạng thái dùng chung giữa event tap và menu. Cả hai chỉ chạy trên main thread.
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Chạy `f` với trạng thái của app. Mỗi điểm vào (event tap, menu, timer) gọi
/// đúng một lần rồi truyền `&mut App` xuống, nên không bao giờ có hai `&mut`
/// cùng lúc. Nếu lỡ bị gọi lồng nhau thì trả `None` thay vì panic.
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| {
        let mut guard = cell.try_borrow_mut().ok()?;
        guard.as_mut().map(f)
    })
}

/// Bật/tắt tiếng Việt (từ Ctrl+Shift hoặc từ menu).
fn set_enabled(app: &mut App, enabled: bool) {
    app.engine.enabled = enabled;
    app.engine.reset();
    prefs::save(&app.engine.options, enabled);
    menubar::refresh(app);
}

pub fn run() {
    // Tuỳ chọn đã lưu từ lần trước; tham số dòng lệnh (nếu có) đè lên cho lần chạy này.
    let mut options = Options::default();
    let mut enabled = true;
    prefs::load(&mut options, &mut enabled);
    parse_args(&mut options);

    let mut engine = Engine::new(options);
    engine.enabled = enabled;
    APP.with(|cell| {
        *cell.borrow_mut() = Some(App {
            engine,
            tap: ptr::null_mut(),
            source: unsafe { CGEventSourceCreate(SOURCE_STATE_PRIVATE) },
            chord_armed: false,
            ui: None,
        });
    });

    unsafe {
        let nsapp: Id = msg!(class!("NSApplication"), "sharedApplication");
        msg!(nsapp, "setActivationPolicy:", NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY => i64);
        let ui = menubar::install(nsapp);
        with_app(|a| a.ui = Some(ui));

        if with_app(start_tap) == Some(true) {
            println!(
                "Viet Typing đang chạy — kiểu gõ {:?}. Icon V/E trên thanh menu; nhấn-thả Ctrl+Shift để bật/tắt.",
                options.method
            );
        } else {
            // Mở từ Finder thì không có Terminal để đọc lời nhắn: hiện hộp thoại
            // xin quyền của macOS, rồi cứ 2 giây thử lại cho tới khi được cấp.
            eprintln!(
                "⚠️  Viet Typing cần quyền Accessibility: System Settings → Privacy & Security → \
                 Accessibility. Viet Typing sẽ tự chạy khi được cấp quyền."
            );
            request_accessibility();
            with_app(|a| menubar::retry_until_permitted(a));
        }
        with_app(|a| menubar::refresh(a));
        msg!(nsapp, "run");
    }
}

/// Đã tạo được event tap (tức là đã có quyền) hay chưa.
fn is_running(app: &App) -> bool {
    !app.tap.is_null()
}

/// Tạo event tap và gắn vào main run loop. Trả `false` khi chưa có quyền.
fn start_tap(app: &mut App) -> bool {
    if is_running(app) {
        return true;
    }
    let mask = (1u64 << KEY_DOWN)
        | (1 << FLAGS_CHANGED)
        | (1 << LEFT_MOUSE_DOWN)
        | (1 << RIGHT_MOUSE_DOWN)
        | (1 << OTHER_MOUSE_DOWN);
    unsafe {
        let tap = CGEventTapCreate(
            SESSION_EVENT_TAP,
            HEAD_INSERT,
            TAP_OPTION_DEFAULT,
            mask,
            callback,
            ptr::null_mut(),
        );
        if tap.is_null() {
            return false;
        }
        app.tap = tap;
        let source = CFMachPortCreateRunLoopSource(ptr::null(), tap, 0);
        CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
    }
    true
}

/// Hiện hộp thoại "Viet Typing muốn điều khiển máy tính này" của macOS.
fn request_accessibility() {
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let opts = CFDictionaryCreate(
            ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        );
        AXIsProcessTrustedWithOptions(opts);
        CFRelease(opts);
    }
}

fn parse_args(o: &mut Options) {
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--vni" => o.method = Method::Vni,
            "--telex" => o.method = Method::Telex,
            "--old-style" => o.modern_tone = false,
            "--new-style" => o.modern_tone = true,
            "--no-restore" => o.auto_restore = false,
            "--restore" => o.auto_restore = true,
            "--no-w" => o.w_as_u = false,
            "-h" | "--help" => {
                println!(
                    "viet-typing [--telex|--vni] [--old-style|--new-style] [--no-restore|--restore] [--no-w]\n\
                     Không có tham số thì dùng tuỳ chọn đã lưu từ menu."
                );
                std::process::exit(0);
            }
            // macOS cũ truyền thêm "-psn_…" khi mở .app từ Finder.
            other if other.starts_with("-psn") => {}
            other => {
                eprintln!("Tham số không hợp lệ: {other}");
                std::process::exit(2);
            }
        }
    }
}

extern "C" fn callback(
    proxy: CGEventTapProxy,
    etype: u32,
    event: CGEventRef,
    _info: *mut c_void,
) -> CGEventRef {
    // Không lấy được trạng thái (gọi lồng — không nên xảy ra) → để phím đi qua.
    with_app(|app| unsafe { handle_event(app, proxy, etype, event) }).unwrap_or(event)
}

unsafe fn handle_event(
    app: &mut App,
    proxy: CGEventTapProxy,
    etype: u32,
    event: CGEventRef,
) -> CGEventRef {
    unsafe {
        match etype {
            TAP_DISABLED_BY_TIMEOUT | TAP_DISABLED_BY_USER_INPUT => {
                CGEventTapEnable(app.tap, true);
                return event;
            }
            LEFT_MOUSE_DOWN | RIGHT_MOUSE_DOWN | OTHER_MOUSE_DOWN => {
                // Click chuột có thể đã đổi vị trí con trỏ → bắt đầu từ mới.
                app.engine.reset();
                app.chord_armed = false;
                return event;
            }
            FLAGS_CHANGED => {
                on_flags_changed(app, CGEventGetFlags(event));
                return event;
            }
            KEY_DOWN => {}
            _ => return event,
        }

        if CGEventGetIntegerValueField(event, EVENT_SOURCE_USER_DATA) == MAGIC {
            return event; // phím do Viet Typing gửi
        }
        app.chord_armed = false;

        let flags = CGEventGetFlags(event);
        if flags & (FLAG_COMMAND | FLAG_CONTROL | FLAG_OPTION) != 0 {
            // Phím tắt (Cmd+C, Ctrl+A, …) → không gõ chữ.
            app.engine.reset();
            return event;
        }

        let keycode = CGEventGetIntegerValueField(event, KEYBOARD_EVENT_KEYCODE) as u16;
        if keycode == KC_DELETE {
            app.engine.backspace();
            return event;
        }

        let mut buf = [0u16; 4];
        let mut len: c_ulong = 0;
        CGEventKeyboardGetUnicodeString(event, buf.len() as c_ulong, &mut len, buf.as_mut_ptr());
        let ch = if len == 1 { char::from_u32(buf[0] as u32) } else { None };
        let Some(ch) = ch else {
            app.engine.reset();
            return event;
        };

        match app.engine.key(ch) {
            Output::Pass => event,
            Output::Replace { backspaces, text } => {
                for _ in 0..backspaces {
                    post_key(proxy, app.source, KC_DELETE, None);
                }
                let mut units = [0u16; 2];
                for c in text.chars() {
                    post_key(proxy, app.source, 0, Some(c.encode_utf16(&mut units)));
                }
                ptr::null_mut() // nuốt phím gốc
            }
        }
    }
}

/// Nhấn-thả Ctrl+Shift (không kèm phím nào khác) để bật/tắt tiếng Việt.
fn on_flags_changed(app: &mut App, flags: u64) {
    let f = flags & MODIFIERS;
    if f == FLAG_CONTROL | FLAG_SHIFT {
        app.chord_armed = true;
    } else if f == 0 {
        let fire = app.chord_armed;
        app.chord_armed = false;
        if fire {
            let enabled = !app.engine.enabled;
            set_enabled(app, enabled);
        }
    } else if f != FLAG_CONTROL && f != FLAG_SHIFT {
        app.chord_armed = false;
    }
}

/// Gửi một lần nhấn-thả phím, có thể kèm chuỗi Unicode.
unsafe fn post_key(proxy: CGEventTapProxy, source: *mut c_void, keycode: u16, text: Option<&[u16]>) {
    for down in [true, false] {
        let ev = CGEventCreateKeyboardEvent(source, keycode, down);
        if ev.is_null() {
            continue;
        }
        if let Some(t) = text {
            CGEventKeyboardSetUnicodeString(ev, t.len() as c_ulong, t.as_ptr());
        }
        CGEventSetFlags(ev, 0);
        CGEventSetIntegerValueField(ev, EVENT_SOURCE_USER_DATA, MAGIC);
        CGEventTapPostEvent(proxy, ev);
        CFRelease(ev);
    }
}
