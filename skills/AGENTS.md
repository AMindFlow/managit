---
summary: Defines source ownership, CLI delegation, and safety boundaries for repository-managed agent skills under skills/.
read_when:
  - adding or changing files under skills/
  - updating managit skill triggers, input contracts, or CLI integration rules
---

# AGENTS.md

## Scope

This directory contains repository-managed agent skill sources: canonical `managit/` and its thin alias `mana/` (for explicit `/mana` and `$mana` invocation).

## Rules

- Keep `skills/managit/` and `skills/mana/` pure text (Skill instructions, metadata, and input contract references); never commit compiled binaries or duplicate template copies here.
- Keep `skills/mana/` strictly a thin delegation wrapper pointing to `../managit/SKILL.md` without duplicating workflow or contract prose (preserve SSOT).
- Delegate all file rendering, documentation checks, Git initialization, and optional remote setup deterministically to the `managit` Rust CLI binary (which embeds `project-template/` at build time).
- Preserve safety boundaries: never overwrite existing target paths, never install Git hooks, never infer human-owned project identity fields, and never create remotes or push without explicit user confirmation on repo slug and visibility.
- After modifying `skills/managit/`, run `cargo test` and `cargo run -- check --exclude project-template`.
