//! Tests of the public API, from outside the crate.

use std::fs;
use std::path::{Path, PathBuf};

use proptest::prelude::*;

use redis_cache_design_review as cr;

fn rules(src: &str) -> Vec<&'static str> {
    cr::scan_source("t.js", src)
        .iter()
        .map(|f| f.rule)
        .collect()
}

fn none<T>(v: &[T]) -> bool {
    matches!(v, [])
}

fn has(src: &str, rule: &str) -> bool {
    rules(src).contains(&rule)
}

fn tmp(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn r01_flags_set_without_ttl() {
    assert!(has("redis.set('user:' + id, value);", "SK077-R01"));
    assert!(has("redis.set('user:1', v, 0);", "SK077-R01"));
}

#[test]
fn r01_accepts_ttl_forms() {
    assert!(!has(
        "redis.set('user:' + id, value, 'EX', 60);",
        "SK077-R01"
    ));
    assert!(!has("redis.setex('user:' + id, 60, value);", "SK077-R01"));
    assert!(!has("redis.set('user:1', v, 30);", "SK077-R01"));
    assert!(!has("rdb.Set(ctx, 'user:1', v, time.Hour);", "SK077-R01"));
    assert!(!has(
        "redis.set('user:' + id, value,\n  { EX: 60 });",
        "SK077-R01"
    ));
    let later = "redis.set('user:' + id, value);\nredis.expire('user:' + id, 60);";
    assert!(!has(later, "SK077-R01"));
}

#[test]
fn r02_flags_key_without_namespace() {
    assert!(has("redis.get('u' + id);", "SK077-R02"));
    assert!(has("redis.get(`${id}`);", "SK077-R02"));
    assert!(has("redis.get('session');", "SK077-R02"));
}

#[test]
fn r02_accepts_namespaced_and_unrelated_calls() {
    assert!(!has("redis.get('user:' + id);", "SK077-R02"));
    assert!(!has("redis.get(`user:${id}`);", "SK077-R02"));
    assert!(!has("redis.get(key);", "SK077-R02"));
    assert!(!has("redis.get(keyFor('user', id));", "SK077-R02"));
    assert!(none(&rules(
        "config.get('host'); headers.get('x'); map.get('name');"
    )));
}

#[test]
fn r03_flags_unbounded_key_parts() {
    assert!(has("redis.get('search:' + req.url);", "SK077-R03"));
    assert!(has("redis.get(`search:${query}`);", "SK077-R03"));
    assert!(has("redis.get(req.url);", "SK077-R03"));
}

#[test]
fn r03_ignores_literals_and_lookalike_words() {
    assert!(!has("redis.get('search:index');", "SK077-R03"));
    assert!(!has("redis.get('urls:count');", "SK077-R03"));
    assert!(!has("redis.get('x:' + purity);", "SK077-R03"));
    assert!(!has("redis.get('x:' + security + curl);", "SK077-R03"));
    assert!(none(&rules("config.get('x:' + url);")));
}

#[test]
fn r04_flags_database_write_without_invalidation() {
    let src = "const redis = 1;\ndb.query('UPDATE users SET name = 1');";
    assert!(has(src, "SK077-R04"));
    assert!(has(
        "const redis = 1;\ndb.query('INSERT INTO users VALUES (1)');",
        "SK077-R04"
    ));
    assert!(has(
        "const redis = 1;\ndb.query('DELETE FROM users');",
        "SK077-R04"
    ));
    assert!(has(
        "const cache = 1;\nUser.updateOne({}, {});",
        "SK077-R04"
    ));
    assert!(has(
        "const redis = 1;\ndb.query(`UPDATE users\n SET a = 1`);",
        "SK077-R04"
    ));
    let map = "const redis = 1;\ndb.query('UPDATE users SET a = 1');\nmap.set('a', 1);";
    assert!(has(map, "SK077-R04"));
}

#[test]
fn r04_accepts_invalidation_and_unrelated_text() {
    let del = "const redis = 1;\ndb.query('UPDATE users SET a = 1');\nredis.del('user:1');";
    assert!(!has(del, "SK077-R04"));
    let helper = "const redis = 1;\ndb.query('UPDATE users SET a = 1');\nevictUser(1);";
    assert!(!has(helper, "SK077-R04"));
    assert!(!has(
        "const redis = 1;\nlog.info('update failed');",
        "SK077-R04"
    ));
    assert!(!has("db.query('UPDATE users SET a = 1');", "SK077-R04"));
}

fn stampede(extra: &str) -> String {
    format!(
        "const v = redis.get('user:' + id);\nif (!v) {{\n  {extra}\n  redis.set('user:' + id, x, 'EX', 60);\n}}"
    )
}

#[test]
fn r05_flags_unguarded_get_miss_set() {
    assert!(has(&stampede("const x = compute();"), "SK077-R05"));
    assert!(has(
        &stampede("const block = 1; const clock = 2;"),
        "SK077-R05"
    ));
    assert!(has(
        &stampede("const operand = 1; const brand = 2;"),
        "SK077-R05"
    ));
}

#[test]
fn r05_accepts_guards_and_distance() {
    assert!(!has(&stampede("acquireLock(id);"), "SK077-R05"));
    assert!(!has(&stampede("const j = Math.random();"), "SK077-R05"));
    assert!(!has(&stampede("serveStale();"), "SK077-R05"));
    let nx = "const v = redis.get('user:' + id);\nredis.set('user:' + id, x, 'NX', 'EX', 60);";
    assert!(!has(nx, "SK077-R05"));
    let far = format!(
        "const v = redis.get('user:1');{}redis.set('user:1', x, 'EX', 60);",
        "\n".repeat(14)
    );
    assert!(!has(&far, "SK077-R05"));
}

#[test]
fn r06_flags_keys_patterns() {
    assert!(has("redis.keys('*');", "SK077-R06"));
    assert!(has("redis.keys('user:*');", "SK077-R06"));
    assert!(has("redis.sendCommand('KEYS *');", "SK077-R06"));
    assert!(has("cmd('KEYS').arg('*');", "SK077-R06"));
}

#[test]
fn r06_accepts_other_keys_calls() {
    assert!(!has("redis.keys('user:1');", "SK077-R06"));
    assert!(none(&rules("caches.keys();")));
}

#[test]
fn comments_and_strings_are_not_code() {
    assert!(none(&rules("// redis.keys('*')")));
    assert!(none(&rules("/* redis.keys('*')\n redis.get('u') */")));
    assert!(none(&rules("const s = \"redis.keys('*')\";")));
    assert!(none(&rules("/* unterminated redis.keys('*')")));
    assert!(!none(&rules("x = '//'; redis.keys('*');")));
}

#[test]
fn malformed_input_does_not_panic() {
    let _ = rules("redis.set(((");
    let _ = rules("redis.get(`${");
    let _ = rules("redis.get('abc\\");
    let _ = rules("redis.keys()");
    let _ = rules("redis.get(ctx)");
}

#[test]
fn findings_carry_rule_message_and_path() {
    let found = cr::scan_source("a/b.js", "redis.set('user:1', v);");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "a/b.js");
    assert_eq!(found[0].line, 1);
    assert!(found[0].message.starts_with("SET without a TTL"));
}

