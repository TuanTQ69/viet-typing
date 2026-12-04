//! Icon trên thanh menu (NSStatusItem) hiện "V" khi gõ tiếng Việt, "E" khi
//! gõ tiếng Anh, "⚠︎" khi còn chờ quyền Accessibility, kèm menu tuỳ chọn.

use std::ffi::{c_char, c_void};

use viet_typing::Method;

use super::objc::{
    class, class_addMethod, msg, nsstring, objc_allocateClassPair, objc_registerClassPair, sel, Id,
    Sel,
};
use super::{is_running, set_enabled, start_tap, with_app, App};

#[link(name = "ServiceManagement", kind = "framework")]
extern "C" {}

const NS_VARIABLE_STATUS_ITEM_LENGTH: f64 = -1.0;
const NS_CONTROL_STATE_ON: i64 = 1;
const NS_CONTROL_STATE_OFF: i64 = 0;
/// SMAppServiceStatusEnabled
const SM_STATUS_ENABLED: i64 = 1;
const ACCESSIBILITY_SETTINGS_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

/// Các đối tượng AppKit cần cập nhật khi trạng thái thay đổi.
pub struct Ui {
    target: Id,
    button: Id,
    permission: Id,
    enabled: Id,
    telex: Id,
    vni: Id,
    modern: Id,
    restore: Id,
    login: Id,
}

/// Tạo icon và menu. Gọi trên main thread, sau khi đã có NSApplication.
pub unsafe fn install(nsapp: Id) -> Ui {
    let target = menu_target();

    let bar = msg!(class!("NSStatusBar"), "systemStatusBar");
    let item = msg!(bar, "statusItemWithLength:", NS_VARIABLE_STATUS_ITEM_LENGTH => f64);
    msg!(item, "retain"); // giữ icon sống suốt chương trình
    let button = msg!(item, "button");

    let menu = msg!(msg!(class!("NSMenu"), "alloc"), "init");
    let add = |title: &str, action: Sel, target: Id| -> Id {
        let mi = msg!(msg!(class!("NSMenuItem"), "alloc"),
            "initWithTitle:action:keyEquivalent:",
            nsstring(title) => Id, action => Sel, nsstring("") => Id);
        msg!(mi, "setTarget:", target => Id);
        msg!(menu, "addItem:", mi => Id);
        mi
    };
    let separator = || {
        msg!(menu, "addItem:", msg!(class!("NSMenuItem"), "separatorItem") => Id);
    };

    let permission = add("⚠︎ Cấp quyền Accessibility…", sel!("openAccessibility:"), target);
    let enabled = add("Gõ tiếng Việt  (⌃⇧)", sel!("toggleEnabled:"), target);
    separator();
    let telex = add("Telex", sel!("useTelex:"), target);
    let vni = add("VNI", sel!("useVni:"), target);
    separator();
    let modern = add("Đặt dấu kiểu mới (hoà, thuý)", sel!("toggleModern:"), target);
    let restore = add("Tự khôi phục từ tiếng Anh", sel!("toggleRestore:"), target);
    let login = add("Mở cùng macOS", sel!("toggleLogin:"), target);
    separator();
    add("Thoát Viet Typing", sel!("terminate:"), nsapp);

    msg!(item, "setMenu:", menu => Id);

    Ui { target, button, permission, enabled, telex, vni, modern, restore, login }
}

/// Cập nhật chữ trên icon và dấu tích trong menu theo trạng thái hiện tại.
pub fn refresh(a: &App) {
    let Some(ui) = &a.ui else { return };
    let o = a.engine.options;
    let on = |b: bool| if b { NS_CONTROL_STATE_ON } else { NS_CONTROL_STATE_OFF };
    let running = is_running(a);
    unsafe {
        let (title, tip) = if !running {
            ("⚠︎", "Viet Typing cần quyền Accessibility để gõ tiếng Việt".to_string())
        } else if a.engine.enabled {
            ("V", format!("Viet Typing — Tiếng Việt ({:?})", o.method))
        } else {
            ("E", "Viet Typing — English".to_string())
        };
        msg!(ui.button, "setTitle:", nsstring(title) => Id);
        msg!(ui.button, "setToolTip:", nsstring(&tip) => Id);
        msg!(ui.permission, "setHidden:", running => bool);
        msg!(ui.enabled, "setState:", on(a.engine.enabled) => i64);
        msg!(ui.telex, "setState:", on(o.method == Method::Telex) => i64);
        msg!(ui.vni, "setState:", on(o.method == Method::Vni) => i64);
        msg!(ui.modern, "setState:", on(o.modern_tone) => i64);
        msg!(ui.restore, "setState:", on(o.auto_restore) => i64);

        // "Mở cùng macOS" chỉ có nghĩa khi chạy từ Viet Typing.app trên macOS 13+.
        match login_service() {
            Some(svc) => {
                let enabled = msg!(svc, "status") as i64 == SM_STATUS_ENABLED;
                msg!(ui.login, "setHidden:", false => bool);
                msg!(ui.login, "setState:", on(enabled) => i64);
            }
            None => {
                msg!(ui.login, "setHidden:", true => bool);
            }
        }
    }
}

