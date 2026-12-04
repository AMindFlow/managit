use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use managit::check::check_repository;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "managit_check_test_{label}_{}_{}",
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
}

#[test]
fn valid_managed_docs_links_and_exemptions_pass() {
    let dir = temp_dir("valid");
    write(
        &dir,
        "AGENTS.md",
        "# Root rules without frontmatter\nSee [Guide](docs/guide.md#intro).\n",
    );
    write(&dir, "CLAUDE.md", "Read @AGENTS.md\n");
    write(
        &dir,
        "docs/specs/official/core.md",
        "# Spec without frontmatter\n",
    );
    // Immutable raw snapshot may even contain non-UTF-8 bytes and broken links.
    let raw_path = dir.join("docs/requirements/sources/raw.md");
    fs::create_dir_all(raw_path.parent().unwrap()).unwrap();
    fs::write(
        &raw_path,
        [0xff, 0xfe, b'[', b'x', b']', b'(', b'n', b'o', b')'],
    )
    .unwrap();

    // Scoped AGENTS.md requires valid frontmatter.
    write(
        &dir,
        "sub/AGENTS.md",
        "---\nsummary: Scoped rules.\nread_when:\n  - Working inside sub/\n---\n\n# Sub\n",
    );
    write(
        &dir,
        "docs/other file.md",
        "---\nsummary: Target doc with space in name.\nread_when:\n  - Testing percent-encoded link targets\n---\n\n# Other\n",
    );
    write(
        &dir,
        "docs/guide.md",
        "---\nsummary: \"Escaped \\\"quoted\\\" summary with 中文 chars\"\nread_when:\n  - 'Checking YAML single-quoted ''item'''\n  - Testing inline code `[ignored](nope.md)` and links\n---\n\n# Guide\n\nValid [nested [bracket]](other%20file.md?q=1#sec) and <https://example.com> and [mail](mailto:a@b.c).\n\n```md\n[fenced](does-not-exist.md)\n```\n\n~~~md\n[tilde-fenced](also-missing.md)\n~~~\n",
    );
    // Ignored dependency directories should not break checks.
    write(&dir, "node_modules/pkg/README.md", "[broken](missing.md)\n");

    let res = check_repository(&dir, &[]).unwrap();
    assert!(res.passed(), "unexpected errors: {:?}", res.errors);
    assert!(
        res.warnings.is_empty(),
        "unexpected warnings: {:?}",
        res.warnings
    );
    assert_eq!(res.managed_files, 3);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn frontmatter_errors_and_limits_are_detected() {
    let dir = temp_dir("fm_errors");
    write(&dir, "docs/missing.md", "# Missing frontmatter\n");
    write(
        &dir,
        "docs/unclosed.md",
        "---\nsummary: test\nread_when:\n  - item\n",
    );
    write(
        &dir,
        "docs/bad_fields.md",
        "---\nsummary: |\n  multiline\nextra: disallowed\nread_when:\n  - one\n  - two\n  - three\n  - four\n  - five\n  - six\n---\n\n# Bad\n",
    );
    let long_summary: String = "字".repeat(161);
    let long_item: String = "x".repeat(121);
    write(
        &dir,
        "docs/long_summary.md",
        &format!(
            "---\nsummary: {long_summary}\nsummary: dup\nread_when:\n  \t- mixed-tab\n  - {long_item}\n---\n\n# Long\n"
        ),
    );
    // >20-line frontmatter and 0 read_when items.
    let blank_lines = "\n".repeat(18);
    write(
        &dir,
        "docs/over_20.md",
        &format!("---\nsummary: ok\nread_when:{blank_lines}---\n\n# Over\n"),
    );

    let res = check_repository(&dir, &[]).unwrap();
    assert!(!res.passed());
    let joined = res.errors.join("\n");
    assert!(
        joined.contains("docs/missing.md:1: missing YAML frontmatter"),
        "{joined}"
    );
    assert!(
        joined.contains("docs/unclosed.md:1: unclosed YAML frontmatter"),
        "{joined}"
    );
    assert!(
        joined.contains("disallowed frontmatter field(s): extra"),
        "{joined}"
    );
    assert!(
        joined.contains("'read_when' must have 1-5 items"),
        "{joined}"
    );
    assert!(joined.contains("exceeds 160 chars"), "{joined}");
    assert!(
        joined.contains("duplicate frontmatter field 'summary'"),
        "{joined}"
    );
    assert!(
        joined.contains("tab indentation is not allowed"),
        "{joined}"
    );
    assert!(joined.contains("exceeds 120 chars"), "{joined}");
    assert!(
        joined.contains("exceeds 20-line safe preview limit"),
        "{joined}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn broken_links_fail_and_soft_budgets_warn_only() {
    let dir = temp_dir("links_budget");
    let body_155 = "line\n".repeat(155);
    write(
        &dir,
        "docs/long_ok.md",
        &format!(
            "---\nsummary: Soft budget warning test.\nread_when:\n  - Checking soft budget\n---\n\n{body_155}"
        ),
    );
    let body_220 = "line\n".repeat(220);
    write(
        &dir,
        "docs/.agent/agent_ok.md",
        &format!(
            "---\nsummary: Agent doc under 300-line budget.\nread_when:\n  - Checking 300-line agent budget\n---\n\n{body_220}"
        ),
    );
    let body_305 = "line\n".repeat(305);
    write(
        &dir,
        "docs/.agent/agent_over.md",
        &format!(
            "---\nsummary: Agent doc over 300-line budget.\nread_when:\n  - Checking 300-line agent warning\n---\n\n{body_305}"
        ),
    );

    let res = check_repository(&dir, &[]).unwrap();
    assert!(
        res.passed(),
        "soft budget should warn only, got errors: {:?}",
        res.errors
    );
    assert_eq!(res.warnings.len(), 2, "warnings: {:?}", res.warnings);
    assert!(res
        .warnings
        .iter()
        .any(|w| w.contains("exceeds soft budget (150)")));
    assert!(res
        .warnings
        .iter()
        .any(|w| w.contains("exceeds soft budget (300)")));

    write(
        &dir,
        "docs/broken.md",
        "---\nsummary: Broken link test.\nread_when:\n  - Checking broken links\n---\n\n[missing](./nope.md) and [escape](../../../outside.md)\n",
    );

    let res2 = check_repository(&dir, &[]).unwrap();
    assert!(!res2.passed());
    let joined = res2.errors.join("\n");
    assert!(
        joined.contains("broken relative link: ./nope.md"),
        "{joined}"
    );
    assert!(
        joined.contains("relative link escapes repository root: ../../../outside.md"),
        "{joined}"
    );

    // Excluding docs/broken.md restores clean pass.
    let res3 = check_repository(&dir, &[PathBuf::from("docs/broken.md")]).unwrap();
    assert!(
        res3.passed(),
        "excluded file should not fail: {:?}",
        res3.errors
    );

    let _ = fs::remove_dir_all(&dir);
}