#[test]
fn dirty_fixture_reports_every_rule() {
    let report = cr::scan_dir(&fixture("dirty")).expect("scan");
    let got: Vec<(&str, usize, &str)> = report
        .findings
        .iter()
        .map(|f| (f.file.as_str(), f.line, f.rule))
        .collect();
    let want = vec![
        ("app.js", 4, "SK077-R01"),
        ("app.js", 4, "SK077-R02"),
        ("app.js", 5, "SK077-R06"),
        ("search.js", 3, "SK077-R03"),
        ("search.js", 3, "SK077-R05"),
        ("search.js", 6, "SK077-R03"),
        ("store.js", 4, "SK077-R04"),
    ];
    assert_eq!(got, want);
    assert_eq!(report.files_scanned, 3);
}

#[test]
fn clean_fixture_has_no_findings() {
    let report = cr::scan_dir(&fixture("clean")).expect("scan");
    assert!(none(&report.findings));
    assert_eq!(report.files_scanned, 1);
}

#[test]
fn output_is_byte_identical_across_runs() {
    let first = cr::render(
        &cr::scan_dir(&fixture("dirty")).expect("scan"),
        cr::Format::Json,
    );
    let second = cr::render(
        &cr::scan_dir(&fixture("dirty")).expect("scan"),
        cr::Format::Json,
    );
    assert_eq!(first, second);
}

#[test]
fn json_rendering_is_stable_and_escaped() {
    let empty = cr::Report {
        files_scanned: 0,
        files_skipped: 0,
        findings: Vec::new(),
    };
    let want =
        "{\"tool\":\"cachereview\",\"files_scanned\":0,\"files_skipped\":0,\"findings\":[]}\n";
    assert_eq!(cr::render(&empty, cr::Format::Json), want);
    let odd = cr::Report {
        files_scanned: 1,
        files_skipped: 0,
        findings: vec![cr::Finding {
            rule: "SK077-R01",
            file: "a\"b\\c\n\t\r\u{1}.js".to_string(),
            line: 1,
            message: "m".to_string(),
        }],
    };
    let json = cr::render(&odd, cr::Format::Json);
    assert!(json.contains("a\\\"b\\\\c\\n\\t\\r\\u0001.js"));
}

#[test]
fn markdown_rendering() {
    let empty = cr::Report {
        files_scanned: 2,
        files_skipped: 1,
        findings: Vec::new(),
    };
    let md = cr::render(&empty, cr::Format::Markdown);
    assert!(md.starts_with("# Redis cache design review"));
    assert!(md.contains("Scanned 2 files (1 skipped). No findings."));
    let report = cr::scan_dir(&fixture("dirty")).expect("scan");
    let md = cr::render(&report, cr::Format::Markdown);
    assert!(md.contains("7 findings."));
    assert!(md.contains("- `app.js:4` **SK077-R01** "));
}

