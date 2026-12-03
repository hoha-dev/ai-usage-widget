# 0006 — Đọc hạn mức Codex qua CLI

Ngày: 2026-12-03 · Trạng thái: đã chốt

## Bối cảnh

Hạn mức trong session chỉ mới bằng lần Codex chạy gần nhất trên máy. Codex CLI
có giao thức app-server với `account/rateLimits/read`, trả JSON mà không cần
chạy model. Người dùng yêu cầu bổ sung nguồn này tương tự Claude `/usage`.

## Quyết định

- Widget chạy CLI qua stdio; chỉ CLI xử lý đăng nhập và gọi server. Widget
  không đọc token, không tự gọi API và không gửi dữ liệu transcript ra ngoài.
- Khởi tạo giao thức rồi đọc hạn mức, không tạo thread hoặc turn. Tắt analytics
  cho tiến trình này. Chọn bucket Codex, phân loại cửa sổ theo độ dài.
- Dùng cùng `CODEX_HOME` với nguồn session, cùng chu kỳ usage đã cấu hình.
  Không chạy khi Codex không hiện ở widget hay khay. Bật/tắt `/usage` Claude
  không ảnh hưởng nguồn Codex.
- Chọn bản đọc mới nhất giữa CLI và session. Lỗi giữ bản cũ, báo lỗi riêng cho
  Codex, cho phép đọc lại và giãn nhịp tối đa 30 phút. Đổi thư mục Codex xóa cache.
- Timeout 30 giây; dừng và thu hồi child process. Không giữ khóa snapshot lúc
  chờ CLI. Nguồn Claude và Codex có vòng polling độc lập.

## Hệ quả và kiểm chứng

Cần Codex CLI hỗ trợ app-server; nếu thiếu hoặc chưa đăng nhập, token từ session
vẫn hiện bình thường. Không đoán hạn mức từ bucket khác hoặc cửa sổ thiếu độ dài.
Đã kiểm trên macOS với CLI 0.173.0: lấy được cửa sổ 5 giờ và tuần. Windows chưa
chạy thử trực tiếp. Nguồn CLI thay thế giới hạn độ mới chỉ dựa vào file trong
ADR 0005; nguyên tắc không đọc credential vẫn giữ nguyên.

Tài liệu giao thức: https://developers.openai.com/codex/app-server
