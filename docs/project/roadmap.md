---
summary: 记录 managit 的阶段路线图、关键交付物、验收退出条件与未决规划决策。
read_when:
  - 确认 managit 当前所处里程碑阶段与退出条件
  - 规划 CLI、双语模板、Skill 或发布体系的后续演进阶段
---

# 项目路线图（Roadmap）

## 愿景与最终目标

- 长期定位、范围边界与架构权属见 [项目概述](overview.md)。
- **用户核心愿景**：沉淀一套零外部运行时依赖、人类与 AI Agent 双可用的项目治理工具 `managit`（`managit` / `mana`），覆盖立项初始化、内置 `zh`/`en` 双语模板、零 Python 文档防漂移检查、两段式门禁与三层 Merge Policy 降级，以及可选远端建仓与规则配置。

## 阶段进度表

| 阶段 | 阶段目标与关键交付物 | 验收退出条件 | 关联需求 / 规格 | 状态 |
| --- | --- | --- | --- | --- |
| Phase 1（Python 原型基线） | 建立原 `init-proj` 仓库、单源模板、`project-init` Skill 与 `check_docs.py` | 双目录文档校验、源码与打包模式初始化通过 | `PI-001` ~ `PI-007`（[superseded/project-init.md](../specs/superseded/project-init.md)） | 已完成（已演进替换） |
| Phase 2（`managit` Rust CLI 重构与去依赖） | 更名 `managit`，用零外部依赖 Rust 完整替代 Python 脚本，内置 `zh`/`en` 模板与行内交互向导，落地两段式门禁、三层 `Merge Policy`、`remote probe`/`setup`、单仓 CI/CD + `action.yml` 与 `tests/`；补充按需加载的前端 HCI 与感知响应规范 | `cargo fmt`、`cargo clippy -D warnings`、`cargo test`、`cargo run -- check --exclude project-template` 与独立审查全部通过 | `MG-001` ~ `MG-009`（[managit.md](../specs/official/managit.md)） | 已完成 |
| Phase 3（发布分发与真实项目 Dogfooding） | 在 `AMindFlow/managit` 发布跨平台 Release（已完成 `v0.1.0`，推进 `v0.2.0` 前端规范基线版），验证 `install.sh` / `install.ps1` / `action.yml` / `skills/managit` 在真实新项目端到端落地 | 至少 1 个真实新项目完成 `managit` 初始化、CI `action.yml` 运行与 Phase 0 Roadmap 设计 | `MG-008`、`MG-009`（[managit.md](../specs/official/managit.md)） | 进行中 |

## 当前聚焦阶段

- **当前阶段**：Phase 3（跨平台发布分发与真实项目 Dogfooding）
- **本阶段边界**：保持零外部 crate 依赖与默认纯本地 `init` 安全边界；后续全屏 TUI（如 `ratatui`）或 GitLab/Gitea 平台 adapter 留待 Phase 3+ 按实战需求评估。
- **阶段同步**：阶段切换同步更新 [当前状态](current-state.md) 与 [需求总览](../requirements/overview.md)。

## 未决规划决策

- `AMindFlow/managit` 远端分支保护 ruleset 与 Merge Queue 启用策略。
- 是否在 Phase 3 同步发布至 `crates.io` 或维护独立 Homebrew Tap。