#[test]
fn format_parsing() {
    assert_eq!(cr::Format::parse("json"), Some(cr::Format::Json));
    assert_eq!(cr::Format::parse("md"), Some(cr::Format::Markdown));
    assert_eq!(cr::Format::parse("xml"), None);
}

#[test]
fn scan_errors_have_stable_codes() {
    let missing = cr::scan_dir(Path::new("/definitely/missing/dir")).expect_err("missing");
    assert_eq!(missing.code(), "io_error");
    assert!(missing.to_string().starts_with("cannot read"));
    let dir = tmp("not_a_dir");
    put(&dir, "a.js", "");
    let err = cr::scan_dir(&dir.join("a.js")).expect_err("file");
    assert_eq!(err.code(), "not_a_directory");
    assert!(err.to_string().starts_with("not a directory"));
}

#[test]
fn scan_skips_dependency_and_hidden_directories() {
    let dir = tmp("skip_dirs");
    let bad = "redis.set('user:1', v);\n";
    for rel in [
        "node_modules/x.js",
        ".hidden/y.js",
        "vendor/z.js",
        "target/t.js",
    ] {
        put(&dir, rel, bad);
    }
    put(&dir, "src/a.js", bad);
    put(&dir, "notes.txt", bad);
    let report = cr::scan_dir(&dir).expect("scan");
    assert_eq!(report.files_scanned, 1);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].file, "src/a.js");
}

#[test]
fn scan_limits_are_soft() {
    let dir = tmp("limits_depth");
    let deep = format!("{}a.js", "d/".repeat(34));
    put(&dir, &deep, "redis.set('user:1', v);");
    let report = cr::scan_dir(&dir).expect("scan");
    assert!(report.files_skipped >= 1);
    assert!(none(&report.findings));

    let dir = tmp("limits_big");
    fs::write(dir.join("big.js"), vec![b'a'; 1_048_577]).expect("write");
    let report = cr::scan_dir(&dir).expect("scan");
    assert_eq!((report.files_scanned, report.files_skipped), (0, 1));

    let dir = tmp("limits_many");
    for i in 0..5001 {
        fs::write(dir.join(format!("f{i:04}.js")), "").expect("write");
    }
    let report = cr::scan_dir(&dir).expect("scan");
    assert_eq!((report.files_scanned, report.files_skipped), (5000, 1));
}

#[test]
fn invalid_utf8_is_scanned_lossily() {
    let dir = tmp("bad_utf8");
    fs::write(dir.join("a.js"), [0xff, 0xfe, b'\n']).expect("write");
    let report = cr::scan_dir(&dir).expect("scan");
    assert_eq!(report.files_scanned, 1);
}

#[test]
fn run_handles_usage_errors_and_help() {
    for bad in [
        vec![],
        vec!["scan"],
        vec!["nope"],
        vec!["scan", "d", "e"],
        vec!["scan", "d", "--format"],
        vec!["scan", "d", "--format", "xml"],
        vec!["scan", "d", "--format=xml"],
        vec!["scan", "d", "--bogus"],
        vec!["scan", "/definitely/missing/dir"],
    ] {
        let out = cr::run(&args(&bad));
        assert_eq!(out.code, 2, "args {bad:?}");
        assert_eq!(out.stdout, "");
        assert!(out.stderr.contains("usage: cachereview scan DIR"));
    }
    let help = cr::run(&args(&["--help"]));
    assert_eq!(help.code, 0);
    assert!(help.stdout.contains("--format json|md"));
}

#[test]
fn run_reports_exit_codes_and_formats() {
    let dirty = fixture("dirty");
    let dirty = dirty.to_str().expect("utf8 path");
    let json = cr::run(&args(&["scan", dirty, "--format", "json"]));
    assert_eq!(json.code, 1);
    assert!(json.stdout.starts_with("{\"tool\":\"cachereview\""));
    let md = cr::run(&args(&["scan", dirty, "--format=md"]));
    assert_eq!(md.code, 1);
    assert!(md.stdout.starts_with("# Redis cache design review"));
    let clean = fixture("clean");
    let clean = clean.to_str().expect("utf8 path");
    assert_eq!(cr::run(&args(&["scan", clean])).code, 0);
}

proptest! {
    #[test]
    fn scan_never_panics(src in "\\PC*") {
        let _ = cr::scan_source("p.js", &src);
    }

    #[test]
    fn findings_are_ordered(src in "[a-z.(),' \\n*:+]{0,200}") {
        let found = cr::scan_source("p.js", &format!("redis{src}"));
        prop_assert!(found.windows(2).all(|w| (w[0].line, w[0].rule) <= (w[1].line, w[1].rule)));
    }
}
