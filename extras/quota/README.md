# Bản sửa: quota Antigravity và Claude, nhắc lịch

Đây là Smooth 0.6.0 của [fursonek/smooth](https://github.com/fursonek/smooth) (GPL-3.0) đã được sửa (12/2026), nằm ở nhánh `develop`; `main` giữ giống bản gốc.

## Đã thêm

- Đổi tên từng tài khoản AI trong *Settings → AI limits*.
- Nút **Add account** để đăng nhập thêm tài khoản Antigravity.
- Trên thanh bar, giới hạn tuần là vòng bao ngoài vòng session.
- Mỗi tài khoản một thẻ, có mũi tên đổi thứ tự.
- Sự kiện tự thêm trong lịch có chuông nhắc (mặc định trước 10 phút và đúng giờ).
- Bảng Win+V có thêm tab Emoji, Kaomoji và Ký hiệu; `Ctrl + Tab` chuyển lần lượt. Emoji được gõ thẳng vào ô đang viết, không đụng clipboard.
- Chữ đã copy giữ được định dạng khi dán lại; muốn chữ thuần thì `Ctrl + Shift + Enter`.
- `Win + V` mở bảng cạnh con trỏ chuột, không che dòng chuột đang đứng.

## Build

Trên Windows bằng Rust (MSVC), hoặc cross-build trong WSL:

```sh
cargo xwin build --release --locked --target x86_64-pc-windows-msvc -p smooth-shell
```

Bản cross-build thiếu icon và manifest. Chép chúng từ file chính thức, rồi thay file đang cài (script cũng tắt tự cập nhật):

```powershell
python copy-resources.py official-smooth-0.6.0.exe build\smooth.exe
python swap.py            # dùng bản sửa
python swap.py official   # quay lại bản chính thức
```

## Script lấy quota

Chép các file trong thư mục này vào `%USERPROFILE%\smooth-antigravity\`. Cần:

- Python 3.11 trở lên trên Windows.
- WSL bản phân phối tên `Ubuntu`.
- [Antigravity CLI](https://antigravity.google/docs/cli/installation): một bản trên Windows (cài bằng winget) và một bản trong WSL ở `~/.local/bin/agy`.
- Claude Code trong WSL (chỉ cho `claude.pyw`).

`update.pyw` ghi quota Antigravity ra `limits.json`; thêm đường dẫn file đó vào *Settings → AI limits → Something else*. `claude.pyw` ghi giới hạn Claude vào chỗ Smooth tự đọc.

Cho chạy mỗi 5 phút (thay đường dẫn tới `pythonw.exe` của bạn):

```powershell
schtasks /Create /TN SmoothAntigravityQuota /SC MINUTE /MO 5 /TR "C:\Path\to\pythonw.exe $env:USERPROFILE\smooth-antigravity\update.pyw"
schtasks /Create /TN SmoothClaudeQuota /SC MINUTE /MO 5 /TR "C:\Path\to\pythonw.exe $env:USERPROFILE\smooth-antigravity\claude.pyw"
```
