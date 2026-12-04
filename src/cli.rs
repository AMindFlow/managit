use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;

use crate::check;
use crate::init::{self, InitConfig};
use crate::remote::{self, RemoteProvider, RemoteSetupConfig, RepoVisibility};
use crate::templates::{BuiltInLang, DEFAULT_TECH_STACK};
use crate::wizard;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const TOP_HELP: &str = "\
managit — Project governance CLI (init, docs drift check, remote setup)

USAGE:
    managit                       Launch interactive setup wizard (TTY) or print help
    managit init [OPTIONS]        Initialize a governed project repository
    managit finalize [OPTIONS]    Re-verify docs/placeholders and create initial commit on main
    managit check [OPTIONS]       Validate managed Markdown frontmatter, links, and line budgets
    managit remote setup [OPTS]   Optionally create/configure remote repository & merge policy
    managit remote probe [OPTS]   Read-only probe of remote platform and Merge Queue availability
    managit --help | --version

Run `managit <subcommand> --help` for detailed options.
";

const INIT_HELP: &str = "\
managit init — Initialize a governed project repository

OPTIONS:
    -i, --interactive                   Launch inline interactive setup wizard
    --target <PATH>                     Target project directory (required in non-interactive mode)
    --project-name <NAME>               Project name (<Project Name>)
    --project-type <TYPE>               Project type (<Project Type>)
    --project-description <DESC>        Short project description (<Project Description>)
    --documentation-language <LANG>     Docs language (built-in: zh, en; others trigger localization_pending)
    --base-language <en|zh>             Base template when documentation-language is not built-in [default: en]
    --tech-stack <STACK>                Technology stack baseline (defaults to TBD; does not block initial commit)
    --tech-stack-approved               Optional metadata flag marking an explicit non-default tech stack as approved
    --user-identity <IDENTITY>          User role / collaboration preferences
    --review-method <METHOD>            Configured PR review method
    --merge-policy <POLICY>             Configured Merge Policy (default: auto fallback ladder)
    --template-source <DIR>             Override embedded templates with a local directory
    --allow-nonempty                    Merge into an existing non-empty directory without overwriting
    --no-git-init                       Skip git init
    --no-initial-commit                 Skip initial commit creation
    --skip-localization                 Do not defer commit for non-built-in languages
    --finalize-commit                   Alias for `managit finalize`
    --dry-run                           Preview actions without writing files
    -h, --help                          Print this help message
";

const FINALIZE_HELP: &str = "\
managit finalize — Re-verify placeholders & docs check, then create initial commit on main

OPTIONS:
    --target <PATH>                     Target project directory (required)
    --tech-stack <STACK>                Optional technology stack metadata
    --tech-stack-approved               Optional metadata flag marking an explicit non-default tech stack as approved
    --template-source <DIR>             Override embedded templates with a local directory
    --allow-nonempty                    Keep non-empty merge deferral semantics
    --no-git-init                       Keep git init disabled deferral semantics
    --no-initial-commit                 Keep initial commit disabled deferral semantics
    --dry-run                           Preview finalization checks without committing
    -h, --help                          Print this help message
";

const CHECK_HELP: &str = "\
managit check — Validate Markdown frontmatter, relative links, and soft line budgets

OPTIONS:
    --root <DIR>                        Repository root directory [default: current directory]
    --exclude <REL_PATH>                Relative directory or file path under --root to skip (repeatable)
    -h, --help                          Print this help message
";

const REMOTE_HELP: &str = "\
managit remote — Probe or optionally configure a remote repository

SUBCOMMANDS:
    managit remote probe [--target <DIR>]
        Read-only probe of origin URL, hosting platform, and Merge Queue availability.

    managit remote setup [OPTIONS]
        -i, --interactive               Launch interactive remote setup wizard
        --target <DIR>                  Local Git repository path [default: .]
        --provider <github|custom>      Remote provider [default: github]
        --repo <OWNER/NAME|NAME>        GitHub repository slug (github provider)
        --visibility <private|public>   GitHub visibility [default: private]
        --remote-url <URL>              Remote Git URL (custom provider)
        --push                          Push main branch after configuring origin
        --no-protection                 Skip branch protection / ruleset configuration
        --enable-merge-queue            Attempt to enable GitHub Merge Queue (falls back if unsupported)
        --write-ci-workflow             Create .github/workflows/docs-check.yml
        --dry-run                       Preview planned actions without calling remote APIs
";

