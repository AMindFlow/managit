---
summary: 记录前端规范按需分流与 HCI 指南扩展的特性分支基线、双语模板验证与收口事项。
read_when:
  - 接手 feature/frontend-conventions 分支的前端规范与双语模板变更
  - 审阅 MG-009 或准备特性分支最终收口
---

# 跨会话交接文档

> 维护规范见 [交接与续作规范](../conventions/handoff.md)。

## 基线信息

- **当前分支**：`feature/frontend-conventions`
- **关联工作提交**：`372cbff`（前端规范按需分流）、`7d55d35`（`feat(template): expand frontend HCI and browsing experience philosophy`）。
- **关联 Issue / PR / 规格**：[MG-009](../../specs/official/managit.md#mg-009-前端规范按需加载)（本地对话确认）。
- **Checkpoint 来源**：手工提炼（无原生 compact）。
- **更新时间**：2026-12-09 10:14（UTC+8）。

## 即时接手

- **已完成进展**：三份前端规范新增画布优先、渐进呈现与经典 HCI 原则指南（均 49 行）并已提交于 `7d55d35`。MG-009 与双语初始化集成测试已同步，本地 release 二进制已更新至 `~/.local/bin/managit`。
- **已确认决策**：界面工作按需加载前端规范，中文和英文模板保持路径和语义一致。当前交付限定在本地特性分支，未推送或合并 `main`。
- **下一步直接动作**：待人工审阅后决定是否发起 PR；最终收口推送前清理本临时分支交接文件。
- **待按需读取路径**：[根 AGENTS.md](../../../AGENTS.md)、[模板 AGENTS.md](../../../project-template/common/AGENTS.md)、[前端规范](../conventions/frontend.md)与[集成测试](../../../tests/init_and_finalize_tests.rs)。
- **验证入口**：
  - `cargo fmt --all -- --check` 通过。
  - `cargo clippy --locked --all-targets -- -D warnings` 通过。
  - `cargo test --locked` 通过，13 项测试通过，含 `zh` / `en` 生成项目验证。
  - `cargo run --locked -- check --exclude project-template` 通过，检查 34 个 Markdown 文件（24 个受管文件），0 错误、0 告警。
  - 独立跨家族只读复核（`gemini-4-neon-high`，`fd4a3303`，基于 `7d55d35` 内容）：`VERDICT: PASS`（0 P0/P1），确认双语表述一致、两份中文逐字节一致、外部参考链接有效。

## 未决风险与阻塞

- 远端 PR 与合入 `main` 需人工授权后推进。
