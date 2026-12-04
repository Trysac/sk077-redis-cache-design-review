#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILES: usize = 5000;
const MAX_DEPTH: usize = 32;
const MAX_FILE_BYTES: u64 = 1_048_576;
const MAX_ARGS_CHARS: usize = 2000;
const USAGE: &str = "usage: cachereview scan DIR [--format json|md]\n";

const EXTENSIONS: &str = "go java js jsx ts tsx mjs cjs cs rs";
const SKIP_DIRS: &str = "node_modules vendor target dist build obj";
const SET_PLAIN: &str = "set setnx stringset stringsetasync setasync";
const WRITE_OTHER: &str = "setex psetex set_ex hset mset hmset";
const READ: &str = "get getasync stringget stringgetasync hget hgetall mget";
const DEL: &str = "del delete unlink keydelete keydeleteasync deleteasync remove evict";
const EXPIRE: &str = "expire pexpire expireat expire_at";
const ORM: &str = "updateone updatemany deleteone deletemany findbyidandupdate";
const TTL_A: &str = "ex px exat pxat keepttl ttl expire expires expiry expiration timeout";
const TTL_B: &str = "duration seconds second secs minutes minute hours hour days time";
const TTL_C: &str = "timespan millis milliseconds";
const GUARD_A: &str = "lock mutex setnx singleflight semaphore jitter random rand stale";
const GUARD_B: &str = "revalidate swr coalesce acquire redlock lease nx synchronized once";
const UNBOUNDED: &str = "query querystring url uri href body payload stringify rawquery";
const INVALIDATE: &str = "invalidate invalidation evict purge bust";

const R01: &str = "SK077-R01";
const R02: &str = "SK077-R02";
const R03: &str = "SK077-R03";
const R04: &str = "SK077-R04";
const R05: &str = "SK077-R05";
const R06: &str = "SK077-R06";

type Found = BTreeSet<(usize, &'static str)>;

/// Stable machine-readable failure of a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The scan target is not a directory.
    NotADirectory(String),
    /// The scan target could not be read.
    Io(String),
}

impl Error {
    /// Stable machine-readable code of the error.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotADirectory(_) => "not_a_directory",
            Self::Io(_) => "io_error",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotADirectory(p) => write!(f, "not a directory: {p}"),
            Self::Io(p) => write!(f, "cannot read: {p}"),
        }
    }
}

impl std::error::Error for Error {}

/// Output format of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Machine-readable JSON.
    Json,
    /// Human-readable Markdown.
    Markdown,
}

impl Format {
    /// Parses `json` or `md`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "json" => Some(Self::Json),
            "md" => Some(Self::Markdown),
            _ => None,
        }
    }
}

/// One finding of a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Rule id such as `SK077-R01`.
    pub rule: &'static str,
    /// File path relative to the scanned directory, with `/` separators.
    pub file: String,
    /// One-based line of the finding.
    pub line: usize,
    /// Fixed human-readable message of the rule.
    pub message: String,
}

/// Result of scanning a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Number of source files analysed.
    pub files_scanned: usize,
    /// Number of files or directories skipped because of a limit or a read error.
    pub files_skipped: usize,
    /// Findings ordered by file, line and rule.
    pub findings: Vec<Finding>,
}

/// What the command line produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Process exit code: 0 clean, 1 findings, 2 usage error.
    pub code: i32,
    /// Text for standard output.
    pub stdout: String,
    /// Text for standard error.
    pub stderr: String,
}

fn clip(text: &str) -> String {
    text.chars().take(100).collect()
}

fn listed(list: &str, word: &str) -> bool {
    list.split(' ').any(|w| w == word)
}

fn any_listed(list: &str, found: &[String]) -> bool {
    found.iter().any(|w| listed(list, w))
}

