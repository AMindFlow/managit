---
name: mana
description: Short alias for the `managit` project governance skill (`/mana` or `$mana`). Immediately delegates to `managit` for initializing governed repos, checking docs drift, and opt-in remote setup.
---

# mana (Alias for `managit`)

This skill is a thin alias for the canonical [`managit`](../managit/SKILL.md) skill so explicit `/mana` and `$mana` invocations work across Agent Skills runtimes.

## Instructions

1. Immediately load and follow [`../managit/SKILL.md`](../managit/SKILL.md) (or the registered `managit` skill) in full.
2. Do not infer, shorten, or skip any input collection, localization, verification, or safety rules defined in `managit`.
