# AI Usage Widget

Một cửa sổ nhỏ (mặc định luôn nằm trên các cửa sổ khác), cộng với con số trên khay
hệ thống / menu bar, cho xem cùng lúc mức dùng **Claude Code** và **Codex**: mỗi bên
đã dùng bao nhiêu phần trăm hạn mức, hôm nay đã dùng bao nhiêu token, và riêng Claude thì lượng token đó nếu
trả theo giá API sẽ hết bao nhiêu tiền. Mỗi provider có một cột trong widget và một
con số riêng trên khay (`CC 41  CX 22`, chữ đứng trước số đổi được). Provider nào
hiện ở widget, provider nào hiện trên khay là do bạn chọn.

Chạy trên Windows và macOS. Bản thân app không mở kết nối mạng nào: token và tiền
quy đổi đều đọc từ file trên máy bạn. Phần trăm hạn mức đã dùng thì app lấy bằng cách chạy
CLI của từng provider, và CLI đó hỏi server của nó bằng tài khoản bạn đang đăng
nhập: `claude -p "/usage"` cho Claude, `codex app-server` cho Codex. Nếu không chạy
được CLI của Codex, widget hiện số hạn mức mà Codex ghi vào file session ở lần bạn
chạy Codex gần nhất, nên số đó có thể đã cũ.

English: [README.md](README.md).

## Widget hiện những gì

Ví dụ một cột Claude Code (chỗ Claude hiện tiền thì Codex hiện token):

```
┌─────────────────────────────────────────┐
│  Phiên 5 giờ                 41%        │
│  ███████░░░░░░░░░░      còn 1h52m       │
│  nếu dùng như hiện tại: 68% khi reset   │
├─────────────────────────────────────────┤
│  Tuần · mọi model      23%  ███░░░      │
│  Tuần · Fable          22%  ███░░░      │
├─────────────────────────────────────────┤
│  Hôm nay               $85.31           │
│  gấp 1.4 lần mức trung bình 7 ngày      │
│  ▁▂▅▃█▂▁▄▆▃▂▅█▃                         │
└─────────────────────────────────────────┘
```

Dòng "nếu dùng như hiện tại" (dòng thứ ba trong ví dụ) đáng xem nhất. Nó không cho
biết bạn đã dùng tới đâu, mà cho biết nếu cứ dùng đều như từ lúc khoảng hạn mức này
bắt đầu (5 giờ với phiên, 7 ngày với tuần) tới giờ, thì tới lúc reset sẽ lên bao
nhiêu phần trăm. Nếu dùng như vậy mà hạn mức hết trước giờ
reset, dòng này ghi luôn giờ hết.

Từng thẻ bật tắt riêng được: phần trăm phiên và tuần, dự đoán hết hạn mức, tiền
hoặc token hôm nay, biểu đồ 14 ngày, tỉ lệ model, tỉ lệ đọc từ cache, project tốn
nhất, và phiên đang mở.

### Con số tiền nghĩa là gì

Đó là **số tiền bạn sẽ trả nếu lượng token đó bị tính theo giá API**, không phải
tiền bị trừ khỏi tài khoản. Dùng gói subscription thì thứ bị trừ là hạn mức chứ
không phải tiền, nên hai con số này khác nhau; widget ghi rõ "quy đổi theo giá API"
cạnh con số. App không có bảng giá cho Codex, nên mọi số của Codex là token.

## Cài đặt

