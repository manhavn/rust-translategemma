use clap::{Parser, Subcommand};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use anyhow::{Context, Result};

const DOCS: &str = include_str!("../docs.txt");

#[derive(Debug, Clone)]
struct Language {
    id: usize,
    code: String,
    name: String,
}

#[derive(Parser, Debug)]
#[command(name = "translategemma")]
#[command(version = "0.1.0")]
#[command(about = "TranslateGemma CLI Tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// List all supported languages
    #[arg(short, long)]
    list: bool,

    /// Source language (ID, name, or code)
    #[arg(short, long)]
    source: Option<String>,

    /// Target language (ID, name, or code)
    #[arg(short, long)]
    target: Option<String>,

    /// Text to translate, or path to a .txt/.md file. Use "-" to read from stdin.
    #[arg(value_name = "TEXT_OR_FILE")]
    text: Option<String>,

    /// API endpoint URL
    #[arg(long, default_value = "http://localhost:11434/v1/chat/completions")]
    api_url: String,

    /// Model name
    #[arg(long, default_value = "translate-gemma")]
    model: String,

    /// API key for Authorization header
    #[arg(long, default_value = "YOUR_API_KEY")]
    api_key: String,

    /// Output path for the generated curl script
    #[arg(long, default_value = "translate_curl.sh")]
    out_curl: String,

    /// Output path for the YAML configuration file
    #[arg(long, default_value = "translate.yaml")]
    out_yaml: String,

    /// Call the API using the configuration from a YAML file (defaults to translate.yaml if no path is specified)
    #[arg(short, long, value_name = "YAML_FILE", num_args = 0..=1, default_missing_value = "translate.yaml")]
    run: Option<String>,

    /// Output path for the translation result text (used with --run)
    #[arg(short, long, value_name = "OUTPUT_FILE")]
    output: Option<String>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List all supported languages
    List,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct ChatRequestBody {
    model: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct YamlConfig {
    url: String,
    method: String,
    headers: BTreeMap<String, String>,
    body: ChatRequestBody,
}

#[derive(Debug, serde::Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, serde::Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

fn main() -> Result<()> {
    let args = Cli::parse();
    let langs = parse_languages();

    if args.list || matches!(args.command, Some(Commands::List)) {
        list_languages(&langs);
        return Ok(());
    }

    if let Some(config_path) = &args.run {
        run_api_from_yaml(config_path, args.output.as_deref())?;
        return Ok(());
    }

    // If neither list nor enough translate args are provided, show help
    if args.source.is_none() && args.target.is_none() && args.text.is_none() {
        Cli::parse_from(["translategemma", "--help"]);
        return Ok(());
    }

    let source_query = args.source.context("Missing source language (-s or --source is required for translation)")?;
    let target_query = args.target.context("Missing target language (-t or --target is required for translation)")?;
    let text_query = args.text.context("Missing text to translate (provide text or path to a file as the last argument)")?;

    // Resolve source and target languages
    let source_lang = resolve_language(&langs, &source_query).raw_or_suggest(&langs, &source_query, "source")?;
    let target_lang = resolve_language(&langs, &target_query).raw_or_suggest(&langs, &target_query, "target")?;

    // Read text to translate
    let text = read_text(&text_query)?;

    // Generate prompt matching the structure in docs.txt
    // Important: There are two blank lines before the text to translate.
    let prompt = format!(
        "You are a professional {} ({}) to {} ({}) translator. Your goal is to accurately convey the meaning and nuances of the original {} text while adhering to {} grammar, vocabulary, and cultural sensitivities.\n\
        Produce only the {} translation, without any additional explanations or commentary. Please translate the following {} text into {}:\n\n\n{}",
        source_lang.name, source_lang.code, target_lang.name, target_lang.code,
        source_lang.name, target_lang.name,
        target_lang.name, source_lang.name, target_lang.name,
        text
    );

    // Build JSON Request Body
    let request_body = ChatRequestBody {
        model: args.model.clone(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: prompt.clone(),
        }],
    };

    let json_payload = serde_json::to_string_pretty(&request_body)
        .context("Failed to serialize request body to JSON")?;

    // Build Bash script with curl command
    // Using <<'EOF' prevents bash shell expansion of variables/symbols in the text.
    let curl_content = format!(
        "#!/bin/bash\n\
        curl -X POST \"{}\" \\\n\
          -H \"Content-Type: application/json\" \\\n\
          -H \"Authorization: Bearer {}\" \\\n\
          -d @- <<'EOF'\n\
        {}\n\
        EOF\n",
        args.api_url, args.api_key, json_payload
    );

    // Build YAML configuration
    let mut headers = BTreeMap::new();
    headers.insert("Content-Type".to_string(), "application/json".to_string());
    headers.insert("Authorization".to_string(), format!("Bearer {}", args.api_key));

    let yaml_config = YamlConfig {
        url: args.api_url.clone(),
        method: "POST".to_string(),
        headers,
        body: request_body,
    };

    let yaml_content = serde_yaml::to_string(&yaml_config)
        .context("Failed to serialize config to YAML")?;

    // Write output files
    fs::write(&args.out_curl, curl_content)
        .with_context(|| format!("Failed to write curl script to {}", args.out_curl))?;
    
    // Set execution permissions on unix
    make_executable(&args.out_curl)?;

    fs::write(&args.out_yaml, yaml_content)
        .with_context(|| format!("Failed to write YAML config to {}", args.out_yaml))?;

    // Display summary of resolved configuration and files created
    println!("=== TranslateGemma Configuration ===");
    println!("Source: {} ({}) [ID: {}]", source_lang.name, source_lang.code, source_lang.id);
    println!("Target: {} ({}) [ID: {}]", target_lang.name, target_lang.code, target_lang.id);
    println!("API URL: {}", args.api_url);
    println!("Model:   {}", args.model);
    println!("\n=== Files Generated ===");
    println!("1. Curl command script: {} (chmod +x)", args.out_curl);
    println!("2. YAML configuration:  {}", args.out_yaml);

    Ok(())
}

