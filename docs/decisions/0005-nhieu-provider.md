# 0005 — Nhiều provider: Claude Code và Codex

Ngày: 2026-12-03 · Trạng thái: đã chốt

## Bối cảnh

Người dùng chạy cả Claude Code lẫn Codex hằng ngày, cả hai đều trả bằng gói
subscription, và muốn xem mức dùng của hai bên cạnh nhau trong cùng một app.

Codex ghi mỗi thread ra một file
`~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`. Sau mỗi lần model trả lời, file
có thêm một dòng `token_count`, trong đó có token của lần trả lời đó, tổng token
của cả thread, và phần trăm hạn mức mà server báo về lần gần nhất. Như vậy hạn
mức Codex có thể đọc từ file làm dự phòng. Nguồn CLI cập nhật trực tiếp được
quy định trong [ADR 0006](0006-codex-cli.md). Số đo cụ thể nằm trong `docs/data-sources.md`, mục Nguồn 3.

## Quyết định

1. **Tên app không gắn với provider nào:** AI Usage, bundle identifier
   `dev.hoha.ai-usage-widget`, thư mục cấu hình `ai-usage-widget/`. Thư mục cấu
   hình được ghi cứng trong `settings.rs`, không lấy từ identifier.
2. **Codex không quy đổi ra tiền.** Chưa có bảng giá cho các model Codex, và
   người dùng xác nhận chỉ cần số để tham khảo. Mọi chỗ của Codex hiện token,
   không đoán giá. Thêm bảng giá sau này là việc trong `pricing.rs` và cờ
   `ProviderId::priced`, không phải sửa giao diện.
3. **Mỗi provider một icon riêng trên khay / menu bar**, không gộp số của hai
   provider vào một icon. Icon khay 32 pixel chỉ chứa được ba chữ số đọc rõ.
   Trên macOS mỗi mục là chữ: tiền tố rồi tới số, ví dụ `CC 41`. Tiền tố do
   người dùng đặt trong cấu hình, mặc định `CC` / `CX`, xóa trống thì chỉ hiện
   số. Trên Windows icon có thêm một dải màu ở cạnh dưới (cam cho
   Claude, xanh dương cho Codex), và dải này bị bỏ khi chèn nó vào sẽ làm chữ số
   nhỏ đi một cỡ.
4. **Người dùng chọn provider ở hai chỗ, độc lập với nhau:** hiện trong widget,
   và hiện số trên khay. Provider không được chọn ở chỗ nào thì app không đọc
   file của nó.

5. **Ẩn app khỏi Dock macOS.** Dùng `ActivationPolicy::Accessory` để app chạy
   như tiện ích menu bar, vẫn mở được widget và cửa sổ cấu hình. Mỗi provider
   có số riêng trên menu bar và widget; không cần một icon chung trên Dock.
   Mở lại widget, mở cấu hình và thoát qua menu bar. Windows giữ chỉ báo taskbar.

## Không làm

- **Không đọc `~/.codex/auth.json`.** File này nằm ngay cạnh `sessions/` và chứa
  token tài khoản OpenAI. Lý do giống ADR 0003: app widget không có lý do gì để
  giữ token này.
- **Không gọi API của OpenAI** để lấy hạn mức mới hơn số trong file. Non-negotiable
  2: app không tự gọi mạng.
- **Chưa làm Gemini, Cursor và provider khác.** Mỗi provider phải được kiểm trước
  xem máy có lưu sẵn dữ liệu token không. Cái nào chỉ lấy được bằng credential
  hoặc qua mạng thì không làm.

## Hệ quả

- Bản hạn mức lấy từ session chỉ mới bằng lần chạy Codex gần nhất trên máy.
  App ưu tiên bản mới nhất giữa session và CLI, xem ADR 0006. Bản đọc cũ được
  ghi thời điểm đọc; qua reset, cửa sổ cũ hiện 0% và không đoán thời điểm reset mới.
- `Snapshot` đổi thành danh sách `providers`. Widget, khay, cảnh báo và thanh
  taskbar đều đi qua từng provider. Thanh taskbar Windows chỉ có một nút cho cả app, nên
  nó hiện phần trăm phiên cao nhất trong các provider được chọn cho khay; nếu
  danh sách khay rỗng thì lấy trong các provider đang hiện. App macOS không
  xuất hiện trên Dock.
