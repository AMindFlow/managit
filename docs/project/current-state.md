---
summary: 记录 managit 当前阶段基线、长期验证入口与阶段性风险，日常续作指向 handoff。
read_when:
  - 了解 managit 当前所处阶段、验证命令入口或已知风险
  - 阶段或验证入口变更后同步项目现状基线
---

# 当前状态

> 本文件采用缓更新策略，日常在途进度与最新断点请查看 [跨会话交接文档](../.agent/handoff.md)（特性分支见 `docs/.agent/handoffs/<branch-or-workpack>.md`）。

## 基线状态

- **当前阶段**：Phase 2 完成（`managit` 零依赖 Rust CLI、`common`/`zh`/`en` 嵌入式双语模板、`skills/managit/`、仓内集成测试套件、单仓 CI/CD 与 `action.yml` 均已就绪）。
- **默认分支**：`main`（已绑定公开 GitHub 远端 `AMindFlow/managit`，`https://github.com/AMindFlow/managit`）。

## 阶段焦点

- 保持 `managit` 单一零依赖 Rust 二进制、内置 `zh`/`en` 模板与 `skills/managit/` 契约的一致性。
- 本仓与内置双语模板将[前端规范](../.agent/conventions/frontend.md)独立按需加载。生成项目的前端路由由 `zh` / `en` 初始化集成测试覆盖，契约见 [MG-009](../specs/official/managit.md#mg-009-前端规范按需加载)。
- 已完成 `AMindFlow/managit` 公开仓建仓、中英双语 README 及仓内仓库地址同步；下一步推进首个 `v0.1.0` 跨平台 Release 并进行真实项目端到端验证。

## 未决决策与已知风险

- 尚未在真实 GitHub Actions Runner 上实测 `release.yml` 五平台交叉编译（含 `ubuntu-24.04-arm`）与 `action.yml` / Windows `install.ps1` 下载校验（待推送首个 `v0.1.0` tag 后验证）。
- `AMindFlow/managit` 远端分支保护 ruleset 与 Merge Queue 尚未启用（后续进入 PR 迭代时按需配置）。

## 验证入口

- Rust 格式检查：`cargo fmt --all -- --check`
- Rust 静态检查：`cargo clippy --all-targets -- -D warnings`
- 单元与端到端集成测试：`cargo test`
- 本仓库文档防漂移检查：`cargo run -- check --exclude project-template`
- 安装脚本语法检查：`sh -n install/install.sh`

## 下一步建议阅读

- 阶段进度表：[项目路线图](roadmap.md)
- 跨会话即时续作：[交接文档](../.agent/handoff.md)
- 需求与规格入口：[需求总览](../requirements/overview.md) 与 [managit.md](../specs/official/managit.md)