fn rule_message(rule: &str) -> &'static str {
    match rule {
        R01 => "SET without a TTL (EX/PX/EXPIRE): the key never expires",
        R02 => "Cache key has no prefix or namespace (expected something like user:ID)",
        R03 => "Cache key is built from unbounded data (query string, URL or body)",
        R04 => "Database write without deleting or updating the cached key nearby",
        R05 => "Get-miss-compute-set without lock, jitter or stale-while-revalidate",
        _ => "KEYS pattern in application code blocks Redis: use SCAN or an index set",
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Splits text into lower-case words, breaking on punctuation and camelCase.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut prev_lower = false;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if c.is_uppercase() && prev_lower {
                out.push(std::mem::take(&mut current));
            }
            current.extend(c.to_lowercase());
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
        } else {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            prev_lower = false;
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Blanks comments and returns a mask of the characters inside string literals.
fn mask_source(text: &str) -> (Vec<char>, Vec<bool>) {
    let src: Vec<char> = text.chars().collect();
    let mut out = src.clone();
    let mut mask = vec![false; src.len()];
    let mut quote: Option<char> = None;
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        if let Some(q) = quote {
            mask[i] = true;
            if c == '\\' && q != '`' {
                if i + 1 < src.len() {
                    mask[i + 1] = true;
                }
                i += 2;
                continue;
            }
            if c == q || (c == '\n' && q != '`') {
                quote = None;
            }
            i += 1;
            continue;
        }
        let next = src.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < src.len() && src[i] != '\n' {
                out[i] = ' ';
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            while i < src.len() && !(src[i] == '*' && src.get(i + 1) == Some(&'/')) {
                if src[i] != '\n' {
                    out[i] = ' ';
                }
                i += 1;
            }
            for _ in 0..2 {
                if i < src.len() {
                    out[i] = ' ';
                    i += 1;
                }
            }
            continue;
        }
        if c == '"' || c == '\'' || c == '`' {
            quote = Some(c);
            mask[i] = true;
        }
        i += 1;
    }
    (out, mask)
}

fn line_numbers(chars: &[char]) -> Vec<usize> {
    let mut line = 1;
    chars
        .iter()
        .map(|&c| {
            let current = line;
            if c == '\n' {
                line += 1;
            }
            current
        })
        .collect()
}

struct Call {
    receiver: String,
    method: String,
    args: Vec<String>,
    line: usize,
}

fn is_known(method: &str) -> bool {
    [SET_PLAIN, WRITE_OTHER, READ, DEL, EXPIRE, ORM, "keys"]
        .iter()
        .any(|list| listed(list, method))
}

fn find_calls(chars: &[char], mask: &[bool], lines: &[usize]) -> Vec<Call> {
    let mut calls = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        if c != '.' || mask[i] {
            continue;
        }
        let mut end = i + 1;
        while end < chars.len() && is_ident(chars[end]) {
            end += 1;
        }
        let method: String = chars[i + 1..end].iter().collect::<String>().to_lowercase();
        if !is_known(&method) {
            continue;
        }
        let mut open = end;
        while open < chars.len() && chars[open].is_whitespace() {
            open += 1;
        }
        if open >= chars.len() || chars[open] != '(' || mask[open] {
            continue;
        }
        let mut start = i;
        while start > 0 && is_ident(chars[start - 1]) {
            start -= 1;
        }
        calls.push(Call {
            receiver: chars[start..i].iter().collect(),
            method,
            args: parse_args(chars, mask, open),
            line: lines[i],
        });
    }
    calls
}

fn parse_args(chars: &[char], mask: &[bool], open: usize) -> Vec<String> {
    let end = (open + MAX_ARGS_CHARS).min(chars.len());
    let mut args = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    for (&c, &masked) in chars[open..end].iter().zip(&mask[open..end]) {
        if !masked {
            if matches!(c, '(' | '[' | '{') {
                depth += 1;
                if depth == 1 {
                    continue;
                }
            } else if matches!(c, ')' | ']' | '}') {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let last = current.trim();
                    if !(args.is_empty() && last.is_empty()) {
                        args.push(last.to_string());
                    }
                    return args;
                }
            } else if c == ',' && depth == 1 {
                args.push(current.trim().to_string());
                current.clear();
                continue;
            }
        }
        current.push(c);
    }
    args.push(current.trim().to_string());
    args
}

