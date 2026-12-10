use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_managit")
}

fn temp_dir(label: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "managit_init_test_{label}_{}_{}",
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn run_managit(args: &[&str]) -> std::process::Output {
    Command::new(bin())
        .args(args)
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .expect("failed to run managit")
}

fn git_stdout(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run git");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn assert_frontend_convention_and_check(
    target: &Path,
    frontend_title: &str,
    hci_heading: &str,
    localized_phrases: &[&str],
) {
    let agents = fs::read_to_string(target.join("AGENTS.md")).unwrap();
    assert!(agents.lines().any(|line| line
        == "- Code, backend, or refactoring implementation: [engineering.md](docs/.agent/conventions/engineering.md)"));
    assert!(agents.lines().any(|line| line
        == "- Frontend, Web/GUI interface, or visual interaction implementation: [frontend.md](docs/.agent/conventions/frontend.md)"));
    assert!(
        agents.contains("only when user interfaces are in scope")
            || agents.contains("only when frontend, Web, or GUI user interfaces are in scope")
    );

    let frontend_path = target.join("docs/.agent/conventions/frontend.md");
    let frontend = fs::read_to_string(&frontend_path)
        .unwrap_or_else(|err| panic!("could not read {}: {err}", frontend_path.display()));
    assert!(frontend.lines().any(|line| line == frontend_title));
    assert!(
        frontend.lines().any(|line| line == hci_heading),
        "frontend.md should include the localized HCI heading {hci_heading}"
    );
    for principle in [
        "Hick",
        "Fitts",
        "Gestalt",
        "Recognition over Recall",
        "Immediate Feedback",
        "Perceived Responsiveness",
        "Doherty Threshold",
        "Return-to-Origin",
        "Apple HIG",
        "Liquid Glass",
        "Material 3",
        "Refactoring UI",
        "WCAG 2.2",
        "Stripe",
        "Figma",
        "Notion",
        "Airtable",
        "GitHub Primer",
    ] {
        assert!(
            frontend.contains(principle),
            "frontend.md should cover {principle}"
        );
    }
    for phrase in localized_phrases {
        assert!(
            frontend.contains(phrase),
            "frontend.md should cover localized concept {phrase}"
        );
    }
    assert!(
        frontend.lines().count() < 60,
        "frontend.md should stay concise (<60 lines), got {}",
        frontend.lines().count()
    );

    let engineering_path = target.join("docs/.agent/conventions/engineering.md");
    let engineering = fs::read_to_string(&engineering_path)
        .unwrap_or_else(|err| panic!("could not read {}: {err}", engineering_path.display()));
    let frontmatter = engineering.split("---").nth(1).unwrap_or("");
    assert!(!frontmatter.contains("用户界面") && !frontmatter.contains("UI"));
    assert!(engineering.contains("[frontend.md](frontend.md)"));

    let check = run_managit(&["check", "--root", target.to_str().unwrap()]);
    assert!(
        check.status.success(),
        "check failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn zh_builtin_one_step_init_commits_cleanly_on_main() {
    let target = temp_dir("zh_one_step");
    let out = run_managit(&[
        "init",
        "--target",
        target.to_str().unwrap(),
        "--project-name",
        "DemoZh",
        "--project-type",
        "CLI tool",
        "--project-description",
        "Chinese project test.",
        "--documentation-language",
        "中文",
        "--tech-stack",
        "Rust 1.85 stdlib",
        "--tech-stack-approved",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(stdout.contains("template_language: zh"), "{stdout}");
    assert!(stdout.contains("localization_required: false"), "{stdout}");
    assert!(stdout.contains("docs_check: passed"), "{stdout}");
    assert!(stdout.contains("initial_commit: created"), "{stdout}");
    assert!(stdout.contains("final_branch: main"), "{stdout}");

    assert_eq!(git_stdout(&target, &["branch", "--show-current"]), "main");
    assert_eq!(git_stdout(&target, &["rev-list", "--count", "HEAD"]), "1");
    assert_eq!(
        git_stdout(&target, &["log", "-1", "--pretty=%s"]),
        "chore: initialize repository"
    );
    assert!(!target.join("scripts/check_docs.py").exists());

    let agents = fs::read_to_string(target.join("AGENTS.md")).unwrap();
    assert!(agents.contains("DemoZh"));
    assert!(agents.contains("Merge Policy"));
    assert!(agents.contains("auto (Merge Queue if enabled"));

    let git_doc = fs::read_to_string(target.join("docs/workflow/git.md")).unwrap();
    assert!(git_doc.contains("推送前门禁"));
    assert!(git_doc.contains("合入前门禁"));
    assert!(!git_doc.contains("<Merge Policy>"));

    // Task-local placeholders must remain intact, and roadmap stays clean template without vague phases.
    let spec_tpl = fs::read_to_string(target.join("docs/templates/spec.md")).unwrap();
    assert!(spec_tpl.contains("<维度>"));
    assert!(spec_tpl.contains("<稳定编号>"));
    let roadmap = fs::read_to_string(target.join("docs/project/roadmap.md")).unwrap();
    assert!(roadmap.contains("<Phase N>"), "{roadmap}");
    assert!(!roadmap.contains("Phase 1（MVP）"), "{roadmap}");

    assert_frontend_convention_and_check(
        &target,
        "# 前端实现规范",
        "## 人机交互与浏览体验哲学",
        &[
            "高频动作",
            "低频或临时动作",
            "保留原筛选",
            "创意且契合业务",
            "感知响应与异步过渡哲学",
            "旧画布僵死等待",
            "冗余串行等待",
        ],
    );
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(
        fs::read(repo_root.join("docs/.agent/conventions/frontend.md")).unwrap(),
        fs::read(repo_root.join("project-template/zh/docs/.agent/conventions/frontend.md"))
            .unwrap(),
        "repo frontend.md must remain byte-identical to project-template/zh frontend.md"
    );

    let _ = fs::remove_dir_all(&target);
}

#[test]
fn en_builtin_one_step_init_commits_cleanly_on_main() {
    let target = temp_dir("en_one_step");
    let out = run_managit(&[
        "init",
        "--target",
        target.to_str().unwrap(),
        "--project-name",
        "DemoEn",
        "--project-type",
        "web service",
        "--project-description",
        "English built-in template test.",
        "--documentation-language",
        "English",
        "--tech-stack",
        "Go 1.24",
        "--tech-stack-approved",
        "--merge-policy",
        "pr-update-and-merge",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(stdout.contains("template_language: en"), "{stdout}");
    assert!(stdout.contains("localization_required: false"), "{stdout}");
    assert!(stdout.contains("docs_check: passed"), "{stdout}");
    assert!(stdout.contains("initial_commit: created"), "{stdout}");

    let overview = fs::read_to_string(target.join("docs/project/overview.md")).unwrap();
    assert!(overview.contains("# Project Overview"));
    assert!(overview.contains("DemoEn"));
    assert!(overview.contains("<TBD:"));

    let git_doc = fs::read_to_string(target.join("docs/workflow/git.md")).unwrap();
    assert!(git_doc.contains("Pre-push Gate"));
    assert!(git_doc.contains("pr-update-and-merge"));

    assert_frontend_convention_and_check(
        &target,
        "# Frontend Implementation Convention",
        "## HCI & Browsing Experience Philosophy",
        &[
            "high-frequency actions",
            "low-frequency or transient actions",
            "preserving its active filters",
            "creative, domain-fit",
            "new view frame",
            "previous canvas frozen",
            "redundant serial waits",
        ],
    );

    let _ = fs::remove_dir_all(&target);
}

#[test]
fn non_builtin_language_defers_and_finalize_enforces_gates() {
    let target = temp_dir("korean_flow");
    let out = run_managit(&[
        "init",
        "--target",
        target.to_str().unwrap(),
        "--project-name",
        "DemoKo",
        "--project-type",
        "API",
        "--project-description",
        "Korean localization test.",
        "--documentation-language",
        "한국어",
        "--tech-stack",
        "Rust 1.85",
        "--tech-stack-approved",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert!(stdout.contains("template_language: en"), "{stdout}");
    assert!(stdout.contains("localization_required: true"), "{stdout}");
    assert!(stdout.contains("initial_commit: deferred"), "{stdout}");
    assert!(
        stdout.contains("initial_commit_reason: localization_pending"),
        "{stdout}"
    );
    // next_step hint works verbatim with `managit finalize --target <dir>`.
    assert!(stdout.contains("managit finalize --target"), "{stdout}");

    // Introduce a broken link during localization -> finalize must fail and not commit.
    let overview_path = target.join("docs/project/overview.md");
    let orig = fs::read_to_string(&overview_path).unwrap();
    fs::write(
        &overview_path,
        format!("{orig}\nSee [broken](does-not-exist.md)\n"),
    )
    .unwrap();

    let bad_fin = run_managit(&[
        "finalize",
        "--target",
        target.to_str().unwrap(),
        "--tech-stack",
        "Rust 1.85",
        "--tech-stack-approved",
    ]);
    assert!(
        !bad_fin.status.success(),
        "finalize should fail on broken link"
    );

    // Restore valid doc and localize title, then finalize cleanly.
    fs::write(
        &overview_path,
        orig.replace("# Project Overview", "# 프로젝트 개요"),
    )
    .unwrap();
    let ok_fin = run_managit(&[
        "finalize",
        "--target",
        target.to_str().unwrap(),
        "--tech-stack",
        "Rust 1.85",
        "--tech-stack-approved",
    ]);
    let fin_out = String::from_utf8_lossy(&ok_fin.stdout);
    assert!(
        ok_fin.status.success(),
        "stdout:\n{fin_out}\nstderr:\n{}",
        String::from_utf8_lossy(&ok_fin.stderr)
    );
    assert!(fin_out.contains("docs_check: passed"), "{fin_out}");
    assert!(fin_out.contains("initial_commit: created"), "{fin_out}");
    assert_eq!(git_stdout(&target, &["rev-list", "--count", "HEAD"]), "1");

    let _ = fs::remove_dir_all(&target);
}

#[test]
fn tbd_tech_stack_still_completes_initial_commit_and_keeps_roadmap_template() {
    let target = temp_dir("tbd_stack_commits");
    let out = run_managit(&[
        "init",
        "--target",
        target.to_str().unwrap(),
        "--project-name",
        "PendingStack",
        "--project-type",
        "CLI",
        "--project-description",
        "Tech stack not yet decided.",
        "--documentation-language",
        "en",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert!(stdout.contains("docs_check: passed"), "{stdout}");
    assert!(stdout.contains("initial_commit: created"), "{stdout}");
    assert_eq!(git_stdout(&target, &["rev-list", "--count", "HEAD"]), "1");
    assert_eq!(
        git_stdout(&target, &["log", "-1", "--pretty=%s"]),
        "chore: initialize repository"
    );

    let roadmap = fs::read_to_string(target.join("docs/project/roadmap.md")).unwrap();
    assert!(roadmap.contains("<Phase N>"), "{roadmap}");
    assert!(!roadmap.contains("Phase 1 (MVP)"), "{roadmap}");

    let _ = fs::remove_dir_all(&target);
}

#[test]
fn target_safety_template_source_and_flag_gates() {
    let dry_target = temp_dir("dry_run");
    let dry = run_managit(&[
        "init",
        "--target",
        dry_target.to_str().unwrap(),
        "--project-name",
        "Dry",
        "--project-type",
        "CLI",
        "--project-description",
        "Preview only.",
        "--documentation-language",
        "en",
        "--dry-run",
    ]);
    let dry_out = String::from_utf8_lossy(&dry.stdout);
    assert!(dry.status.success(), "{dry_out}");
    assert!(dry_out.contains("dry_run: true"), "{dry_out}");
    assert!(dry_out.contains("initialization: preview"), "{dry_out}");
    assert!(!dry_target.exists(), "dry-run must not create target dir");

    // Approving default stack must fail.
    let bad_stack = run_managit(&[
        "init",
        "--target",
        dry_target.to_str().unwrap(),
        "--project-name",
        "Dry",
        "--project-type",
        "CLI",
        "--project-description",
        "Bad stack approval.",
        "--documentation-language",
        "en",
        "--tech-stack-approved",
    ]);
    assert!(!bad_stack.status.success());

    // Target inside --template-source must be rejected even when target does not exist yet.
    let manifest_tpl = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("project-template");
    let inside_tpl = manifest_tpl.join("nested_not_created_yet");
    let inside_err = run_managit(&[
        "init",
        "--target",
        inside_tpl.to_str().unwrap(),
        "--template-source",
        manifest_tpl.to_str().unwrap(),
        "--project-name",
        "BadTarget",
        "--project-type",
        "CLI",
        "--project-description",
        "Should fail.",
        "--documentation-language",
        "en",
    ]);
    assert!(!inside_err.status.success());

    // External --template-source + --no-git-init works cleanly and defers commit.
    let ext_target = temp_dir("ext_tpl");
    let ext = run_managit(&[
        "init",
        "--target",
        ext_target.to_str().unwrap(),
        "--template-source",
        manifest_tpl.to_str().unwrap(),
        "--project-name",
        "ExtTpl",
        "--project-type",
        "CLI",
        "--project-description",
        "External template source test.",
        "--documentation-language",
        "zh",
        "--tech-stack",
        "Rust",
        "--tech-stack-approved",
        "--no-git-init",
    ]);
    let ext_out = String::from_utf8_lossy(&ext.stdout);
    assert!(ext.status.success(), "{ext_out}");
    assert!(ext_out.contains("git: skipped"), "{ext_out}");
    assert!(
        ext_out.contains("initial_commit_reason: git_initialization_disabled"),
        "{ext_out}"
    );
    assert!(!ext_target.join(".git").exists());

    // Non-empty target refused without --allow-nonempty, merges cleanly with it.
    let merge_target = temp_dir("nonempty");
    fs::create_dir_all(&merge_target).unwrap();
    fs::write(merge_target.join("README.md"), "# Preexisting\n").unwrap();

    let refused = run_managit(&[
        "init",
        "--target",
        merge_target.to_str().unwrap(),
        "--project-name",
        "MergeApp",
        "--project-type",
        "CLI",
        "--project-description",
        "Merge into existing dir.",
        "--documentation-language",
        "en",
    ]);
    assert!(!refused.status.success());

    let merged = run_managit(&[
        "init",
        "--target",
        merge_target.to_str().unwrap(),
        "--project-name",
        "MergeApp",
        "--project-type",
        "CLI",
        "--project-description",
        "Merge into existing dir.",
        "--documentation-language",
        "en",
        "--allow-nonempty",
    ]);
    let merged_out = String::from_utf8_lossy(&merged.stdout);
    assert!(merged.status.success(), "{merged_out}");
    assert!(
        merged_out.contains("initial_commit: deferred"),
        "{merged_out}"
    );
    assert!(
        merged_out.contains("initial_commit_reason: nonempty_merge_mode"),
        "{merged_out}"
    );
    assert_eq!(
        fs::read_to_string(merge_target.join("README.md")).unwrap(),
        "# Preexisting\n"
    );

    // Repeating on same dir must refuse overwrite of colliding template paths.
    let overwrite = run_managit(&[
        "init",
        "--target",
        merge_target.to_str().unwrap(),
        "--project-name",
        "MergeApp",
        "--project-type",
        "CLI",
        "--project-description",
        "Refuse overwrite.",
        "--documentation-language",
        "en",
        "--allow-nonempty",
    ]);
    assert!(!overwrite.status.success());

    let _ = fs::remove_dir_all(&ext_target);
    let _ = fs::remove_dir_all(&merge_target);
}