fn parse_languages() -> Vec<Language> {
    let mut langs = Vec::new();
    let mut in_supported_languages = false;
    let mut id = 1;

    for line in DOCS.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.contains("Supported Languages") {
            in_supported_languages = true;
            continue;
        }

        if in_supported_languages {
            if trimmed.starts_with("Code") && trimmed.contains("Language") {
                continue;
            }

            if let Some((code, name)) = trimmed.split_once(|c: char| c.is_ascii_whitespace()) {
                let code = code.trim().to_string();
                let name = name.trim().to_string();

                langs.push(Language {
                    id,
                    code,
                    name,
                });
                id += 1;
            }
        }
    }

    langs
}

fn resolve_language(langs: &[Language], query: &str) -> Option<Language> {
    let query_trimmed = query.trim();
    if query_trimmed.is_empty() {
        return None;
    }

    // 1. Try to parse as ID (numeric)
    if let Ok(id) = query_trimmed.parse::<usize>() {
        if let Some(lang) = langs.iter().find(|l| l.id == id) {
            return Some(lang.clone());
        }
    }

    // 2. Try to match as code (case-insensitive)
    let query_lower = query_trimmed.to_lowercase();
    if let Some(lang) = langs.iter().find(|l| l.code.to_lowercase() == query_lower) {
        return Some(lang.clone());
    }

    // 3. Try to match as language name (case-insensitive)
    let matches: Vec<&Language> = langs.iter()
        .filter(|l| l.name.to_lowercase() == query_lower)
        .collect();

    if !matches.is_empty() {
        // Find best match:
        // - prioritizing length 2 code (e.g. "en" instead of "en-US" for "English")
        // - then shortest code length
        // - then first match
        let &best = matches.iter()
            .min_by_key(|l| {
                let len = l.code.len();
                if len == 2 {
                    0
                } else {
                    len
                }
            })
            .unwrap();
        return Some(best.clone());
    }

    None
}

trait ResolveResultExt {
    fn raw_or_suggest(self, langs: &[Language], query: &str, role: &str) -> Result<Language>;
}

impl ResolveResultExt for Option<Language> {
    fn raw_or_suggest(self, langs: &[Language], query: &str, role: &str) -> Result<Language> {
        match self {
            Some(lang) => Ok(lang),
            None => {
                let query_lower = query.to_lowercase();
                // Find up to 5 suggested languages containing query as a substring
                let suggestions: Vec<&Language> = langs.iter()
                    .filter(|l| l.name.to_lowercase().contains(&query_lower) || l.code.to_lowercase().contains(&query_lower))
                    .take(5)
                    .collect();

                let mut err_msg = format!("Could not resolve {} language from query '{}'.", role, query);
                if !suggestions.is_empty() {
                    err_msg.push_str("\nDid you mean one of these?");
                    for s in suggestions {
                        err_msg.push_str(&format!("\n  ID: {:<4} | Code: {:<10} | Language: {}", s.id, s.code, s.name));
                    }
                }
                err_msg.push_str("\nRun the command with --list or 'list' subcommand to see all options.");
                anyhow::bail!(err_msg)
            }
        }
    }
}

