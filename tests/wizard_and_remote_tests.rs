use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use managit::init::InitConfig;
use managit::wizard;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_managit")
}

fn temp_dir(label: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "managit_remote_wizard_test_{label}_{}_{}",
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn init_sample_repo(target: &Path, lang: &str) {
    let out = Command::new(bin())
        .args([
            "init",
            "--target",
            target.to_str().unwrap(),
            "--project-name",
            "RemoteDemo",
            "--project-type",
            "CLI",
            "--project-description",
            "Remote setup integration test.",
            "--documentation-language",
            lang,
            "--tech-stack",
            "Rust stdlib",
            "--tech-stack-approved",
        ])
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .expect("failed to init sample repo");
    assert!(
        out.status.success(),
        "init failed: {}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
fn write_mock_gh(dir: &Path, name: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let script = dir.join(name);
    fs::write(&script, format!("#!/bin/sh\n{body}\n")).unwrap();
    let mut perms = fs::metadata(&script).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&script, perms).unwrap();
    script
}

#[test]
fn inline_wizard_guides_other_language_to_agent_skill_and_cancels_cleanly() {
    let target = temp_dir("wizard_other_lang");
    let input = format!("{}\nMyApp\nCLI tool\nTest wizard\n3\nn\n", target.display());
    let mut reader = Cursor::new(input.as_bytes());
    let mut out = Vec::new();
    wizard::run_init_wizard(&mut reader, &mut out, InitConfig::default(), false).unwrap();
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("managit` / `mana` Agent Skill"), "{text}");
    assert!(text.contains("Cancelled"), "{text}");
    assert!(!target.exists());
}

#[test]
fn inline_wizard_initializes_en_project_and_skips_remote_by_default() {
    let target = temp_dir("wizard_en");
    let input = format!(
        "{}\nWizardApp\nCLI tool\nInteractive setup test.\n1\nRust 1.85\nOwner\n1\n1\ny\nn\n",
        target.display()
    );
    let mut child = Command::new(bin())
        .args(["init", "--interactive"])
        .env("NO_COLOR", "1")
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let res = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&res.stdout);
    let stderr = String::from_utf8_lossy(&res.stderr);
    assert!(res.status.success(), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(stdout.contains("initial_commit: created"), "{stdout}");
    assert!(
        !stdout.contains("\x1b["),
        "NO_COLOR should disable ANSI escapes"
    );
    assert!(target.join("docs/project/overview.md").is_file());

    let _ = fs::remove_dir_all(&target);
}

#[test]
fn remote_setup_custom_provider_pushes_to_bare_remote_and_syncs_all_docs() {
    let base = temp_dir("custom_remote");
    let repo = base.join("app");
    let bare = base.join("origin.git");
    fs::create_dir_all(&bare).unwrap();
    assert!(Command::new("git")
        .args(["init", "--bare"])
        .current_dir(&bare)
        .status()
        .unwrap()
        .success());

    init_sample_repo(&repo, "zh");

    // Probe before remote exists -> L3.
    let probe_before = Command::new(bin())
        .args(["remote", "probe", "--target", repo.to_str().unwrap()])
        .output()
        .unwrap();
    let probe_before_out = String::from_utf8_lossy(&probe_before.stdout);
    assert!(probe_before.status.success());
    assert!(
        probe_before_out.contains("recommended_merge_tier: L3"),
        "{probe_before_out}"
    );

    // Setup custom remote and push.
    let setup = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo.to_str().unwrap(),
            "--provider",
            "custom",
            "--remote-url",
            bare.to_str().unwrap(),
            "--push",
        ])
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .unwrap();
    let setup_out = String::from_utf8_lossy(&setup.stdout);
    assert!(
        setup.status.success(),
        "stdout:\n{setup_out}\nstderr:\n{}",
        String::from_utf8_lossy(&setup.stderr)
    );
    assert!(setup_out.contains("push: completed"), "{setup_out}");
    assert!(
        setup_out.contains("effective_merge_policy: pr-update-and-merge"),
        "{setup_out}"
    );
    assert!(setup_out.contains("governance_commit:"), "{setup_out}");

    let agents = fs::read_to_string(repo.join("AGENTS.md")).unwrap();
    assert!(agents.contains("- **Merge Policy**: `pr-update-and-merge`"));
    let git_doc = fs::read_to_string(repo.join("docs/workflow/git.md")).unwrap();
    assert!(git_doc.contains("- **当前项目合入策略**：`pr-update-and-merge`"));
    let handoff = fs::read_to_string(repo.join("docs/.agent/handoff.md")).unwrap();
    assert!(handoff.contains("`pr-update-and-merge`"), "{handoff}");

    // Resulting repo still passes `managit check`.
    let chk = Command::new(bin())
        .args(["check", "--root", repo.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(chk.status.success());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn remote_setup_validates_slug_and_unborn_push_before_side_effects() {
    let base = temp_dir("remote_guards");
    let repo = base.join("unborn");
    let init_res = Command::new(bin())
        .args([
            "init",
            "--target",
            repo.to_str().unwrap(),
            "--project-name",
            "Unborn",
            "--project-type",
            "CLI",
            "--project-description",
            "Deferred commit repo.",
            "--documentation-language",
            "en",
            "--no-initial-commit",
        ])
        .output()
        .unwrap();
    assert!(init_res.status.success());

    // Push on unborn repo must fail BEFORE mutating origin!
    let bare = base.join("never.git");
    let unborn_push = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo.to_str().unwrap(),
            "--provider",
            "custom",
            "--remote-url",
            bare.to_str().unwrap(),
            "--push",
        ])
        .output()
        .unwrap();
    assert!(!unborn_push.status.success());
    let origin_check = Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(&repo)
        .output()
        .unwrap();
    assert!(
        !origin_check.status.success(),
        "origin must not be mutated when unborn --push fails"
    );

    // Malicious / invalid GitHub slugs must be rejected cleanly.
    for bad_slug in ["--public", "acme/../evil", "acme/repo?x=1", "a/b/c"] {
        let res = Command::new(bin())
            .args([
                "remote",
                "setup",
                "--target",
                repo.to_str().unwrap(),
                "--provider",
                "github",
                "--repo",
                bad_slug,
                "--dry-run",
            ])
            .output()
            .unwrap();
        assert!(
            !res.status.success(),
            "slug '{bad_slug}' should be rejected"
        );
    }

    // Dry-run with valid slug succeeds without calling gh.
    let dry = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo.to_str().unwrap(),
            "--provider",
            "github",
            "--repo",
            "acme/good-repo",
            "--dry-run",
        ])
        .output()
        .unwrap();
    assert!(dry.status.success());
    assert!(String::from_utf8_lossy(&dry.stdout).contains("remote_setup: preview"));

    let _ = fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn remote_setup_github_enables_mq_orders_commit_before_ruleset_and_falls_back_cleanly() {
    let base = temp_dir("github_mock");
    fs::create_dir_all(&base).unwrap();

    // Case 1: Mock gh succeeds with Merge Queue enabled and verifies docs-check.yml is committed BEFORE ruleset POST.
    let repo_mq = base.join("repo_mq");
    init_sample_repo(&repo_mq, "en");
    let order_log = base.join("order.log");
    let mock_gh_ok = write_mock_gh(
        &base,
        "mock_gh_ok.sh",
        &format!(
            r#"
if [ "$1" = "auth" ] && [ "$2" = "status" ]; then exit 0; fi
if [ "$1" = "repo" ] && [ "$2" = "create" ]; then
  git remote add origin "https://github.com/$3.git"
  echo "repo_create" >> "{0}"
  exit 0
fi
if [ "$1" = "api" ] && [ "$2" = "graphql" ]; then
  echo "true"
  exit 0
fi
if [ "$1" = "api" ] && [ "$2" = "-X" ] && [ "$3" = "POST" ]; then
  body="$(cat)"
  case "$body" in
    *merge_queue*) ;;
    *) echo "missing merge_queue rule" >&2; exit 1 ;;
  esac
  # Ensure docs-check.yml is already committed in HEAD before ruleset locks main!
  git show HEAD:.github/workflows/docs-check.yml >/dev/null 2>&1 || {{ echo "workflow not committed before ruleset" >&2; exit 1; }}
  echo "ruleset_post" >> "{0}"
  exit 0
fi
if [ "$1" = "api" ]; then exit 0; fi
exit 1
"#,
            order_log.display()
        ),
    );

    let out_mq = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo_mq.to_str().unwrap(),
            "--provider",
            "github",
            "--repo",
            "acme/demo",
            "--visibility",
            "public",
            "--enable-merge-queue",
        ])
        .env("MANAGIT_GH_BIN", &mock_gh_ok)
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .unwrap();
    let stdout_mq = String::from_utf8_lossy(&out_mq.stdout);
    assert!(
        out_mq.status.success(),
        "stdout:\n{stdout_mq}\nstderr:\n{}",
        String::from_utf8_lossy(&out_mq.stderr)
    );
    assert!(stdout_mq.contains("merge_queue: enabled"), "{stdout_mq}");
    assert!(
        stdout_mq.contains("effective_merge_policy: merge-queue"),
        "{stdout_mq}"
    );
    let wf = fs::read_to_string(repo_mq.join(".github/workflows/docs-check.yml")).unwrap();
    assert!(wf.contains("merge_group:"), "{wf}");
    assert!(wf.contains("uses: AMindFlow/managit@v0"), "{wf}");

    // Probe detects L1 when mock gh returns true.
    let probe_l1 = Command::new(bin())
        .args(["remote", "probe", "--target", repo_mq.to_str().unwrap()])
        .env("MANAGIT_GH_BIN", &mock_gh_ok)
        .output()
        .unwrap();
    let probe_l1_out = String::from_utf8_lossy(&probe_l1.stdout);
    assert!(
        probe_l1_out.contains("merge_queue_enabled: true"),
        "{probe_l1_out}"
    );
    assert!(
        probe_l1_out.contains("recommended_merge_tier: L1"),
        "{probe_l1_out}"
    );

    // Probe reports unknown + warning (not false) on GraphQL API failure.
    let mock_gh_err = write_mock_gh(
        &base,
        "mock_gh_err.sh",
        r#"
if [ "$1" = "auth" ] && [ "$2" = "status" ]; then exit 0; fi
echo "HTTP 502 Bad Gateway" >&2
exit 1
"#,
    );
    let probe_err = Command::new(bin())
        .args(["remote", "probe", "--target", repo_mq.to_str().unwrap()])
        .env("MANAGIT_GH_BIN", &mock_gh_err)
        .output()
        .unwrap();
    let probe_err_out = String::from_utf8_lossy(&probe_err.stdout);
    assert!(
        probe_err_out.contains("merge_queue_enabled: unknown"),
        "{probe_err_out}"
    );
    assert!(probe_err_out.contains("probe_warning:"), "{probe_err_out}");

    // Case 2: Mock gh rejects merge_queue rule with HTTP 422 plan error -> falls back to L2 cleanly.
    let repo_fb = base.join("repo_fb");
    init_sample_repo(&repo_fb, "en");
    let mock_gh_fb = write_mock_gh(
        &base,
        "mock_gh_fb.sh",
        r#"
if [ "$1" = "auth" ] && [ "$2" = "status" ]; then exit 0; fi
if [ "$1" = "repo" ] && [ "$2" = "create" ]; then
  git remote add origin "https://github.com/$3.git"
  exit 0
fi
if [ "$1" = "api" ] && [ "$2" = "-X" ] && [ "$3" = "POST" ]; then
  body="$(cat)"
  case "$body" in
    *merge_queue*) echo "HTTP 422: Merge queue requires higher plan" >&2; exit 1 ;;
    *) exit 0 ;;
  esac
