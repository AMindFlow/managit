# managit

English | [简体中文](README.zh-CN.md)

Zero-dependency Rust project governance CLI (`managit`, optional alias `mana`) and companion Agent Skills (`skills/managit/` + thin alias `skills/mana/`).

`managit` initializes and validates governed GitHub Flow + SDD repositories with English root `AGENTS.md`, built-in `en` / `zh` documentation templates (plus agent-assisted localization for other languages), clean template-first `roadmap.md`, dual-path cross-session handoffs, configurable PR review & three-tier `Merge Policy` fallback, zero-Python `managit check`, and opt-in `managit remote setup`.

## Quick Install (CLI + Agent Skills)

> **Note for forks / custom releases**: Override `MANAGIT_REPO=AMindFlow/managit` when installing from a fork or custom release mirror.

### Option A: From GitHub Releases (Zero Rust / Zero Python)

Install the prebuilt static binary (`managit` + safe `mana` alias, SHA256-verified):

```bash
# macOS / Linux (installs to ~/.local/bin by default)
curl -fsSL https://github.com/AMindFlow/managit/releases/latest/download/install.sh | sh
```

```powershell
# Windows PowerShell (installs managit.exe + mana.cmd to %USERPROFILE%\.local\bin)
irm https://github.com/AMindFlow/managit/releases/latest/download/install.ps1 | iex
```

Install the Agent Skills (`managit` and `/mana` / `$mana` alias) from the same release:

```bash
# Codex / cross-agent shared path (~/.agents/skills)
mkdir -p ~/.agents/skills
curl -fsSL https://github.com/AMindFlow/managit/releases/latest/download/managit-skill.tar.gz \
  | tar -xz -C ~/.agents/skills
```

### Option B: From Source (After Cloning This Repository)

Requires Rust 1.75+ (`cargo`), zero external crates:

```bash
cargo build --release --locked
mkdir -p ~/.local/bin
install -m 0755 target/release/managit ~/.local/bin/managit
ln -sf ~/.local/bin/managit ~/.local/bin/mana

# Install canonical skill + thin alias skill
mkdir -p ~/.agents/skills
rm -rf ~/.agents/skills/managit ~/.agents/skills/mana
cp -R skills/managit ~/.agents/skills/managit
cp -R skills/mana ~/.agents/skills/mana
```

### Agent Runtime Skill Discovery Paths

- **Codex**: automatically discovers `~/.agents/skills/{managit,mana}` (no extra config).
- **Antigravity (`agy`)**: mount `~/.agents/skills` in `~/.gemini/config/skills.json` so `agy` and Codex share a single copy:
  ```json
  {
    "entries": [
      { "path": "~/.agents/skills" }
    ]
  }
  ```
- **Claude Code**: copy or install `managit` and `mana` under `~/.claude/skills/` (or `.claude/skills/` per project).

## Core Commands

```bash
# Launch inline interactive setup wizard (in a TTY)
managit
managit init --interactive

# Deterministic non-interactive initialization (built-in en / zh)
managit init \
  --target /path/to/new-project \
  --project-name "Example" \
  --project-type "CLI tool" \
  --project-description "Automate local workspace diagnostics." \
  --documentation-language "English"

# Re-verify placeholders & docs check after agent localization of non-built-in languages
managit finalize --target /path/to/new-project

# Zero-Python documentation drift check (frontmatter, relative links, soft budgets)
managit check --root .

# Read-only remote & Merge Queue capability probe (L1 / L2 / L3)
managit remote probe --target /path/to/project

# Optional opt-in remote repository creation & branch ruleset setup (delegates auth to `gh`)
managit remote setup --target /path/to/project --interactive
```

## Downstream GitHub Actions CI

Downstream repositories initialized by `managit` can run `managit check` in CI without Python using this repository's composite [action.yml](action.yml):

```yaml
name: Docs Check
on:
  pull_request:
  merge_group:
permissions:
  contents: read
jobs:
  docs-check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: AMindFlow/managit@v0
```

## Repository Structure & Canonical Docs

- `src/`, `build.rs`, `Cargo.toml`: Zero-dependency Rust CLI embedding `project-template/` at build time.
- `project-template/{common,zh,en}/`: Single tracked template source ([project-template/AGENTS.md](project-template/AGENTS.md)).
- `skills/managit/` & `skills/mana/`: Canonical Agent Skill ([SKILL.md](skills/managit/SKILL.md)), input contract ([input-contract.md](skills/managit/references/input-contract.md)), and thin alias ([skills/mana/SKILL.md](skills/mana/SKILL.md)).
- `install/`, `action.yml`, `.github/workflows/`: Cross-platform installers, downstream composite action, and CI/Release workflows.
- Governance docs: [AGENTS.md](AGENTS.md), [Overview](docs/project/overview.md), [Roadmap](docs/project/roadmap.md), [Current State](docs/project/current-state.md), and [Specification](docs/specs/official/managit.md).
