---
summary: Enforces production engineering principles, root-cause fixes, trust boundaries, and minimal cleanup discipline across code and UI.
read_when:
  - Writing, modifying, or refactoring production code, shared modules, or user interfaces
  - Fixing bugs or weighing emergency mitigation versus root-cause repair
  - Deciding abstraction boundaries, input validation, defensive guards, or cleanup scope
---

# Engineering Implementation Convention

## Implementation Principles

- **Match local idioms**: follow surrounding code style, naming, architecture patterns, and comment density rather than imposing foreign conventions.
- **Scale planning to impact**: briefly outline affected files and approach before multi-file or architectural edits (proceed directly when explicitly authorized and unambiguous); execute small changes directly.
- **Minimal sufficiency (YAGNI)**: choose the simplest solution satisfying current requirements; do not add speculative abstractions, configuration knobs, or extension hooks.
- **Semantic SSOT**: reuse shared modules when business semantics match and remove duplicated logic after extraction; avoid premature abstraction over incidental similarity. Never hardcode config, secrets, or local absolute paths.

## Robustness & Boundaries

- **Fix root causes**: locate and resolve underlying defects rather than hiding symptoms with default fallbacks, blind retries, artificial delays, compatibility shims, or swallowed errors. Only apply controlled stopgaps when explicitly requested by the user, noting the unresolved root cause and scope limits.
- **Fail fast at trust boundaries**: validate untrusted inputs at system boundaries (user input, network, files, external APIs); trust established internal types, schemas, and contracts. Surface invariant violations explicitly at proper failure boundaries without silently coercing invalid states or panicking unnecessarily.
- **Justify defensive logic**: add guards, fallbacks, or retries only for concrete, reachable failure paths; never weaken security checks, data integrity, or existing contracts.

## Cleanup & UI

- **In-scope cleanup only**: remove only code, files, or artifacts directly obsoleted by the current change; avoid opportunistic unrelated refactoring.
- **Restrained UI copy**: avoid verbose helper text while preserving accessibility labels, status cues, action feedback, discoverability, and authorized visual exploration.