fi
if [ "$1" = "api" ]; then exit 0; fi
exit 1
"#,
    );

    let out_fb = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo_fb.to_str().unwrap(),
            "--provider",
            "github",
            "--repo",
            "acme/private-demo",
            "--visibility",
            "private",
            "--enable-merge-queue",
        ])
        .env("MANAGIT_GH_BIN", &mock_gh_fb)
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .unwrap();
    let stdout_fb = String::from_utf8_lossy(&out_fb.stdout);
    assert!(out_fb.status.success(), "{stdout_fb}");
    assert!(
        stdout_fb.contains("merge_queue: unavailable_fallback"),
        "{stdout_fb}"
    );
    assert!(
        stdout_fb.contains("effective_merge_policy: pr-update-and-merge"),
        "{stdout_fb}"
    );

    let agents_fb = fs::read_to_string(repo_fb.join("AGENTS.md")).unwrap();
    assert!(agents_fb.contains("- **Merge Policy**: `pr-update-and-merge`"));
    let handoff_fb = fs::read_to_string(repo_fb.join("docs/.agent/handoff.md")).unwrap();
    assert!(handoff_fb.contains("`pr-update-and-merge`"), "{handoff_fb}");

    // Case 3: Unexpected 500 server error on ruleset POST surfaces as Err (not swallowed).
    let repo_500 = base.join("repo_500");
    init_sample_repo(&repo_500, "en");
    let mock_gh_500 = write_mock_gh(
        &base,
        "mock_gh_500.sh",
        r#"
if [ "$1" = "auth" ] && [ "$2" = "status" ]; then exit 0; fi
if [ "$1" = "repo" ] && [ "$2" = "create" ]; then
  git remote add origin "https://github.com/$3.git"
  exit 0
fi
if [ "$1" = "api" ] && [ "$2" = "-X" ] && [ "$3" = "POST" ]; then
  cat >/dev/null
  echo "HTTP 500 Internal Server Error" >&2
  exit 1
fi
if [ "$1" = "api" ]; then exit 0; fi
exit 1
"#,
    );
    let out_500 = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo_500.to_str().unwrap(),
            "--provider",
            "github",
            "--repo",
            "acme/err500",
        ])
        .env("MANAGIT_GH_BIN", &mock_gh_500)
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .unwrap();
    assert!(
        !out_500.status.success(),
        "unexpected 500 error must not be swallowed"
    );
    assert!(
        String::from_utf8_lossy(&out_500.stderr).contains("500"),
        "{}",
        String::from_utf8_lossy(&out_500.stderr)
    );

    // Case 4: Unauthenticated gh fails fast cleanly.
    let mock_gh_unauth = write_mock_gh(&base, "mock_gh_unauth.sh", "exit 1");
    let out_unauth = Command::new(bin())
        .args([
            "remote",
            "setup",
            "--target",
            repo_fb.to_str().unwrap(),
            "--provider",
            "github",
            "--repo",
            "acme/unauth",
        ])
        .env("MANAGIT_GH_BIN", &mock_gh_unauth)
        .output()
        .unwrap();
    assert!(!out_unauth.status.success());
    let err_unauth = String::from_utf8_lossy(&out_unauth.stderr);
    assert!(err_unauth.contains("gh auth login"), "{err_unauth}");

    let _ = fs::remove_dir_all(&base);
}
