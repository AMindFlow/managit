---
summary: 记录前端规范按需分流、HCI 动作分层与 Return-to-Origin 导航哲学的特性分支基线、双语模板验证与收口事项。
read_when:
  - 接手 feature/frontend-conventions 分支的前端规范与双语模板变更
  - 审阅 MG-009 或准备特性分支最终收口
---

# 跨会话交接文档

> 维护规范见 [交接与续作规范](../conventions/handoff.md)。

## 基线信息

- **当前分支**：`feature/frontend-conventions`
- **关联工作提交**：`372cbff`（前端规范按需分流）、`7d55d35`（HCI 与浏览体验哲学扩展）、`c32dda0`（`feat(template): refine frontend HCI philosophy and return-to-origin guidance`）。
- **关联 Issue / PR / 规格**：[MG-009](../../specs/official/managit.md#mg-009-前端规范按需加载)（本地对话确认）。
- **Checkpoint 来源**：手工提炼（无原生 compact）。
- **更新时间**：2026-12-09 22:50（UTC+8）。

## 即时接手

- **已完成进展**：三份前端规范已精炼为纯 HCI 与视觉设计哲学（均 49 行），完整覆盖按真实业务频次的空间与动作分层（高频主层级、低频待触发次层级、常驻分栏边界）、Return-to-Origin 导航连续性，以及调动世界知识并参考 Apple HIG / Liquid Glass、Material 3、Refactoring UI、WCAG 2.2 与标杆产品（Stripe、Figma、Notion、Airtable、GitHub Primer）做创意推导（拒绝机械复制模板）和经典 HCI 法则；已提交于 `c32dda0`。MG-009 与双语初始化集成测试已同步，本地 release 二进制已重新构建并安装至 `~/.local/bin/managit`。
- **已确认决策**：界面工作按需加载前端规范，纯后端/CLI/数据库任务不触发；中文和英文模板保持路径和语义一致，仓内中文前端规范与中文模板逐字节一致。当前交付限定在本地特性分支，未推送远端或合入 `main`。
- **下一步直接动作**：待人工审阅后决定是否发起 PR；最终收口推送前清理本临时分支交接文件。
- **待按需读取路径**：[根 AGENTS.md](../../../AGENTS.md)、[模板 AGENTS.md](../../../project-template/common/AGENTS.md)、[前端规范](../conventions/frontend.md)与[集成测试](../../../tests/init_and_finalize_tests.rs)。
- **验证入口**：
  - `cargo fmt --all -- --check` 通过。
  - `cargo clippy --locked --all-targets -- -D warnings` 通过。
  - `cargo test --locked` 通过，13 项集成测试全部通过，含 `zh` / `en` 生成项目验证。
  - `cargo run --locked -- check --exclude project-template` 与 `~/.local/bin/managit check --root <repo> --exclude project-template` 通过（34 个 Markdown 文件、24 个受管文件，0 错误、0 告警）。
  - `~/.local/bin/managit`（与 `target/release/managit` SHA256 一致）`zh` / `en` 端到端 `init` + `check` 冒烟验证通过。
  - 独立跨家族只读复核（`gpt-6-astra`，`medium`，针对 `c32dda0` 对应 5 文件改动）：`VERDICT: PASS`（0 P0/P1/P2），确认三份文档均 49 行、双语语义一致、两份中文逐字节一致、无业务耦合。

## 未决风险与阻塞

- 远端 PR 与合入 `main` 需人工授权后推进。
