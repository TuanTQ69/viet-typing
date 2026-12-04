# Viet Typing — bộ gõ tiếng Việt cho macOS viết bằng Rust

Hỗ trợ **Telex** và **VNI**, đặt dấu kiểu mới (`hoà`) hoặc kiểu cũ (`hòa`),
gõ dấu tự do (`vieejt` = `vieetj` = `việt`), tự khôi phục từ tiếng Anh
(`class`, `window` không bị biến dạng). Không dùng crate ngoài nào.

## Kiến trúc

```
src/
├── lib.rs        Options, Method — API công khai của engine
├── chars.rs      Bảng ký tự: (chữ gốc, dấu phụ, thanh) ⇄ ký tự Unicode NFC
├── syllable.rs   Tách âm tiết: phụ âm đầu + nguyên âm + phụ âm cuối, kiểm tra hợp lệ
├── compose.rs    Dựng từ từ dãy phím (Telex/VNI), quy tắc đặt dấu, huỷ dấu
├── engine.rs     Giữ từ đang gõ, tính "xoá N ký tự + gõ chuỗi X"
├── main.rs       Điểm vào chương trình
└── macos/
    ├── mod.rs      Event tap bắt phím + gửi phím (FFI thẳng tới CoreGraphics), chạy NSApplication
    ├── menubar.rs  Icon thanh menu (NSStatusItem) và menu tuỳ chọn
    ├── objc.rs     Gọi Objective-C runtime trực tiếp: macro `msg!`, `sel!`, `class!`
    └── prefs.rs    Lưu tuỳ chọn menu vào NSUserDefaults
assets/             Info.plist, icon ứng dụng (AppIcon.icns)
scripts/            bundle.sh (đóng gói .app), make-icon.sh (vẽ lại icon)
```

**Engine** (`lib`) là Rust thuần, không phụ thuộc macOS, nên test được dễ dàng
và tái sử dụng được cho Windows/Linux sau này.

Engine giữ **dãy phím thô** của từ đang gõ (`nguowif`) và mỗi phím mới thì
dựng lại cả từ (`người`). So với chữ đang hiển thị, nó trả về lệnh
`Replace { backspaces, text }`. Frontend chỉ việc gửi đúng số phím Backspace
rồi gõ chuỗi Unicode — đây là cách OpenKey / EVKey / Unikey làm trên macOS.

Engine cũng nhớ một đoạn chữ ngắn phía trước từ đang gõ, nên xoá lùi qua dấu cách
vẫn sửa tiếp được từ trước (`việt␣` ⌫ `s` → `viết`). Enter, Tab, Esc, phím mũi tên,
click chuột hay phím tắt thì quên hết, vì con trỏ có thể đã sang chỗ khác.

## Tải bản dựng sẵn (portable)

Vào tab **Releases** của repo, tải `VietTyping-…-macos-universal.zip`, giải nén và mở
**Viet Typing.app**. Không cần cài Rust hay bất cứ thứ gì; chạy được từ thư mục bất kỳ,
kể cả USB, trên macOS 11+ (chip Apple lẫn Intel). Lần đầu nếu macOS chặn, chuột phải →
**Open**, hoặc:

```bash
xattr -dr com.apple.quarantine "/đường/dẫn/Viet Typing.app"
```

Bản build từ mỗi lần push lên `main` nằm ở tab **Actions** → chọn lần chạy → mục **Artifacts**.

### Phát hành phiên bản mới

GitHub Actions ([.github/workflows/build.yml](.github/workflows/build.yml)) tự chạy test,
build bản universal và tạo Release khi push tag trùng `version` trong `Cargo.toml`:

```bash
git tag v0.1.0
git push origin v0.1.0
```

Lần sau: tăng `version` trong `Cargo.toml`, commit, rồi tag `vX.Y.Z` tương ứng.

## Cài đặt & chạy (từ mã nguồn)

```bash
brew install rustup && rustup default stable   # nếu chưa có Rust
export PATH=/opt/homebrew/opt/rustup/bin:$PATH # rustup của Homebrew là keg-only
```

Thử engine trong terminal (không cần quyền gì):

```bash
cargo run --example demo -- "Tieengs Vieetj"
cargo run --example demo -- --vni "Tie61ng Vie65t"
cargo test
```

Chạy bộ gõ thật:

```bash
cargo build --release
./target/release/viet-typing            # Telex
./target/release/viet-typing --vni      # VNI
```

Tuỳ chọn: `--telex` / `--vni`, `--old-style` / `--new-style` (kiểu đặt dấu),
`--no-restore` / `--restore` (khôi phục từ tiếng Anh), `--no-w` (Telex: `w` đứng riêng
không thành `ư`). Tham số chỉ áp dụng cho lần chạy đó, đè lên tuỳ chọn đã lưu từ menu.

**Bật/tắt tiếng Việt:** nhấn rồi thả `Ctrl + Shift`, hoặc dùng icon trên thanh menu.

### Icon thanh menu

Khi chạy, góc phải thanh menu hiện **V** (đang gõ tiếng Việt) hoặc **E** (tiếng Anh).
Bấm vào icon để mở menu:

- **Gõ tiếng Việt (⌃⇧)** — bật/tắt
- **Telex / VNI** — đổi kiểu gõ ngay
- **Đặt dấu kiểu mới (hoà, thuý)** — bỏ tích để dùng kiểu cũ (hòa, thúy)
- **Tự khôi phục từ tiếng Anh**
- **Thoát Viet Typing**

