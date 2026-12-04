---
summary: 记录 managit 仓库的长期定位、范围边界、领域术语、技术姿态、架构地图与文档权属。
read_when:
  - 首次了解 managit 目标、范围边界或核心领域术语
  - 规划跨模块架构改动或确认 CLI、模板源、Skill 与文档权属
  - 更新项目长期定位、技术栈或顶层架构地图
---

# 项目概述

> 本文件仅记录长期稳定的项目事实，保持精简，不记录短期进展或临时任务状态。

## 项目名片

- **项目名称**：`managit`（CLI 二进制 `managit`，可选短别名 `mana`；Skill 唤起词 `managit` / `mana`）
- **代码仓库**：`https://github.com/AMindFlow/managit`（GitHub Public）
- **项目类型**：`zero-dependency project governance Rust CLI and agent skill repository`
- **核心简介**：Provide a single static Rust CLI and companion agent skill combining embedded zh/en governance templates, interactive setup wizard, kickoff Roadmap planning, dimension-based SDD specs, dual-path handoff, configurable PR review & three-tier Merge Policy fallback, zero-Python `managit check` drift validation, and opt-in `managit remote setup`.

## 项目目标与价值

- 以单一零依赖 Rust 二进制 `managit` 统一承载项目初始化、人类行内交互向导、文档防漂移检查与可选远端治理配置，彻底移除 `python3` 与 Merge Queue 强依赖。
- 统一采用 GitHub Flow、两段式推送/合入门禁、立项路线图先行、维度单文件 SDD 规格、双路径跨会话交接与可配置 Review / Merge Policy 降级链路。

## 范围边界

- **范围内**：`managit` Rust CLI（`init`、`finalize`、`check`、`remote probe`/`setup`）、内置 `common`/`zh`/`en` 单源模板、`skills/managit/`、单仓 CI/CD 发布流水线、下游复合 `action.yml` 与安装脚本，以及本仓库自身治理文档。
- **范围外**：业务应用代码脚手架、第三方业务包安装、Git Hooks 自动安装；`managit init` 默认严格本地运行，不自动创建远端仓库或推送（远端操作仅通过显式确认的 `managit remote setup` 触发）。

## 领域术语

| 术语 | 定义 |
| --- | --- |
| 模板源（Template Source） | `project-template/{common,zh,en}`，唯一受版本控制的模板目录，通过 `build.rs` 在编译期嵌入 `managit` 二进制。 |
| 文档防漂移检查（Docs Check） | 由 `managit check` 执行的零依赖 frontmatter、相对链接与篇幅预算检查。 |
| 两段式门禁（Pre-push / Pre-merge） | 开发期左移至推送前的同步与本地校验，以及合并确认点的审阅闭环、临时交接清理与最新 `main` 绿灯确认。 |
| Merge Policy 三层阶梯 | 按远端能力降级的合入策略：L1 `merge-queue` → L2 `pr-update-and-merge` → L3 `local-verify-and-merge`。 |

## 技术姿态与架构地图

- **技术栈基线**：`Rust 2021 stdlib (zero external crates) + Markdown governance docs`
- **主要目录与模块边界**：
  - `Cargo.toml`、`build.rs`、`src/`：`managit` CLI 核心库与可执行文件，零第三方 crate 依赖。
  - `tests/`：仓内端到端与模块集成测试（覆盖 `check`、`init`/`finalize`、交互向导、`remote probe`/`setup`）。
  - `project-template/`：编译期嵌入的唯一模板源（受 [project-template/AGENTS.md](../../project-template/AGENTS.md) 约束）。
  - `skills/managit/` 与 `skills/mana/`：纯文本主 Skill、薄别名包装（支持 `/mana` / `$mana` 显式唤起）与输入契约（受 [skills/AGENTS.md](../../skills/AGENTS.md) 约束）。
  - `.github/workflows/`、`action.yml`、`install/`：本仓 CI、跨平台 Release CD、下游项目复合 Action 与安装脚本。
  - `docs/`：本仓库自身治理文档与规格（Dogfooding）。

## 文档权属

- 项目路线图（阶段进度表）：[项目路线图](roadmap.md)
- 项目动态基线：[当前状态](current-state.md)
- 需求入口与原始快照索引：[需求总览](../requirements/overview.md)
- 规格文档目录：[规格目录规则](../specs/AGENTS.md)
- 开发与交付流程：[SDD 流程](../workflow/sdd.md)、[GitHub Flow](../workflow/git.md)
- 代理治理规范：`docs/.agent/conventions/`