struct Parts {
    literals: Vec<String>,
    code: String,
}

/// Separates string literal text from the code of an argument.
fn split_parts(arg: &str) -> Parts {
    let chars: Vec<char> = arg.chars().collect();
    let mut parts = Parts {
        literals: Vec::new(),
        code: String::new(),
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' || c == '`' {
            i = read_literal(&chars, i, &mut parts);
        } else {
            parts.code.push(c);
            i += 1;
        }
    }
    parts
}

fn read_literal(chars: &[char], start: usize, parts: &mut Parts) -> usize {
    let quote = chars[start];
    let mut lit = String::new();
    let mut i = start + 1;
    while i < chars.len() && chars[i] != quote {
        let d = chars[i];
        let next = chars.get(i + 1).copied();
        if d == '\\' {
            if let Some(n) = next {
                lit.push(n);
            }
            i += 2;
        } else if d == '{' || (d == '$' && next == Some('{')) {
            parts.literals.push(std::mem::take(&mut lit));
            i = read_expression(chars, i + usize::from(d == '$'), parts);
        } else {
            lit.push(d);
            i += 1;
        }
    }
    parts.literals.push(lit);
    i + 1
}

fn read_expression(chars: &[char], open: usize, parts: &mut Parts) -> usize {
    let mut depth = 0usize;
    let mut i = open;
    parts.code.push(' ');
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                break;
            }
        } else {
            parts.code.push(c);
        }
    }
    i
}

fn is_cache_receiver(receiver: &str) -> bool {
    words(receiver).iter().any(|w| {
        w.contains("redis") || w.contains("cache") || listed("rdb jedis lettuce valkey", w)
    })
}

fn is_write(method: &str) -> bool {
    listed(SET_PLAIN, method) || listed(WRITE_OTHER, method)
}

fn invalidating(method: &str) -> bool {
    is_write(method) || listed(DEL, method) || listed(EXPIRE, method)
}

fn is_cache_method(method: &str) -> bool {
    invalidating(method) || listed(READ, method)
}

fn key_index(args: &[String]) -> Option<usize> {
    args.iter().position(|a| {
        let low = a.trim().to_lowercase();
        let ctx = matches!(low.as_str(), "ctx" | "context" | "c");
        !(ctx || low.starts_with("context.") || low.starts_with("ctx."))
    })
}

fn has_ttl(call: &Call, cache: &[&Call], key: usize) -> bool {
    let rest = call.args.get(key + 1..).unwrap_or_default();
    let found = words(&rest.join(" "));
    let listed_word = found.iter().any(|w| {
        listed(TTL_A, w)
            || listed(TTL_B, w)
            || listed(TTL_C, w)
            || w.contains("ttl")
            || w.starts_with("expir")
            || w.starts_with("timeout")
    });
    if listed_word {
        return true;
    }
    let numeric = call
        .args
        .iter()
        .skip(key + 2)
        .any(|a| a.trim().parse::<u64>().is_ok_and(|n| n > 0));
    if numeric {
        return true;
    }
    cache.iter().any(|c| {
        listed(EXPIRE, &c.method)
            && c.receiver == call.receiver
            && c.line >= call.line
            && c.line <= call.line + 5
    })
}

fn unnamespaced(key: &str) -> bool {
    let text = key.trim();
    let low = text.to_lowercase();
    let formatters = [
        "fmt.sprintf(",
        "string.format(",
        "format!(",
        "sprintf(",
        "format(",
    ];
    let judged = text.starts_with(['"', '\'', '`', '$', '@'])
        || formatters.iter().any(|p| low.starts_with(p));
    if !judged {
        return false;
    }
    match split_parts(text).literals.first() {
        Some(first) => first.find(':').is_none_or(|i| i == 0),
        None => false,
    }
}

fn unbounded(key: &str) -> bool {
    let parts = split_parts(key);
    words(&parts.code).iter().any(|w| listed(UNBOUNDED, w))
}

fn check_calls(cache: &[&Call], found: &mut Found) {
    for call in cache {
        let method = call.method.as_str();
        if method == "keys" {
            let star = call
                .args
                .iter()
                .any(|a| split_parts(a).literals.iter().any(|l| l.contains('*')));
            if star {
                found.insert((call.line, R06));
            }
            continue;
        }
        if !is_cache_method(method) {
            continue;
        }
        let Some(key_at) = key_index(&call.args) else {
            continue;
        };
        let key = &call.args[key_at];
        if listed(SET_PLAIN, method) && !has_ttl(call, cache, key_at) {
            found.insert((call.line, R01));
        }
        if unnamespaced(key) {
            found.insert((call.line, R02));
        }
        if unbounded(key) {
            found.insert((call.line, R03));
        }
    }
}

fn window_words(lines: &[&str], from: usize, to: usize) -> Vec<String> {
    let lo = from.max(1);
    let hi = to.min(lines.len());
    if lo > hi {
        return Vec::new();
    }
    words(&lines[lo - 1..hi].join(" "))
}

fn check_stampede(cache: &[&Call], bare: &[&str], found: &mut Found) {
    for get in cache.iter().filter(|c| listed(READ, &c.method)) {
        for set in cache.iter().filter(|c| {
            is_write(&c.method)
                && c.receiver == get.receiver
                && c.line >= get.line
                && c.line <= get.line + 12
        }) {
            let near = window_words(bare, get.line.saturating_sub(8), set.line + 8);
            let guarded = any_listed(GUARD_A, &near)
                || any_listed(GUARD_B, &near)
                || set.method.contains("nx")
                || set.args.iter().any(|a| {
                    split_parts(a)
                        .literals
                        .iter()
                        .any(|l| l.eq_ignore_ascii_case("nx"))
                });
            if !guarded {
                found.insert((get.line, R05));
            }
        }
    }
}

fn raw_keys_command(line: &str) -> bool {
    let low = line.to_lowercase();
    let quoted = ["\"keys ", "'keys ", "`keys "]
        .iter()
        .any(|p| low.contains(p));
    let named = low.contains("\"keys\"") || low.contains("'keys'");
    let star = low.contains("\"*\"") || low.contains("'*'");
    (quoted && low.contains('*')) || (named && star)
}

fn check_raw_keys(lines: &[&str], found: &mut Found) {
    for (idx, line) in lines.iter().enumerate() {
        if raw_keys_command(line) {
            found.insert((idx + 1, R06));
        }
    }
}

fn sql_tail(lines: &[&str], idx: usize, start: usize) -> String {
    let mut tail = lines[idx][start..].to_string();
    for next in lines.iter().skip(idx + 1).take(3) {
        tail.push(' ');
        tail.push_str(next);
    }
    tail.chars().take(300).collect()
}

fn sql_write_at(tail: &str) -> bool {
    let found = words(tail);
    match found.first().map(String::as_str) {
        Some("update") => found.iter().skip(1).take(4).any(|w| w == "set"),
        Some("insert") => found.get(1).is_some_and(|w| w == "into"),
        Some("delete") => found.get(1).is_some_and(|w| w == "from"),
        _ => false,
    }
}

fn check_invalidation(
    all: &[Call],
    cache: &[&Call],
    code: &[&str],
    bare: &[&str],
    found: &mut Found,
) {
    let mut writes = BTreeSet::new();
    for (idx, line) in code.iter().enumerate() {
        for (pos, ch) in line.char_indices() {
            if (ch == '"' || ch == '\'' || ch == '`') && sql_write_at(&sql_tail(code, idx, pos + 1))
            {
                writes.insert(idx + 1);
            }
        }
    }
    for call in all {
        if listed(ORM, &call.method) && !is_cache_receiver(&call.receiver) {
            writes.insert(call.line);
        }
    }
    for line in writes {
        let near = cache
            .iter()
            .any(|c| invalidating(&c.method) && c.line + 15 >= line && c.line <= line + 15);
        let around = window_words(bare, line.saturating_sub(15), line + 15);
        if !near && !any_listed(INVALIDATE, &around) {
            found.insert((line, R04));
        }
    }
}

/// Analyses one source file and returns its findings ordered by line and rule.
///
/// Comments and string literals are never mistaken for code. The analysis is
/// heuristic and line-window based; see `docs/rules.md` for the limits.
#[must_use]
pub fn scan_source(path: &str, text: &str) -> Vec<Finding> {
    let (chars, mask) = mask_source(text);
    let lines = line_numbers(&chars);
    let code: String = chars.iter().collect();
    let bare: String = chars
        .iter()
        .zip(&mask)
        .map(|(&c, &m)| if m && c != '\n' { ' ' } else { c })
        .collect();
    let code_lines: Vec<&str> = code.lines().collect();
    let bare_lines: Vec<&str> = bare.lines().collect();
    let all = find_calls(&chars, &mask, &lines);
    let cache: Vec<&Call> = all
        .iter()
        .filter(|c| is_cache_receiver(&c.receiver))
        .collect();
    let mut found = Found::new();
    check_calls(&cache, &mut found);
    check_stampede(&cache, &bare_lines, &mut found);
    check_raw_keys(&code_lines, &mut found);
    let low = code.to_lowercase();
    if low.contains("redis") || low.contains("cache") {
        check_invalidation(&all, &cache, &code_lines, &bare_lines, &mut found);
    }
    found
        .into_iter()
        .map(|(line, rule)| Finding {
            rule,
            file: path.to_string(),
            line,
            message: rule_message(rule).to_string(),
        })
        .collect()
}

fn has_extension(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| listed(EXTENSIONS, &ext.to_lowercase()))
}

