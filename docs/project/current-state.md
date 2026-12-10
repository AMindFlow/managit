---
summary: 记录 managit 当前阶段基线、长期验证入口与阶段性风险，日常续作指向 handoff。
read_when:
  - 了解 managit 当前所处阶段、验证命令入口或已知风险
  - 阶段或验证入口变更后同步项目现状基线
---

# 当前状态

> 本文件采用缓更新策略，日常在途进度与最新断点请查看 [跨会话交接文档](../.agent/handoff.md)（特性分支见 `docs/.agent/handoffs/<branch-or-workpack>.md`）。

## 基线状态

- **当前阶段**：Phase 2 完成，已进入 Phase 3 发布分发阶段（`managit` 零依赖 Rust CLI、`common`/`zh`/`en` 嵌入式双语模板、`skills/managit/` 与 `skills/mana/`、仓内集成测试套件、单仓 CI/CD 与 `action.yml` 均已就绪；`v0.1.0` 已发布，`v0.2.0` 合入前端 HCI 与感知响应规范基线）。
- **默认分支**：`main`（已绑定公开 GitHub 远端 `AMindFlow/managit`，`https://github.com/AMindFlow/managit`）。

## 阶段焦点

- 保持 `managit` 单一零依赖 Rust 二进制、内置 `zh`/`en` 模板与 `skills/managit/` 契约的一致性。
- `v0.2.0` 基线完成本仓与内置 `zh`/`en` 双语模板的[前端规范](../.agent/conventions/frontend.md)独立按需加载（[MG-009](../specs/official/managit.md#mg-009-前端规范按需加载)），确立画布优先与按频次分层的空间/动作哲学、Return-to-Origin 导航连续性、创意推导的经典 HCI 法则及 Perceived Responsiveness / Doherty Threshold 感知响应与异步过渡哲学；双语生成项目路由、语义锚点及仓内中文与中文模板逐字节一致性均由集成测试覆盖。
- 持续推进 Phase 3 真实项目 Dogfooding，验证预编译 Release 安装脚本、Skill 打包分发与下游 `action.yml` 端到端链路。

## 未决决策与已知风险

- `release.yml` 五平台交叉编译（含 `ubuntu-24.04-arm` 与 `macos-15`）已在 `v0.1.0` GitHub Actions Runner 实测通过；下游仓库 `action.yml` 与 Windows `install.ps1` 的真实外部环境端到端校验仍在 Phase 3 推进中。
- `AMindFlow/managit` 远端分支保护 ruleset 与 Merge Queue 尚未启用（当前 `Merge Policy` 自动探测为 `L2 pr-update-and-merge`，后续按协作需要配置）。

## 验证入口

- Rust 格式检查：`cargo fmt --all -- --check`
- Rust 静态检查：`cargo clippy --locked --all-targets -- -D warnings`
- 单元与端到端集成测试：`cargo test --locked`
- 本仓库文档防漂移检查：`cargo run --locked -- check --exclude project-template`
- 安装脚本语法检查：`sh -n install/install.sh`

## 下一步建议阅读

- 阶段进度表：[项目路线图](roadmap.md)
- 跨会话即时续作：[交接文档](../.agent/handoff.md)
- 需求与规格入口：[需求总览](../requirements/overview.md) 与 [managit.md](../specs/official/managit.md)