Tải bản cài đúng máy ở trang
[Releases](https://github.com/hoha-dev/ai-usage-widget/releases):

| Máy | File |
|---|---|
| macOS chip Apple (M1 trở lên) | `…_aarch64.dmg` |
| macOS chip Intel | `…_x64.dmg` |
| Windows | `…_x64-setup.exe` |

Bản cài **chưa được ký số**: trong `tauri.conf.json` và workflow release không cấu
hình chứng chỉ ký nào. Vì vậy hệ điều hành sẽ cảnh báo khi mở lần đầu:

- **macOS:** sau lần đầu bị chặn, vào System Settings → Privacy & Security rồi bấm
  *Open Anyway*. Hoặc xóa đánh dấu "tải từ Internet" một lần bằng lệnh
  `xattr -dr com.apple.quarantine "/Applications/AI Usage.app"`.
- **Windows:** SmartScreen hiện cảnh báo thì bấm *More info* → *Run anyway*.

## Cách dùng

- **Nhấn trái** vào con số trên khay / menu bar: widget đang ẩn thì hiện ra, đang
  hiện thì ẩn đi.
- **Nhấn phải** vào con số trên khay / menu bar: menu gồm "Hiện widget", "Mở cấu
  hình", "Đọc lại ngay", "Thoát". Mục "Hiện widget" lúc nào cũng làm widget hiện
  ra, dù trước đó nó đang ẩn hay đang hiện; nó không bật/tắt như nhấn trái.
- Bấm đóng widget chỉ ẩn nó đi; app vẫn chạy trên khay.
- Trên macOS, app không có icon trên Dock mà chạy như tiện ích menu bar, nên muốn
  mở lại widget, mở cấu hình hay thoát app thì làm qua menu bar. Trên Windows, nút
  taskbar còn hiện phần trăm phiên cao nhất trong các provider.

Giao diện mặc định là tiếng Việt; đổi sang tiếng Anh ở *Cấu hình → Hiển thị → Ngôn
ngữ*.

Cấu hình lưu ở:

- macOS: `~/Library/Application Support/ai-usage-widget/settings.json`
- Windows: `%APPDATA%\ai-usage-widget\settings.json`

## Dữ liệu lấy từ đâu

| Nguồn | Cho số gì | Đọc lại sau mỗi |
|---|---|---|
| `~/.claude/projects/**/*.jsonl` | token Claude, tiền quy đổi theo giá API, chia theo project và model | 3 giây |
| `claude -p "/usage"` | phần trăm hạn mức phiên và tuần của Claude | 3 phút |
| `codex app-server` → `account/rateLimits/read` | Hạn mức Codex hiện tại | 3 phút |
| `~/.codex/sessions/**/rollout-*.jsonl` | token và phần trăm hạn mức Codex, tính tới lần chạy Codex gần nhất trên máy này | 3 giây |

Cả hai lệnh đọc hạn mức đều đi qua mạng, và người gọi mạng là CLI (bằng tài khoản
của bạn), không phải app. Cả hai đều không chạy model nên không tốn token: JSON của
`/usage` ghi `total_cost_usd: 0` và `num_turns: 0`, còn với `codex app-server` app
chỉ gọi `account/rateLimits/read`, không mở thread nào. Mỗi lần chạy `/usage` mất
khoảng 3 giây để khởi động CLI, nên các lệnh đọc hạn mức chỉ chạy 3 phút một lần
(đổi được trong cấu hình).

Nếu báo cáo `/usage` đổi cách viết đến mức không đọc được dòng hạn mức nào, widget
hiện nguyên văn báo cáo dưới thông báo lỗi, thay vì để thẻ trống.

Hạn mức Codex được đọc qua `codex app-server` theo chu kỳ usage đã cấu hình
(mặc định 3 phút), độc lập với Claude. App chọn bản đọc mới nhất giữa CLI và
session. Lỗi giữ số cũ và giãn nhịp tối đa 30 phút. Dùng menu Đọc lại ngay hoặc
nút Đọc lại ở thẻ lỗi Codex để thử lại. Thư mục Codex đã cấu hình được truyền
cho CLI bằng `CODEX_HOME`.

App **không** đọc `~/.claude/.credentials.json` hay `~/.codex/auth.json`, và
**không** gửi số liệu usage của bạn đi đâu cả. Lý do trong
[ADR 0003](docs/decisions/0003-khong-doc-credentials.md).

### Khi app không tìm thấy nguồn dữ liệu

- **Không tìm thấy lệnh `claude`.** App mở từ Finder không nhận `PATH` của
  terminal, nên app tự đi tìm file `claude`. Vẫn không thấy thì chạy `which claude`
  trong terminal rồi dán kết quả vào *Cấu hình → Nguồn dữ liệu → Claude Code →
  Đường dẫn tới lệnh `claude`*. Bốn chỗ app lần lượt tìm được ghi trong
  [ADR 0004](docs/decisions/0004-tim-lenh-claude.md).
- **Không có số liệu Codex.** App đọc `$CODEX_HOME/sessions`, không có biến đó thì
  đọc `~/.codex/sessions`. App mở từ Finder hoặc tự mở khi đăng nhập không thấy
  biến đặt trong `.zshrc` hay `.bashrc`, nên nếu thư mục dữ liệu Codex của bạn nằm
  chỗ khác thì điền thư mục đó vào *Cấu hình → Nguồn dữ liệu → Codex → Thư mục Codex
  (CODEX_HOME)*. Viết `~` được.
- **Không tìm thấy Codex CLI.** Trên macOS, app tìm lệnh `codex` trong `PATH`, rồi
  lần lượt ở `~/.local/bin`, `~/.bun/bin`, các bản Node của nvm (bản mới nhất
  trước), `/opt/homebrew/bin` và `/usr/local/bin`. Trên Windows, app tìm
  `codex.exe` hoặc `codex.cmd` trong `PATH`, rồi trong `.local\bin` và `.bun\bin`
  dưới thư mục người dùng. Hiện chưa có ô cấu hình đường dẫn tới
  `codex`. Không có CLI thì token Codex vẫn hiện, còn hạn mức lấy từ file session.

## Phát triển

Cần Rust toolchain:

```bash
winget install Rustlang.Rustup                                      # Windows
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh      # macOS
```

Windows 11 có sẵn WebView2, macOS dùng WKWebView của hệ thống, nên cả hai không
phải cài thêm runtime nào. macOS cần Xcode Command Line Tools để có linker:

```bash
xcode-select --install     # bỏ qua nếu đã cài
```

Sau đó:

```bash
npm install
npm run tauri dev
```

Đóng gói: `npm run tauri build`. Chạy trên macOS ra file `.dmg`, chạy trên Windows
ra installer NSIS. Không build chéo nền tảng được, và target không thuộc nền tảng
đang chạy bị bỏ qua mà **không báo lỗi**.

App đọc chính các file transcript chứa nội dung hội thoại của bạn. Test dùng dữ
liệu mẫu trong `src-tauri/tests/fixtures/`; [AGENTS.md](AGENTS.md) ghi rõ code được
đọc những trường nào khi chạy trên dữ liệu thật.

### Kiểm tra trước khi commit

```bash
cargo fmt    --manifest-path src-tauri/Cargo.toml --check
cargo check  --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test   --manifest-path src-tauri/Cargo.toml
```

Workflow release chạy đúng bốn lệnh này trước khi build, mỗi khi có tag `v*`.

### Build khi proxy chặn GitHub

Trên Windows, `npm run tauri build` phải tải bộ NSIS về để đóng gói installer. Nếu
proxy chặn `github.com` thì bước này lỗi `CONNECT proxy failed: 407`, dù `cargo`
và `npm` vẫn chạy bình thường.

Cách xử lý: tải hai file dưới đây bằng đường khác rồi đặt sẵn vào thư mục Tauri
tìm tới, Tauri sẽ không tải nữa.

| File | Tải ở đâu | SHA1 |
|---|---|---|
| `nsis-3.11.zip` | `github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/` | `EF7FF767E5CBD9EDD22ADD3A32C9B8F4500BB10D` |
| `nsis_tauri_utils.dll` | `github.com/tauri-apps/nsis-tauri-utils/releases/download/nsis_tauri_utils-v0.5.3/` | `75197FEE3C6A814FE035788D1C34EAD39349B860` |

```bash
D="$LOCALAPPDATA/tauri/NSIS"
mkdir -p "$D" && unzip -q nsis-3.11.zip -d /tmp/nx && cp -r /tmp/nx/nsis-3.11/. "$D/"
mkdir -p "$D/Plugins/x86-unicode" && cp nsis_tauri_utils.dll "$D/Plugins/x86-unicode/"
```

Tauri kiểm đúng 13 đường dẫn dưới đây; **thiếu một cái là nó xóa cả thư mục rồi
tải lại từ đầu**, nên phải đặt đủ hết trước khi build:

```
makensis.exe                    Include/MUI2.nsh
Bin/makensis.exe                Include/FileFunc.nsh
Stubs/lzma-x86-unicode          Include/x64.nsh
Stubs/lzma_solid-x86-unicode    Include/nsDialogs.nsh
Plugins/x86-unicode/            Include/WinMessages.nsh
  nsis_tauri_utils.dll          Include/Win/COM.nsh
                                Include/Win/Propkey.nsh
                                Include/Win/RestartManager.nsh
```

Phiên bản phải đúng: Tauri CLI hiện tại đòi NSIS 3.11 và plugin v0.5.3, bản khác
bị từ chối vì sai SHA1.

## Tài liệu

| File | Nội dung |
|---|---|
| [docs/backlog.md](docs/backlog.md) | danh sách việc, 44 mục, mỗi mục có tiêu chí nghiệm thu |
| [docs/data-sources.md](docs/data-sources.md) | ba nguồn dữ liệu, kèm số đo thật |
| [docs/architecture.md](docs/architecture.md) | kiến trúc và luồng dữ liệu |
| [docs/ui-spec.md](docs/ui-spec.md) | bố cục và từng mục cấu hình |
| [docs/decisions/](docs/decisions/) | vì sao chọn Tauri, chọn nguồn dữ liệu nào, vì sao không đụng tới credentials, cách tìm lệnh `claude`, hỗ trợ nhiều provider |
| [AGENTS.md](AGENTS.md) | quy tắc cho AI agent làm việc trong repo |

## Số đo hiệu năng và kích thước

Đo trước khi thêm Codex; bản hiện tại chưa đo lại.

| | Windows 11 | macOS 15 ARM |
|---|---|---|
| Bản cài | 2.0 MB (NSIS) | 2.7 MB (`.dmg`) |
| Kích thước binary | 8.8 MB | 6.2 MB (Mach-O arm64) |
| Build lại từ đầu | — | 2 phút 7 giây |
| RAM lúc không làm gì | 181 MB private (app 8.5 MB + 6 tiến trình WebView2) | chưa đo |
| Quét 98 MB transcript | 207 ms | chưa đo |
| Một lần chạy `claude -p /usage` | ~2.9 giây, 0 token | ~2.9 giây, 0 token |

RAM đo được cao hơn nhiều so với dự tính ban đầu, và làm yếu đi lý do chọn Tauri;
xem phần bổ sung cuối [ADR 0001](docs/decisions/0001-tauri-thay-vi-electron.md).

## Tiến độ dự án

Xong 40/45 mục trong backlog. Phần nhiều provider đã có: nguồn Codex, widget nhiều
cột, và mỗi provider một mục trên khay.

Còn chờ người kiểm trên máy thật:

- **CUW-052** mục menu bar trên macOS chỉ có chữ, không icon.
- **CUW-082** bản cài macOS: không có icon trên Dock, mục "giấu khỏi taskbar"
  không xuất hiện trên macOS, cấu hình nằm ở
  `~/Library/Application Support/ai-usage-widget/`.
- **CUW-094** mỗi provider một mục trên khay, trên cả macOS lẫn Windows.

Đã đo nhưng chưa sửa: chưa đo lại bảng giá Claude có đủ các model đang dùng không
(**CUW-097**), và quét toàn bộ transcript Claude mất 3.7 giây với 7997 file
(**CUW-098**).

Chi tiết trong [docs/backlog.md](docs/backlog.md).

## Giấy phép

[MIT](LICENSE)
