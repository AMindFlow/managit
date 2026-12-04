---
summary: Defines source ownership, zh/en template parity, placeholder safety, and validation rules for the reusable generated-project template.
read_when:
  - changing files under project-template
  - adding or changing managit project-level placeholders
  - validating embedded zh/en template rendering and docs checks
---

# AGENTS.md

## Scope

This directory contains the single tracked template source embedded into the `managit` CLI binary at build time.

## Structure

- `common/`: language-independent files (root `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.gitignore`, and directory `.gitkeep` markers).
- `zh/`: built-in Chinese documentation tree under `docs/`.
- `en/`: built-in English documentation tree under `docs/`.

## Rules

- Keep `common/`, `zh/`, and `en/` strictly disjoint in relative paths, and keep the relative file sets of `zh/` and `en/` identical.
- Keep all template files generic and placeholder-based; never write `managit` repository facts, local absolute paths, credentials, or machine-specific defaults there.
- Use only the 8 project-level placeholders allowlisted in [input-contract.md](../skills/managit/references/input-contract.md).
- Preserve task-local placeholders (such as `<维度>`, `<dimension>`, `<type>`, `<short-slug>`, `<branch-or-workpack>`, `<待补充>`, `<TBD>`) for downstream project work.
- Keep `common/AGENTS.md` in English and compact; keep durable project profile, current state, and roadmap under `docs/project/`.
- After modifying templates, run `cargo test` (which renders and validates `zh`, `en`, and custom-language flows via `managit check`).
