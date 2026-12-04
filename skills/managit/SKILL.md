---
name: managit
description: Project governance CLI & agent skill (invoke via `managit` or `mana`). Initialize governed GitHub Flow + SDD repositories with English root AGENTS.md, built-in zh/en docs (or agent-localized target language), kickoff Roadmap planning, dual-path handoff, configurable PR review and three-tier Merge Policy fallback, zero-Python `managit check` drift validation, and opt-in `managit remote setup`. Use when the user mentions `managit`, `mana`, or asks to create, scaffold, bootstrap, check docs, or configure remote governance for a project.
---

# managit

## Overview

`managit` pairs a single zero-dependency Rust CLI binary (`managit`, optional alias `mana`) with this Agent Skill to manage project governance end-to-end:

- **`managit init`**: renders the embedded single-source template (`common` + built-in `zh` or `en`), replaces allowlisted project placeholders, runs in-process `managit check`, initializes Git on `main`, and creates `chore: initialize repository` when all commit gates pass.
- **`managit finalize`**: re-verifies placeholders and `managit check` after agent localization of non-built-in languages and creates the initial commit on `main`.
- **`managit check`**: validates managed Markdown frontmatter, relative links, and soft line budgets with zero Python dependency.
- **`managit remote probe` / `managit remote setup`**: read-only capability probing (`L1 merge-queue` / `L2 pr-update-and-merge` / `L3 local-verify-and-merge`) and explicit opt-in remote repository creation + branch protection setup via authenticated `gh` CLI or custom remote URL.

Use the `managit` binary for deterministic generation, checking, and Git/remote operations; never hand-synthesize template files from scratch.

## Binary Availability Check

Before executing commands, check whether `managit` (or `mana`) is available in `PATH` (`command -v managit`).

- If available: invoke `managit` directly.
- If missing: do **not** silently download binaries without consent. Inform the user and provide the prebuilt GitHub Release installer (`curl -LsSf https://github.com/AMindFlow/managit/releases/latest/download/install.sh | sh`) or `cargo install --path .` (inside the `managit` source repo), and proceed after installation is confirmed.

## Inputs (`managit init`)

Required (human-owned; never infer without confirmation):

- `target`: filesystem path for the new project
- `project_name`: replaces `<Project Name>`
- `project_type`: replaces `<Project Type>`
- `project_description`: replaces `<Project Description>`

Optional (inferred from conversation context or sensible defaults):

- `documentation_language`: **follows the user's conversation language** automatically (`中文` / `English` use built-in templates directly; other languages such as `한국어` or `日本語` render the English base with `localization_pending`). Root `AGENTS.md` always stays English.
- `tech_stack`: defaults to `TBD - select during the first SDD cycle based on requirements.` (does **not** block the initial bootstrap commit; confirm with the user before starting feature implementation)
- `user_identity`: defaults to `Project Owner (update role & collaboration preferences as needed)`
- `review_method`: defaults to `@codex review (fallback: codex cli /review, independent subagent, or external agent)`
- `merge_policy`: defaults to `auto (Merge Queue if enabled, fallback: update-branch + verified PR merge)`

Read [references/input-contract.md](references/input-contract.md) when validation, localization, placeholder allowlist, commit gates, or `remote setup` boundaries are unclear.

## Workflow

1. Confirm the 4 required human-owned inputs (`target`, `project_name`, `project_type`, `project_description`) and any optional preferences mentioned. Automatically set `--documentation-language` to the user's conversation language unless they specify otherwise.
2. If the user provides a tech stack, pass `--tech-stack "<stack>" --tech-stack-approved`. If undecided, leave it as default `TBD` — do **not** invent a stack without approval, and proceed directly with initialization (the initial commit still completes cleanly on `main`).
3. Run `managit init` with explicit flags.
4. **Check `localization_required` in output**:
   - If `localization_required: false` (`zh` or `en` built-in): `managit init` already ran `managit check` and created the initial commit `chore: initialize repository` on `main`. Skip to step 5.
   - If `localization_required: true` (other languages, e.g., `한국어`, `日本語`):
     a. Localize every generated Markdown file under `docs/` into `<Documentation Language>` (including frontmatter `summary` and `read_when` values). **Strictly preserve**: root `AGENTS.md` in English, `CLAUDE.md`/`GEMINI.md` unchanged, YAML frontmatter keys (`summary`, `read_when`) and length/line limits, relative Markdown links, code spans/blocks, CLI commands, identifiers, and task-local placeholders.
     b. Run `managit finalize --target <target>` so `managit` re-runs placeholder and `managit check` gates and creates the initial commit `chore: initialize repository` on `main`.
5. Report initialization status, documentation language & localization status, `managit check` result, Git status, initial commit status/hash, final branch (`main`), and any deferral or failure reason.
6. **Optional remote setup (strictly opt-in)**: Only if the user explicitly asks to create/configure a remote repository, confirm target provider (`github` via `gh` or `custom` URL), repo slug, visibility (default `private`), push intent, and Merge Queue / CI options, then run `managit remote setup`.
7. **Roadmap discipline (keep template state until vision is concrete)**: Keep `docs/project/roadmap.md` in its untouched template state unless the user has already provided a sufficiently complete product vision and concrete requirements — **never auto-invent vague or speculative phases** right after initialization. Only once the user shares concrete vision and requirements, collaborate to decompose and confirm phased milestones.

## Commands

Built-in English or Chinese 1-step init:

```bash
managit init \
  --target /path/to/project \
  --project-name "Example" \
  --project-type "CLI tool" \
  --project-description "Automate local workspace diagnostics and reporting." \
  --documentation-language "中文" \
  --tech-stack "Rust 1.85 stdlib" \
  --tech-stack-approved
```

Non-built-in language init + localize + finalize:

```bash
managit init \
  --target /path/to/project \
  --project-name "Example" \
  --project-type "web service" \
  --project-description "Provide project workflow automation APIs." \
  --documentation-language "한국어" \
  --tech-stack "Go 1.24 + PostgreSQL" \
  --tech-stack-approved

# After localizing docs/**/*.md into 한국어 (keeping root AGENTS.md in English):
managit finalize \
  --target /path/to/project \
  --tech-stack "Go 1.24 + PostgreSQL" \
  --tech-stack-approved
```

Interactive human wizard, docs drift check, and optional remote probe/setup:

```bash
managit init --interactive
managit check --root /path/to/project
managit remote probe --target /path/to/project
managit remote setup --target /path/to/project --provider github --repo owner/example --visibility private --push
```

## Safety Rules

- Do not overwrite existing target files; require `--allow-nonempty` to merge into a non-empty directory.
- Always keep root `AGENTS.md` in English; localize only `docs/**/*.md` when `localization_required: true`, and always re-verify with `managit check` via `managit finalize`.
- Do not install Git hooks during initialization; follow GitHub Flow and finish on `main` (never create `dev`).
- Do not infer required human-owned fields or mark an unapproved tech stack as `--tech-stack-approved`.
- Do not commit when any commit gate fails (`localization_pending`, `docs_check_failed`, remaining placeholders, or merge mode).
- Keep `docs/project/roadmap.md` in template state until the user provides a sufficiently complete vision and requirements; never auto-generate vague phases.
- Never create remote repositories, push, or alter remote rules without explicit user authorization on repository name and visibility (default `private`); never read or store raw GitHub tokens (delegate to authenticated `gh` CLI).
