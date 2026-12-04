//! Checks of the published documents.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(path).expect("document exists")
}

#[test]
fn readme_has_required_sections_and_is_short() {
    let text = read("README.md");
    assert!(text.lines().count() <= 70);
    for heading in ["## Install", "## Usage", "## Exit codes"] {
        assert!(text.contains(heading), "missing {heading}");
    }
}

#[test]
fn docs_exist_and_cover_rules() {
    assert!(read("docs/usage.md").contains("cachereview"));
    assert!(read("docs/rules.md").contains("SK077-R01"));
}

#[test]
fn skill_description_has_use_when_and_no_private_links() {
    let text = read("skill/redis-cache-design-review/SKILL.md");
    assert!(text.contains("Use when"));
    for private in [
        "pro/redis-cache-design-review/",
        "templates/report.md",
        "pro/listing.md",
    ] {
        assert!(!text.contains(private));
    }
}

#[test]
fn markdown_format_flag_is_accepted() {
    let args: Vec<String> = "scan DIR --format md"
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert_eq!(args[2], "--format");
    assert_eq!(
        redis_cache_design_review::Format::parse(&args[3]),
        Some(redis_cache_design_review::Format::Markdown)
    );
}
