---
summary: 记录前端规范按需分流的特性分支基线、双语模板验证与收口事项。
read_when:
  - 接手 feature/frontend-conventions 分支的前端规范与双语模板变更
  - 审阅 MG-009 或准备特性分支最终收口
---

# 跨会话交接文档

> 维护规范见 [交接与续作规范](../conventions/handoff.md)。

## 基线信息

- **当前分支**：`feature/frontend-conventions`
- **关联工作提交**：`372cbff`（`feat(template): split frontend conventions for progressive disclosure`，基于 `107f104`）。
- **关联 Issue / PR / 规格**：[MG-009](../../specs/official/managit.md#mg-009-前端规范按需加载)（本地对话确认）。
- **Checkpoint 来源**：手工提炼（无原生 compact）。
- **更新时间**：2026-12-08 22:31（UTC+8）。

## 即时接手

- **已完成进展**：本仓和内置双语模板已拆分工程与前端规范并提交于 `372cbff`；双语初始化集成测试覆盖本地化文件、独立路由、<60 行预算、工程规范去 UI 触发及显式文档检查。已回退无关 `docs/templates/handoff.md` 改动。
- **已确认决策**：界面工作按需加载前端规范。中文和英文模板相对路径保持一致。当前交付限定在本地特性分支。
- **下一步直接动作**：按需推送 `feature/frontend-conventions` 发起 PR，并在最终收口推送前删除本临时分支交接文件。
- **待按需读取路径**：[根 AGENTS.md](../../../AGENTS.md)、[模板 AGENTS.md](../../../project-template/common/AGENTS.md)、[前端规范](../conventions/frontend.md)与[集成测试](../../../tests/init_and_finalize_tests.rs)。
- **验证入口**：
  - `cargo fmt --all -- --check` 通过。
  - `cargo clippy --locked --all-targets -- -D warnings` 通过。
  - `cargo test --locked` 通过，13 项测试通过，含 `zh` / `en` 生成项目验证。
  - `cargo run --locked -- check --exclude project-template` 通过，检查 34 个 Markdown 文件（24 个受管文件），0 错误、0 告警。

## 未决风险与阻塞

- `MG-009` 尚未推送远端 PR 或合入 `main`（需人工授权后推进远端）。
