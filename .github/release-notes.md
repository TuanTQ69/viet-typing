Bộ gõ tiếng Việt (Telex / VNI) cho macOS 11 trở lên, chạy trên cả chip Apple lẫn Intel.
Bản portable: không cần cài đặt, chạy được từ bất kỳ thư mục nào (kể cả USB).

## Cách dùng

1. Tải file `VietTyping-…-macos-universal.zip` bên dưới, giải nén.
2. Mở **Viet Typing.app**. Bản này chưa được Apple notarize, nên lần đầu macOS có thể chặn:
   - chuột phải vào app → **Open** → **Open**, hoặc
   - System Settings → Privacy & Security → **Open Anyway**, hoặc
   - Terminal: `xattr -dr com.apple.quarantine "/đường/dẫn/Viet Typing.app"`
3. Cấp quyền **Accessibility** khi được hỏi. Icon **V** (tiếng Việt) / **E** (tiếng Anh) hiện trên thanh menu.
4. Nhấn-thả **Ctrl + Shift** để bật/tắt; bấm icon để chọn Telex/VNI.

Tắt bộ gõ tiếng Việt có sẵn của macOS (để bàn phím ở ABC) khi dùng Viet Typing.

## Cập nhật từ bản cũ

Bản này chưa ký bằng chứng chỉ Apple, nên macOS coi mỗi phiên bản là một ứng dụng mới:
quyền Accessibility đã cấp cho bản cũ **không dùng được** cho bản mới (icon hiện **⚠︎**,
gõ không ra dấu dù Viet Typing đã được bật trong danh sách). Cách xử lý:

1. Thoát bản cũ (icon trên thanh menu → **Thoát Viet Typing**), thay bằng bản mới.
2. System Settings → Privacy & Security → **Accessibility**: chọn **Viet Typing**, bấm **−** để xoá.
3. Mở bản mới và cấp lại quyền khi được hỏi.
