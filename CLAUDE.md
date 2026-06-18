# TranslateGemma CLI Tool - Developer Guide

This CLI tool generates translation requests for the **TranslateGemma** model using the format described in `docs.txt`.

## Build Instructions

To build the tool:
```bash
cargo build --release
```

## Running the CLI

### 1. List Supported Languages
To show a list of all languages with their sequential numeric ID, Code, and Language name:
```bash
cargo run -- --list
# or
cargo run -- list
```

### 2. Generate Translation Files (Curl & YAML)
To generate the curl script and YAML config file:
```bash
cargo run -- -s <SOURCE> -t <TARGET> "<TEXT_OR_FILE_PATH>"
```
- `<SOURCE>`: Can be a numeric ID (e.g. `90`), Code (e.g. `en`), or Language Name (e.g. `English`).
- `<TARGET>`: Can be a numeric ID (e.g. `207`), Code (e.g. `es`), or Language Name (e.g. `Spanish`).
- `<TEXT_OR_FILE_PATH>`: The text to translate, or the path to a `.txt` or `.md` file to translate. Use `-` to read from standard input.

#### Additional Options
- `--api-url`: Custom API endpoint (default: `http://localhost:11434/v1/chat/completions`)
- `--model`: Custom model name (default: `translate-gemma`)
- `--api-key`: Custom API authorization key (default: `YOUR_API_KEY`)
- `--out-curl`: Output path for the generated curl bash script (default: `translate_curl.sh`)
- `--out-yaml`: Output path for the generated YAML config file (default: `translate.yaml`)

## Output Structure

1. **Curl Script (`translate_curl.sh`)**:
   Contains a `curl` POST command with a JSON payload formatted for OpenAI-compatible `v1/chat/completions` API.
2. **YAML Config (`translate.yaml`)**:
   Contains the request parameters (`url`, `method`, `headers`, `body`) in YAML format for integration with other automation tools.