fn collect(
    dir: &Path,
    depth: usize,
    files: &mut Vec<PathBuf>,
    skipped: &mut usize,
) -> std::io::Result<()> {
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            if listed(SKIP_DIRS, &name) {
                continue;
            }
            if depth + 1 > MAX_DEPTH || collect(&path, depth + 1, files, skipped).is_err() {
                *skipped += 1;
            }
        } else if kind.is_file() && has_extension(&name) {
            if files.len() >= MAX_FILES {
                *skipped += 1;
            } else {
                files.push(path);
            }
        }
    }
    Ok(())
}

fn relative(base: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(base).unwrap_or(path);
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join("/")
}

/// Scans a directory tree without following symlinks.
///
/// Hidden directories and `node_modules`, `vendor`, `target`, `dist`, `build` and `obj`
/// are skipped. At most 5000 files of at most 1 MiB are analysed and directories deeper
/// than 32 levels are skipped; everything skipped is counted in the report.
///
/// # Errors
///
/// Returns [`Error::NotADirectory`] when `dir` is not a directory and [`Error::Io`] when
/// it cannot be read.
pub fn scan_dir(dir: &Path) -> Result<Report, Error> {
    let shown = clip(&dir.display().to_string());
    let meta = fs::metadata(dir).map_err(|e| Error::Io(format!("{shown} ({})", e.kind())))?;
    if !meta.is_dir() {
        return Err(Error::NotADirectory(shown));
    }
    let mut files = Vec::new();
    let mut skipped = 0usize;
    collect(dir, 0, &mut files, &mut skipped)
        .map_err(|e| Error::Io(format!("{shown} ({})", e.kind())))?;
    files.sort();
    let mut report = Report {
        files_scanned: 0,
        files_skipped: skipped,
        findings: Vec::new(),
    };
    for path in files {
        let too_big = fs::metadata(&path).map_or(true, |m| m.len() > MAX_FILE_BYTES);
        let bytes = if too_big { None } else { fs::read(&path).ok() };
        let Some(bytes) = bytes else {
            report.files_skipped += 1;
            continue;
        };
        report.files_scanned += 1;
        let text = String::from_utf8_lossy(&bytes);
        let found = scan_source(&relative(dir, &path), &text);
        report.findings.extend(found);
    }
    report.findings.sort_by(|a, b| {
        let left = (a.file.as_str(), a.line, a.rule);
        left.cmp(&(b.file.as_str(), b.line, b.rule))
    });
    Ok(report)
}

