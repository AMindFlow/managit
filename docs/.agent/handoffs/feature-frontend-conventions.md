---
summary: 记录前端规范按需分流、HCI 动作分层、Return-to-Origin 导航与感知响应哲学的特性分支基线、双语模板验证与收口事项。
read_when:
  - 接手 feature/frontend-conventions 分支的前端规范与双语模板变更
  - 审阅 MG-009 或准备特性分支最终收口
---

# 跨会话交接文档

> 维护规范见 [交接与续作规范](../conventions/handoff.md)。

## 基线信息

- **当前分支**：`feature/frontend-conventions`
- **关联工作提交**：`372cbff`（前端规范按需分流）、`7d55d35`（HCI 与浏览体验哲学扩展）、`c32dda0`（`feat(template): refine frontend HCI philosophy and return-to-origin guidance`）、`2112a24`（`feat(template): add perceived responsiveness and Doherty threshold philosophy`）。
- **关联 Issue / PR / 规格**：[MG-009](../../specs/official/managit.md#mg-009-前端规范按需加载)（本地对话确认）。
- **Checkpoint 来源**：手工提炼（无原生 compact）。
- **更新时间**：2026-12-10 13:01（UTC+8）。

## 即时接手

- **已完成进展**：三份前端规范已补充 **Perceived Responsiveness / Doherty Threshold（感知响应与异步过渡哲学）** 并保持纯跨领域 HCI 设计哲学（均 50 行，严格小于 60 行），覆盖视图切换/筛选/异步更新时立刻呈现新视角框架与清晰加载占位或状态反馈、不令旧画布僵死等待、避免单次交互因重复或冗余串行等待拖慢响应；已提交于 `2112a24`。MG-009 与双语初始化集成测试（含仓内中文与中文模板逐字节一致断言）已同步，本地 release 二进制已重新构建并安装至 `~/.local/bin/managit`（SHA256 `bc98e3b5ec72571a5dc056a44c36abde2bbe56b4941ee389f057153d4110d670`）。
- **已确认决策**：界面工作按需加载前端规范，纯后端/CLI/数据库任务不触发；中文和英文模板保持路径和语义一致，仓内中文前端规范与中文模板逐字节一致。当前交付限定在本地特性分支，未推送远端或合入 `main`。
- **下一步直接动作**：待人工审阅后决定是否发起 PR；最终收口推送前清理本临时分支交接文件。
- **待按需读取路径**：[根 AGENTS.md](../../../AGENTS.md)、[模板 AGENTS.md](../../../project-template/common/AGENTS.md)、[前端规范](../conventions/frontend.md)与[集成测试](../../../tests/init_and_finalize_tests.rs)。
- **验证入口**：
  - `cargo fmt --all -- --check` 通过。
  - `cargo clippy --locked --all-targets -- -D warnings` 通过。
  - `cargo test --locked` 通过，13 项集成测试全部通过，含 `zh` / `en` 生成项目与逐字节一致校验。
  - `cargo run --locked -- check --exclude project-template` 与 `~/.local/bin/managit check --root <repo> --exclude project-template` 通过（34 个 Markdown 文件、24 个受管文件，0 错误、0 告警）。
  - `~/.local/bin/managit`（与 `target/release/managit` SHA256 一致）`zh` / `en` 端到端 `init` + `check` 冒烟验证通过。
  - 独立跨家族只读复核（`gpt-6-astra`，`medium`，针对 `2112a24` 对应 5 文件改动）：`VERDICT: PASS`（0 P0/P1/P2），确认三份文档均 50 行、纯设计哲学无实现/部署耦合、双语语义一致、两份中文逐字节一致。

## 未决风险与阻塞

- 远端 PR 与合入 `main` 需人工授权后推进。
