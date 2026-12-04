---
summary: Defines managit inputs, zh/en built-in templates, agent localization workflow, 8-placeholder allowlist, commit gates, and opt-in remote setup contract.
read_when:
  - collecting or validating inputs for managit init or finalize
  - changing project-level placeholders, built-in languages, or rendering behavior
  - changing bootstrap commit gates, Merge Policy defaults, or remote setup safety boundaries
---

# Input Contract

Use this reference when collecting inputs or modifying `managit`.

## Fields (`managit init`)

Required (human-owned; never infer without confirmation):

- `target`: filesystem path for the new project.
- `project_name`: replaces `<Project Name>`.
- `project_type`: replaces `<Project Type>`.
- `project_description`: replaces `<Project Description>`.

Optional (auto-inferred from conversation context or sensible defaults):

- `documentation_language`: replaces `<Documentation Language>`. Follows the user's conversation language automatically. Built-in languages (`zh` aliases and `en` aliases) render natively in one step; other languages render the English base (`--base-language en`, or `zh` if requested) with `localization_pending`. Root `AGENTS.md` always stays English.
- `tech_stack`: replaces `<Tech Stack>`. Default: `TBD - select during the first SDD cycle based on requirements.` Does **not** block creating the initial bootstrap commit; confirm with the user before starting feature implementation.
- `user_identity`: replaces `<User Identity>`. Default: `Project Owner (update role & collaboration preferences as needed)`.
- `review_method`: replaces `<Review Method>`. Default: `@codex review (fallback: codex cli /review, independent subagent, or external agent)`.
- `merge_policy`: replaces `<Merge Policy>`. Default: `auto (Merge Queue if enabled, fallback: update-branch + verified PR merge)`. Recorded in root `AGENTS.md` and `docs/workflow/git.md`.

Technology approval:

- A stack supplied directly by the user is approved (`--tech-stack-approved` optional metadata flag).
- Never invent an unconfirmed stack on the user's behalf; leave it as default `TBD` until confirmed, while still completing the initial bootstrap commit cleanly.

## Built-In Languages, Localization & `managit finalize`

- **Built-in (`zh` / `en`)**: `managit init` reports `localization_required: false` and completes rendering, in-process `managit check`, Git initialization on `main`, and conditional bootstrap commit in one step.
- **Other languages (e.g., `한국어`, `日本語`)**:
  - Human interactive CLI (`managit init -i`) guides the user to invoke the `managit` / `mana` Agent Skill (and allows opting in to generate the English base scaffold with `localization_pending`).
  - Non-interactive `managit init` renders the English base, reports `localization_required: true`, and defers commit with `initial_commit_reason: localization_pending`.
  - The agent localizes `docs/**/*.md` into `<Documentation Language>` while preserving English root `AGENTS.md`, `CLAUDE.md`/`GEMINI.md`, exact YAML frontmatter keys (`summary`, `read_when`) and limits, relative links, code spans/blocks, commands, identifiers, and task-local syntax.
  - The agent then runs `managit finalize --target <target>`, which verifies expected files, checks zero remaining project placeholders, runs `managit check`, and creates `chore: initialize repository` on `main`.

## Bootstrap Commit & Docs Check Gate

Commit creation completes automatically on `main` when all of the following pass (a `TBD` tech stack does **not** block the initial commit):

- Git initialization enabled (`--no-git-init` not passed)
- Initial commit enabled (`--no-initial-commit` not passed)
- localization completed (`localization_required: false`, `managit finalize`, or `--skip-localization`)
- standalone zero-history Git repository at `target`
- usable Git author identity (`git var GIT_AUTHOR_IDENT`)
- clean new target (no `--allow-nonempty` merge mode)
- zero remaining allowlisted project placeholders across generated paths
- passing `managit check` validation (0 errors)
- no pre-existing staged content

## Roadmap Template Discipline

- `docs/project/roadmap.md` ships with a clean placeholder template row (`<Phase N>`) rather than pre-filled assumed phases.
- Keep `docs/project/roadmap.md` in its template state until the user supplies a sufficiently complete vision and requirements; never auto-invent vague phases.

## Opt-In Remote Setup (`managit remote setup`)

- `managit init` is strictly local and never touches network or remotes.
- `managit remote setup` is strictly opt-in (default `No` at end of interactive wizard, or invoked explicitly).
- `github` provider delegates auth to existing `gh auth status` (never reads/stores tokens), defaults visibility to `private`, configures dual-track merge settings and `main` ruleset where supported, and automatically falls back from `merge-queue` to `pr-update-and-merge` if the plan/platform rejects Merge Queue.
- `custom` provider configures `origin` to `--remote-url`, pushes only if `--push` is passed, and updates `Merge Policy` to `pr-update-and-merge`.

## Placeholder Allowlist

Replace only these 8 project-level placeholders:

- `<Project Name>`
- `<Project Type>`
- `<Project Description>`
- `<Tech Stack>`
- `<Documentation Language>`
- `<User Identity>`
- `<Review Method>`
- `<Merge Policy>`

Leave all task-local, template, and syntax placeholders untouched, including:

- `<维度>`, `<稳定编号>`, `<条目名称>`, `<dimension>`, `<stable-id>`, `<item-name>`, `<Phase N>`
- `<type>`, `<short-slug>`, `<简明摘要>`, `<concise summary>`, `<short-sha>`, `<branch-name>`, `<branch-or-workpack>`
- `<待补充>`, `<术语>`, `<TBD>`, `<term>`, `<YYYY-MM-DD HH:MM>`, `<candidate>`