fn json_escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out
}

fn render_json(report: &Report) -> String {
    let items: Vec<String> = report
        .findings
        .iter()
        .map(|f| {
            format!(
                "{{\"rule\":\"{}\",\"file\":\"{}\",\"line\":{},\"message\":\"{}\"}}",
                f.rule,
                json_escape(&f.file),
                f.line,
                json_escape(&f.message)
            )
        })
        .collect();
    format!(
        "{{\"tool\":\"cachereview\",\"files_scanned\":{},\"files_skipped\":{},\"findings\":[{}]}}\n",
        report.files_scanned,
        report.files_skipped,
        items.join(",")
    )
}

fn render_markdown(report: &Report) -> String {
    let mut out = String::from("# Redis cache design review\n\n");
    let _ = write!(
        out,
        "Scanned {} files ({} skipped). ",
        report.files_scanned, report.files_skipped
    );
    if report.findings.is_empty() {
        out.push_str("No findings.\n");
        return out;
    }
    let _ = writeln!(out, "{} findings.\n", report.findings.len());
    for f in &report.findings {
        let _ = writeln!(
            out,
            "- `{}:{}` **{}** {}",
            f.file, f.line, f.rule, f.message
        );
    }
    out
}

/// Renders a report in the requested format. The output is deterministic.
#[must_use]
pub fn render(report: &Report, format: Format) -> String {
    match format {
        Format::Json => render_json(report),
        Format::Markdown => render_markdown(report),
    }
}

