---
summary: 汇总 managit 仓库需求登记、规格映射及不可变原始需求快照索引。
read_when:
  - 新增、梳理或追溯 managit 需求与对应规格条目
  - 检索 docs/requirements/sources/ 下的原始需求材料
---

# 需求总览

> 具体规格要求与验收条件以 `docs/specs/` 下对应维度文档为准，阶段规划见 [项目路线图](../project/roadmap.md)，流程见 [SDD 流程](../workflow/sdd.md)。

## 需求登记表

| 需求 / 规格编号 | 概要 | 所属阶段 | 状态 | GitHub Issue | 关联规格 | 原始快照 |
| --- | --- | --- | --- | --- | --- | --- |
| `PI-001` ~ `PI-007` | 原 `init-proj` Python 3 脚本与 `project-init` Skill 基线 | Phase 1 | 已替换 | 本地对话确认 | [superseded/project-init.md](../specs/superseded/project-init.md) | — |
| `MG-001` | 零外部依赖 Rust CLI（`managit`）与编译期单源 `common`/`zh`/`en` 模板嵌入 | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-002` | `managit init` 与 `managit finalize` GitHub Flow 条件首次提交与安全门禁 | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-003` | 内置 `zh`/`en` 一步初始化、其他语言 Skill 引导与 `localization_pending` 闭环 | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-004` | 行内交互式初始化向导（人类自助 CLI + 末尾默认关闭的可选远端衔接） | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-005` | 零 Python 内置文档防漂移检查（`managit check`）与下游复合 `action.yml` | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-006` | 两段式推送/合入门禁与三层可配置 `Merge Policy` 自动降级阶梯 | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-007` | 显式 opt-in 远端探测（`remote probe`）与远端建仓/规则配置（`remote setup`） | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-008` | `skills/managit/`（`managit` / `mana` 唤起）与单仓跨平台 Release CD / 安装脚本 | Phase 2 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md) | — |
| `MG-009` | 本仓与内置双语模板的前端规范按需路由 | Phase 2 基线补充 | 已生效 | 本地对话确认 | [managit.md](../specs/official/managit.md#mg-009-前端规范按需加载) | — |

## 原始需求快照索引（`sources/`）

`docs/requirements/sources/` 用于保存不可变原始需求材料，默认不整目录读取，仅在任务命中下方索引条目时按需查阅。

| 文件 | 来源与日期 | 适用范围 | 备注 |
| --- | --- | --- | --- |
| 暂无 | — | — | 保持原字节只读，不直接修改 |