Các lựa chọn trên (kể cả bật/tắt bằng Ctrl+Shift) được lưu trong `NSUserDefaults`, mở lại
vẫn giữ nguyên. Xem bằng `defaults read dev.viettyping.VietTyping`; xoá để về mặc định:
`defaults delete dev.viettyping.VietTyping` (thoát Viet Typing trước).

Viet Typing không hiện icon trên Dock. Nếu không thấy chữ V, có thể thanh menu đã hết chỗ
(bị tai thỏ che) hoặc icon đang bị ẩn trong System Settings → Menu Bar.

### Đóng gói thành Viet Typing.app

```bash
scripts/bundle.sh               # dist/Viet Typing.app + dist/Viet Typing.zip, cho chip của máy này
scripts/bundle.sh --universal   # chạy được cả Apple Silicon lẫn Intel
```

Kéo `dist/Viet Typing.app` vào thư mục **Applications** rồi mở. Lần đầu mở, macOS hỏi quyền
Accessibility: bấm **Open System Settings**, bật **Viet Typing**. Trong lúc chờ, icon hiện
**⚠︎** và menu có mục **Cấp quyền Accessibility…**; Viet Typing tự chạy khi được cấp quyền,
không cần mở lại.

Khi chạy từ Viet Typing.app, menu có thêm mục **Mở cùng macOS** (macOS 13 trở lên).

Lưu ý:
- Đừng chạy cùng lúc bản Terminal và Viet Typing.app: hai bộ gõ sẽ cùng xử lý một phím.
- Script ký **ad-hoc** (`SIGN_IDENTITY=-`), đủ để chạy trên máy tự build. Mỗi lần build
  lại, chữ ký đổi nên macOS có thể coi là ứng dụng mới: nếu gõ không ăn, vào Accessibility,
  xoá Viet Typing (nút −) rồi thêm lại.
- Muốn gửi cho người khác: ký bằng chứng chỉ Developer ID
  (`SIGN_IDENTITY="Developer ID Application: …" scripts/bundle.sh --universal`) rồi
  notarize (`xcrun notarytool submit "dist/Viet Typing.zip" --wait`, `xcrun stapler staple "dist/Viet Typing.app"`).
  Bản ký ad-hoc gửi sang máy khác sẽ bị Gatekeeper chặn.

### Quyền truy cập (khi chạy từ Terminal)

Lần đầu chạy, macOS sẽ chặn event tap. Vào **System Settings → Privacy &
Security → Accessibility** (và **Input Monitoring**), bật cho ứng dụng đang
chạy `Viet Typing` — nếu chạy từ Terminal thì bật cho **Terminal** (hoặc iTerm),
rồi chạy lại.

Tắt **bộ gõ tiếng Việt có sẵn của macOS** khi dùng Viet Typing, để hai bộ gõ không
cùng xử lý một phím. Để bàn phím ở chế độ ABC / U.S.

## Quy tắc gõ

| Telex | VNI | Kết quả |
|---|---|---|
| `s f r x j` | `1 2 3 4 5` | sắc huyền hỏi ngã nặng |
| `z` | `0` | xoá dấu thanh |
| `aa ee oo` | `a6 e6 o6` | â ê ô |
| `aw` | `a8` | ă |
| `ow uw`, `w` | `o7 u7` | ơ ư |
| `uow` | `uo7` | ươ |
| `dd` | `d9` | đ |

Gõ lặp phím để huỷ: `aaa` → `aa`, `ass` → `as`, `ww` → `w`.

## Giới hạn hiện tại

- Từ tiếng Anh nào cũng là âm tiết tiếng Việt hợp lệ thì vẫn bị bỏ dấu
  (`Rust` → `Rút`, `test` → `tét`, `user` → `ủe`, `saw` → `să`, `data` → `dât`) — chung
  với mọi bộ gõ Telex; tắt tiếng Việt bằng Ctrl+Shift.
- Mỗi bản phát hành ký ad-hoc là một "ứng dụng mới" với macOS: khi cập nhật phải xoá
  Viet Typing khỏi danh sách Accessibility rồi cấp quyền lại.
- Cách "xoá rồi gõ lại" đôi khi lỗi với ô gợi ý tự động (thanh địa chỉ trình duyệt,
  Spotlight) — OpenKey xử lý bằng mẹo gửi thêm ký tự rỗng, có thể bổ sung sau.
- Không gõ được trong ô mật khẩu (macOS chặn event tap ở chế độ Secure Input — đúng thiết kế).

## Hướng phát triển

1. Tự cập nhật phiên bản mới (ví dụ Sparkle).
2. **Loại trừ theo ứng dụng** (ví dụ tự tắt trong Terminal), nhớ trạng thái theo app.
3. **Gõ tắt** (macro: `ko` → `không`), kiểm tra chính tả chặt hơn.
4. Cách "chính quy" thay thế: viết input method bằng **InputMethodKit** (`IMKInputController`)
   — hiển thị gạch chân khi đang gõ, không cần quyền Accessibility, nhưng phải cài vào
   `~/Library/Input Methods` và phức tạp hơn. Engine hiện tại dùng lại được nguyên vẹn.