pub fn run(args: &[String]) -> Result<i32, String> {
    let mut stdout = io::stdout();

    if args.is_empty() {
        if io::stdin().is_terminal() && io::stdout().is_terminal() {
            let stdin = io::stdin();
            let mut locked = stdin.lock();
            wizard::run_init_wizard(&mut locked, &mut stdout, InitConfig::default(), true)?;
            return Ok(0);
        }
        let _ = write!(stdout, "{TOP_HELP}");
        return Ok(0);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            let _ = write!(stdout, "{TOP_HELP}");
            Ok(0)
        }
        "-V" | "--version" | "version" => {
            let _ = writeln!(stdout, "managit {VERSION}");
            Ok(0)
        }
        "init" => handle_init(&args[1..], &mut stdout),
        "finalize" => handle_finalize(&args[1..], &mut stdout),
        "check" => handle_check(&args[1..], &mut stdout),
        "remote" => handle_remote(&args[1..], &mut stdout),
        other => Err(format!(
            "Unknown subcommand '{other}'. Run `managit --help` for usage."
        )),
    }
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("Option {flag} requires a value."))
}

fn handle_init(args: &[String], out: &mut impl Write) -> Result<i32, String> {
    let mut cfg = InitConfig::default();
    let mut interactive = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{INIT_HELP}");
                return Ok(0);
            }
            "-i" | "--interactive" => interactive = true,
            "--target" => {
                cfg.target =
                    init::expand_user_path(&PathBuf::from(next_val(args, &mut i, "--target")?))
            }
            "--project-name" => {
                cfg.project_name = next_val(args, &mut i, "--project-name")?.to_string()
            }
            "--project-type" => {
                cfg.project_type = next_val(args, &mut i, "--project-type")?.to_string()
            }
            "--project-description" => {
                cfg.project_description =
                    next_val(args, &mut i, "--project-description")?.to_string()
            }
            "--documentation-language" => {
                cfg.documentation_language =
                    next_val(args, &mut i, "--documentation-language")?.to_string()
            }
            "--base-language" => {
                let val = next_val(args, &mut i, "--base-language")?;
                cfg.base_language = BuiltInLang::parse_code(val).ok_or_else(|| {
                    format!("Unsupported --base-language '{val}' (expected 'en' or 'zh').")
                })?;
            }
            "--tech-stack" => {
                let val = next_val(args, &mut i, "--tech-stack")?;
                cfg.tech_stack = if val.is_empty() {
                    DEFAULT_TECH_STACK.to_string()
                } else {
                    val.to_string()
                };
            }
            "--tech-stack-approved" => cfg.tech_stack_approved = true,
            "--user-identity" => {
                cfg.user_identity = next_val(args, &mut i, "--user-identity")?.to_string()
            }
            "--review-method" => {
                cfg.review_method = next_val(args, &mut i, "--review-method")?.to_string()
            }
            "--merge-policy" => {
                cfg.merge_policy = next_val(args, &mut i, "--merge-policy")?.to_string()
            }
            "--template-source" => {
                cfg.template_source = Some(init::expand_user_path(&PathBuf::from(next_val(
                    args,
                    &mut i,
                    "--template-source",
                )?)))
            }
            "--allow-nonempty" => cfg.allow_nonempty = true,
            "--no-git-init" => cfg.git_init = false,
            "--no-initial-commit" => cfg.initial_commit = false,
            "--skip-localization" => cfg.skip_localization = true,
            "--finalize-commit" => cfg.finalize_commit = true,
            "--dry-run" => cfg.dry_run = true,
            other => return Err(format!("Unknown option for init: '{other}'")),
        }
        i += 1;
    }

    if interactive {
        let stdin = io::stdin();
        let mut locked = stdin.lock();
        wizard::run_init_wizard(&mut locked, out, cfg, true)?;
        return Ok(0);
    }

    init::execute_init(&cfg, out)?;
    Ok(0)
}

fn handle_finalize(args: &[String], out: &mut impl Write) -> Result<i32, String> {
    let mut cfg = InitConfig {
        finalize_commit: true,
        ..InitConfig::default()
    };
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{FINALIZE_HELP}");
                return Ok(0);
            }
            "--target" => {
                cfg.target =
                    init::expand_user_path(&PathBuf::from(next_val(args, &mut i, "--target")?))
            }
            "--tech-stack" => {
                let val = next_val(args, &mut i, "--tech-stack")?;
                cfg.tech_stack = if val.is_empty() {
                    DEFAULT_TECH_STACK.to_string()
                } else {
                    val.to_string()
                };
            }
            "--tech-stack-approved" => cfg.tech_stack_approved = true,
            "--template-source" => {
                cfg.template_source = Some(init::expand_user_path(&PathBuf::from(next_val(
                    args,
                    &mut i,
                    "--template-source",
                )?)))
            }
            "--allow-nonempty" => cfg.allow_nonempty = true,
            "--no-git-init" => cfg.git_init = false,
            "--no-initial-commit" => cfg.initial_commit = false,
            "--dry-run" => cfg.dry_run = true,
            other => return Err(format!("Unknown option for finalize: '{other}'")),
        }
        i += 1;
    }

    init::execute_init(&cfg, out)?;
    Ok(0)
}