/// Cứ 2 giây thử tạo lại event tap, tới khi người dùng cấp quyền.
pub fn retry_until_permitted(a: &App) {
    let Some(ui) = &a.ui else { return };
    unsafe {
        msg!(class!("NSTimer"),
            "scheduledTimerWithTimeInterval:target:selector:userInfo:repeats:",
            2.0 => f64, ui.target => Id, sel!("retryTap:") => Sel,
            std::ptr::null_mut() => Id, true => bool);
    }
}

/// `SMAppService.mainApp` nếu đang chạy từ một .app và macOS hỗ trợ.
unsafe fn login_service() -> Option<Id> {
    let bundle_id = msg!(msg!(class!("NSBundle"), "mainBundle"), "bundleIdentifier");
    let cls = class!("SMAppService");
    if bundle_id.is_null() || cls.is_null() {
        return None;
    }
    let svc = msg!(cls, "mainAppService");
    (!svc.is_null()).then_some(svc)
}

// ---- Xử lý khi chọn mục trong menu -------------------------------------

extern "C" fn toggle_enabled(_this: Id, _cmd: Sel, _sender: Id) {
    with_app(|a| {
        let enabled = !a.engine.enabled;
        set_enabled(a, enabled);
    });
}

fn change_options(f: impl FnOnce(&mut viet_typing::Options)) {
    with_app(|a| {
        f(&mut a.engine.options);
        a.engine.reset();
        super::prefs::save(&a.engine.options, a.engine.enabled);
        refresh(a);
    });
}

extern "C" fn use_telex(_this: Id, _cmd: Sel, _sender: Id) {
    change_options(|o| o.method = Method::Telex);
}

extern "C" fn use_vni(_this: Id, _cmd: Sel, _sender: Id) {
    change_options(|o| o.method = Method::Vni);
}

extern "C" fn toggle_modern(_this: Id, _cmd: Sel, _sender: Id) {
    change_options(|o| o.modern_tone = !o.modern_tone);
}

extern "C" fn toggle_restore(_this: Id, _cmd: Sel, _sender: Id) {
    change_options(|o| o.auto_restore = !o.auto_restore);
}

extern "C" fn toggle_login(_this: Id, _cmd: Sel, _sender: Id) {
    unsafe {
        let Some(svc) = login_service() else { return };
        let enabled = msg!(svc, "status") as i64 == SM_STATUS_ENABLED;
        let null_error = std::ptr::null_mut::<Id>();
        if enabled {
            msg!(svc, "unregisterAndReturnError:", null_error => *mut Id);
        } else {
            msg!(svc, "registerAndReturnError:", null_error => *mut Id);
        }
    }
    with_app(|a| refresh(a));
}

extern "C" fn open_accessibility(_this: Id, _cmd: Sel, _sender: Id) {
    unsafe {
        let url = msg!(class!("NSURL"), "URLWithString:", nsstring(ACCESSIBILITY_SETTINGS_URL) => Id);
        let ws = msg!(class!("NSWorkspace"), "sharedWorkspace");
        msg!(ws, "openURL:", url => Id);
    }
}

/// Timer gọi: thử tạo event tap; được rồi thì dừng timer.
extern "C" fn retry_tap(_this: Id, _cmd: Sel, timer: Id) {
    with_app(|a| {
        if start_tap(a) {
            println!("Viet Typing: đã có quyền Accessibility, bắt đầu gõ tiếng Việt.");
            unsafe {
                msg!(timer, "invalidate");
            }
            refresh(a);
        }
    });
}

/// Tạo class Objective-C `VietTypingMenuTarget` nhận các action của menu và timer.
unsafe fn menu_target() -> Id {
    type Handler = extern "C" fn(Id, Sel, Id);
    let cls = objc_allocateClassPair(class!("NSObject"), c"VietTypingMenuTarget".as_ptr(), 0);
    let types: *const c_char = c"v@:@".as_ptr();
    let methods: [(Sel, Handler); 8] = [
        (sel!("toggleEnabled:"), toggle_enabled),
        (sel!("useTelex:"), use_telex),
        (sel!("useVni:"), use_vni),
        (sel!("toggleModern:"), toggle_modern),
        (sel!("toggleRestore:"), toggle_restore),
        (sel!("toggleLogin:"), toggle_login),
        (sel!("openAccessibility:"), open_accessibility),
        (sel!("retryTap:"), retry_tap),
    ];
    for (s, imp) in methods {
        class_addMethod(cls, s, imp as *const c_void, types);
    }
    objc_registerClassPair(cls);
    msg!(msg!(cls, "alloc"), "init")
}
