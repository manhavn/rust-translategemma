# TranslateGemma CLI Tool

Công cụ CLI bằng Rust hỗ trợ dịch thuật tự động thông qua mô hình **TranslateGemma** (bản build trên Gemma 3). Công cụ tự động phân tích cú pháp dữ liệu ngôn ngữ từ `docs.txt`, tạo prompt dịch thuật chuẩn và xuất ra cả file Script Curl lẫn cấu hình YAML để tích hợp vào các hệ thống khác.

## Tính năng nổi bật

- **Nhúng sẵn tài liệu:** Tự động nhúng danh sách 55 ngôn ngữ (581 biến thể ngôn ngữ/quốc gia) trực tiếp vào file thực thi tại thời điểm compile, không cần file `docs.txt` đi kèm khi chạy.
- **Tìm kiếm ngôn ngữ thông minh:** Hỗ trợ chỉ định ngôn ngữ nguồn (`source`) và đích (`target`) theo 3 cách:
  - **ID là số:** (Ví dụ: `90` cho English, `557` cho Vietnamese).
  - **Mã ngôn ngữ (Code):** (Ví dụ: `en`, `vi`, `vi-VN`, `zh-Hans`).
  - **Tên ngôn ngữ (Language name):** (Ví dụ: `English`, `Vietnamese`). Hệ thống tự động ưu tiên mã ngắn nhất nếu có trùng lặp tên (gõ `English` sẽ chọn `en` thay vì các biến thể khác như `en-US`).
  - **Gợi ý khi gõ sai:** Tự động hiển thị danh sách gợi ý gần đúng nếu truy vấn không khớp.
- **Đầu vào linh hoạt:** Dịch đoạn văn bản trực tiếp từ tham số dòng lệnh hoặc đọc từ file văn bản (`.txt`, `.md`). Hỗ trợ nhận dữ liệu qua Standard Input (`stdin`) bằng cách truyền ký tự `-`.
- **Hỗ trợ Build Portable:** Đi kèm script build tĩnh (`musl`) giúp tạo ra file chạy độc lập trên mọi hệ điều hành Linux (bao gồm Alpine, Ubuntu, Debian, Fedora...) không phụ thuộc glibc.

---

## Cấu trúc thư mục

- `src/main.rs`: Mã nguồn chính của chương trình Rust.
- `Cargo.toml`: Khai báo thông tin dự án và các thư viện phụ thuộc (`clap`, `serde`, `serde_json`, `serde_yaml`, `anyhow`).
- `build-portable.sh`: Script build bản phát hành độc lập (portable).
- `docs.txt`: Tài liệu gốc chứa hướng dẫn Prompt và danh sách các ngôn ngữ được hỗ trợ.

---

## Hướng dẫn cài đặt và biên dịch

### Cách 1: Build thông thường
Yêu cầu hệ thống đã cài đặt Rust và Cargo:
```bash
cargo build --release
```
File thực thi sau khi build nằm ở: `target/release/translategemma`.

### Cách 2: Build bản Portable (Chạy được trên mọi hệ điều hành Linux)
Chạy script:
```bash
./build-portable.sh
```
Script sẽ biên dịch tĩnh sử dụng target `x86_64-unknown-linux-musl` và tạo ra file thực thi `translategemma` trực tiếp ở thư mục gốc của dự án.

---

## Hướng dẫn sử dụng

### 1. Xem danh sách ngôn ngữ hỗ trợ
Lệnh hiển thị bảng danh sách ngôn ngữ gồm ID, mã ngôn ngữ (Code) và tên ngôn ngữ (Language):
```bash
./translategemma --list
# hoặc
./translategemma list
```

### 2. Tạo yêu cầu dịch thuật
Cú pháp cơ bản:
```bash
./translategemma -s <SOURCE> -t <TARGET> "<TEXT_OR_FILE>" [OPTIONS]
```

#### Các tham số:
- `-s, --source`: Ngôn ngữ nguồn (nhập ID, Code hoặc Tên).
- `-t, --target`: Ngôn ngữ đích (nhập ID, Code hoặc Tên).
- `TEXT_OR_FILE`: Văn bản cần dịch, hoặc đường dẫn tới file cần dịch (ví dụ: `input.txt`, `readme.md`). Truyền `-` để đọc trực tiếp từ terminal (`stdin`).