fn read_text(input: &str) -> Result<String> {
    if input == "-" {
        use std::io::{self, Read};
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)
            .context("Failed to read from standard input")?;
        return Ok(buffer);
    }

    let path = Path::new(input);
    if path.is_file() && path.exists() {
        fs::read_to_string(path)
            .with_context(|| format!("Failed to read file from path: {}", input))
    } else {
        Ok(input.to_string())
    }
}

fn list_languages(langs: &[Language]) {
    use std::io::{self, Write};
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    let max_id_width = langs.iter().map(|l| l.id.to_string().len()).max().unwrap_or(4).max(2);
    let max_code_width = langs.iter().map(|l| l.code.len()).max().unwrap_or(4).max(4);
    let max_name_width = langs.iter().map(|l| l.name.len()).max().unwrap_or(8).max(8);

    if writeln!(handle, "{:<id_w$} | {:<code_w$} | {:<name_w$}", "ID", "Code", "Language", id_w = max_id_width, code_w = max_code_width, name_w = max_name_width).is_err() {
        return;
    }
    if writeln!(handle, "{:-<id_w$}-+-{:-<code_w$}-+-{:-<name_w$}", "", "", "", id_w = max_id_width, code_w = max_code_width, name_w = max_name_width).is_err() {
        return;
    }
    for lang in langs {
        if writeln!(handle, "{:<id_w$} | {:<code_w$} | {:<name_w$}", lang.id, lang.code, lang.name, id_w = max_id_width, code_w = max_code_width, name_w = max_name_width).is_err() {
            return;
        }
    }
}

#[cfg(unix)]
fn make_executable(path: &str) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms)
        .with_context(|| format!("Failed to set executable permissions on {}", path))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &str) -> Result<()> {
    Ok(())
}

fn run_api_from_yaml(config_path: &str, output_path: Option<&str>) -> Result<()> {
    println!("Loading configuration from {}...", config_path);
    let yaml_str = fs::read_to_string(config_path)
        .with_context(|| format!("Failed to read YAML config file from {}", config_path))?;
    
    let config: YamlConfig = serde_yaml::from_str(&yaml_str)
        .with_context(|| format!("Failed to parse YAML config from {}", config_path))?;

    println!("Calling API ({} {})...", config.method, config.url);
    
    // Create the request
    let mut req = ureq::request(&config.method, &config.url);
    
    // Add headers
    for (key, val) in &config.headers {
        req = req.set(key, val);
    }
    
    // Send the body
    let response = req.send_json(&config.body)
        .context("Failed to send HTTP request")?;
        
    let resp_status = response.status();
    let resp_text = response.into_string()
        .context("Failed to read HTTP response body as string")?;
        
    if resp_status < 200 || resp_status >= 300 {
        anyhow::bail!("API returned error status code: {}\nResponse: {}", resp_status, resp_text);
    }
    
    // Try to parse the response as standard ChatResponse
    let extracted_content = if let Ok(chat_resp) = serde_json::from_str::<ChatResponse>(&resp_text) {
        chat_resp.choices.first().map(|choice| choice.message.content.clone())
    } else {
        None
    };

    if let Some(content) = &extracted_content {
        println!("\n=== Translation Result ===");
        println!("{}", content.trim());
        
        if let Some(out_path) = output_path {
            fs::write(out_path, content)
                .with_context(|| format!("Failed to write translation result to {}", out_path))?;
            println!("\nSaved translation result to: {}", out_path);
        }
    } else {
        // If it's not a standard OpenAI/Gemma response format but still valid JSON, pretty print it, else print raw
        let formatted_text = if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&resp_text) {
            serde_json::to_string_pretty(&json_val).unwrap_or(resp_text.clone())
        } else {
            resp_text.clone()
        };
        
        println!("\n=== API Response ===");
        println!("{}", formatted_text);
        
        if let Some(out_path) = output_path {
            fs::write(out_path, &formatted_text)
                .with_context(|| format!("Failed to write API response to {}", out_path))?;
            println!("\nSaved API response to: {}", out_path);
        }
    }
    
    Ok(())
}