fn handle_check(args: &[String], out: &mut impl Write) -> Result<i32, String> {
    let mut root = env::current_dir().map_err(|e| format!("Failed to read cwd: {e}"))?;
    let mut excludes: Vec<PathBuf> = Vec::new();
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CHECK_HELP}");
                return Ok(0);
            }
            "--root" => {
                root = init::expand_user_path(&PathBuf::from(next_val(args, &mut i, "--root")?))
            }
            "--exclude" => excludes.push(PathBuf::from(next_val(args, &mut i, "--exclude")?)),
            other => return Err(format!("Unknown option for check: '{other}'")),
        }
        i += 1;
    }

    let result = check::check_repository(&root, &excludes)?;
    let _ = writeln!(out, "{}", result.format_report());
    Ok(if result.passed() { 0 } else { 1 })
}

fn handle_remote(args: &[String], out: &mut impl Write) -> Result<i32, String> {
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help") {
        let _ = write!(out, "{REMOTE_HELP}");
        return Ok(0);
    }

    match args[0].as_str() {
        "probe" => {
            let mut target = env::current_dir().map_err(|e| format!("Failed to read cwd: {e}"))?;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "-h" | "--help" => {
                        let _ = write!(out, "{REMOTE_HELP}");
                        return Ok(0);
                    }
                    "--target" => {
                        target = init::expand_user_path(&PathBuf::from(next_val(
                            args, &mut i, "--target",
                        )?))
                    }
                    other => return Err(format!("Unknown option for remote probe: '{other}'")),
                }
                i += 1;
            }
            remote::probe_remote(&target, out)?;
            Ok(0)
        }
        "setup" => {
            let mut cfg = RemoteSetupConfig {
                target: env::current_dir().map_err(|e| format!("Failed to read cwd: {e}"))?,
                ..RemoteSetupConfig::default()
            };
            let mut interactive = false;
            let mut i = 1;

            while i < args.len() {
                match args[i].as_str() {
                    "-h" | "--help" => {
                        let _ = write!(out, "{REMOTE_HELP}");
                        return Ok(0);
                    }
                    "-i" | "--interactive" => interactive = true,
                    "--target" => {
                        cfg.target = init::expand_user_path(&PathBuf::from(next_val(
                            args, &mut i, "--target",
                        )?))
                    }
                    "--provider" => {
                        let val = next_val(args, &mut i, "--provider")?;
                        cfg.provider = match val.to_ascii_lowercase().as_str() {
                            "github" => RemoteProvider::GitHub,
                            "custom" => RemoteProvider::Custom,
                            _ => {
                                let msg = format!(
                                    "Unsupported --provider '{val}' (expected 'github' or 'custom')."
                                );
                                return Err(msg);
                            }
                        };
                    }
                    "--repo" => cfg.repo_slug = Some(next_val(args, &mut i, "--repo")?.to_string()),
                    "--visibility" => {
                        let val = next_val(args, &mut i, "--visibility")?;
                        cfg.visibility = match val.to_ascii_lowercase().as_str() {
                            "private" => RepoVisibility::Private,
                            "public" => RepoVisibility::Public,
                            _ => {
                                let msg = format!(
                                    "Unsupported --visibility '{val}' (expected 'private' or 'public')."
                                );
                                return Err(msg);
                            }
                        };
                    }
                    "--remote-url" => {
                        cfg.remote_url = Some(next_val(args, &mut i, "--remote-url")?.to_string())
                    }
                    "--push" => cfg.push = true,
                    "--no-protection" => cfg.configure_protection = false,
                    "--enable-merge-queue" => cfg.enable_merge_queue = true,
                    "--write-ci-workflow" => cfg.write_ci_workflow = true,
                    "--dry-run" => cfg.dry_run = true,
                    other => return Err(format!("Unknown option for remote setup: '{other}'")),
                }
                i += 1;
            }

            if interactive {
                let stdin = io::stdin();
                let mut locked = stdin.lock();
                wizard::run_remote_setup_wizard(&mut locked, out, cfg, true)?;
                return Ok(0);
            }

            remote::execute_remote_setup(&cfg, out)?;
            Ok(0)
        }
        other => Err(format!(
            "Unknown remote subcommand '{other}'. Expected `probe` or `setup`."
        )),
    }
}