#### Các tùy chọn nâng cao:
- `--api-url`: Địa chỉ API Endpoint (Mặc định: `http://localhost:11434/v1/chat/completions`).
- `--model`: Tên mô hình AI sử dụng (Mặc định: `translate-gemma`).
- `--api-key`: API key cho Header Authorization (Mặc định: `YOUR_API_KEY`).
- `--out-curl`: Đường dẫn xuất file Script Curl (Mặc định: `translate_curl.sh`).
- `--out-yaml`: Đường dẫn xuất file cấu hình YAML (Mặc định: `translate.yaml`).
- `-r, --run`: Thực thi gọi API trực tiếp dựa trên cấu hình từ file YAML. Nếu chỉ truyền `-r` / `--run` thì mặc định sẽ tìm file `translate.yaml`. Bạn cũng có thể truyền đường dẫn đến một file YAML tùy ý (ví dụ: `-r custom_translate.yaml`).
- `-o, --output`: Đường dẫn lưu file kết quả dịch thuật sau khi gọi API thành công (chỉ hoạt động khi sử dụng tùy chọn `-r` / `--run`).

---

## Ví dụ thực tế

### Ví dụ 1: Dịch trực tiếp văn bản truyền qua tham số
Sử dụng ID hoặc mã ngôn ngữ:
```bash
./translategemma -s en -t es "Hello, how are you today?"
# hoặc dùng ID
./translategemma -s 90 -t 207 "Hello, how are you today?"
```

### Ví dụ 2: Dịch nội dung của một file Markdown
```bash
./translategemma -s English -t Vietnamese bài_viết.md
```

### Ví dụ 3: Đọc dữ liệu từ đường ống (Pipeline Stdin)
```bash
cat file.txt | ./translategemma -s en -t vi -
```

### Ví dụ 4: Gọi API trực tiếp bằng file cấu hình YAML (Mới)
```bash
# Sử dụng file cấu hình mặc định (translate.yaml)
./translategemma -r

# Sử dụng file cấu hình mặc định và lưu kết quả dịch thuật vào file output.txt
./translategemma -r -o output.txt

# Sử dụng file cấu hình tùy chỉnh và lưu kết quả dịch thuật vào file output.txt
./translategemma -r /đường_dẫn/đến/file_cấu_hình.yaml -o output.txt
```

---

## File kết quả đầu ra

Sau khi chạy lệnh dịch thuật thành công, chương trình sẽ tự động sinh ra 2 file:

### 1. Script Curl (`translate_curl.sh`)
File script shell chứa lệnh `curl` có thể thực thi ngay lập tức để gửi request POST JSON đến API chat completion `v1/chat/completions`. Lệnh sử dụng định dạng Heredoc để bảo vệ nội dung văn bản dịch:
```bash
#!/bin/bash
curl -X POST "http://localhost:11434/v1/chat/completions" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_API_KEY" \
  -d @- <<'EOF'
{
  "model": "translate-gemma",
  "messages": [
    {
      "role": "user",
      "content": "You are a professional English (en) to Spanish (es) translator. Your goal is to accurately convey the meaning and nuances of the original English text while adhering to Spanish grammar, vocabulary, and cultural sensitivities.\nProduce only the Spanish translation, without any additional explanations or commentary. Please translate the following English text into Spanish:\n\n\nHello, how are you today?"
    }
  ]
}
EOF
```

### 2. Cấu hình YAML (`translate.yaml`)
Chứa tất cả các tham số cần thiết để các công cụ tự động hóa hoặc phần mềm khác có thể đọc và thực thi gọi API:
```yaml
url: http://localhost:11434/v1/chat/completions
method: POST
headers:
  Authorization: Bearer YOUR_API_KEY
  Content-Type: application/json
body:
  model: translate-gemma
  messages:
  - role: user
    content: |-
      You are a professional English (en) to Spanish (es) translator. Your goal is to accurately convey the meaning and nuances of the original English text while adhering to Spanish grammar, vocabulary, and cultural sensitivities.
      Produce only the Spanish translation, without any additional explanations or commentary. Please translate the following English text into Spanish:


      Hello, how are you today?
```