/// Runs the command line (`args` excludes the program name) and returns what to print.
#[must_use]
pub fn run(args: &[String]) -> Outcome {
    let usage = |msg: &str| Outcome {
        code: 2,
        stdout: String::new(),
        stderr: format!("cachereview: {}\n{USAGE}", clip(msg)),
    };
    let mut it = args.iter();
    match it.next().map(String::as_str) {
        Some("scan") => {}
        Some("--help" | "-h") => {
            return Outcome {
                code: 0,
                stdout: USAGE.to_string(),
                stderr: String::new(),
            };
        }
        _ => return usage("expected the scan command"),
    }
    let mut dir: Option<&String> = None;
    let mut format = Format::Json;
    while let Some(arg) = it.next() {
        if arg == "--format" {
            let Some(value) = it.next() else {
                return usage("--format needs a value");
            };
            let Some(parsed) = Format::parse(value) else {
                return usage("unknown format (use json or md)");
            };
            format = parsed;
        } else if let Some(value) = arg.strip_prefix("--format=") {
            let Some(parsed) = Format::parse(value) else {
                return usage("unknown format (use json or md)");
            };
            format = parsed;
        } else if arg.starts_with('-') {
            return usage("unknown option");
        } else if dir.is_some() {
            return usage("only one directory is accepted");
        } else {
            dir = Some(arg);
        }
    }
    let Some(dir) = dir else {
        return usage("missing directory");
    };
    match scan_dir(Path::new(dir)) {
        Ok(report) => Outcome {
            code: i32::from(!report.findings.is_empty()),
            stdout: render(&report, format),
            stderr: String::new(),
        },
        Err(err) => usage(&err.to_string()),
    }
}
