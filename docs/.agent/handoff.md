---
summary: 保存 managit 仓库当前活跃任务的跨会话交接基线、即时接手 checkpoint 与未决风险。
read_when:
  - 新会话接手 managit 仓库的远端建仓、发版或迭代任务
  - 准备 git push 前更新跨会话交接 checkpoint
---

# 跨会话交接文档

> 维护规范见 [交接与续作规范](conventions/handoff.md)，新建分支交接文档可复制 [交接模板](../templates/handoff.md)。

## 基线信息

- **当前分支**：`main`
- **关联工作提交**：`235b7d3`（`docs: add root README and finalize docs for managit rename`；前置提交 `6b9b40c`、`cf05183`）
- **关联 Issue / PR / 规格**：[managit.md](../specs/official/managit.md)（`MG-001` ~ `MG-008`；原 `PI-001` ~ `PI-007` 已移至 [superseded/project-init.md](../specs/superseded/project-init.md)）
- **Checkpoint 来源**：手工提炼（无原生 compact）
- **更新时间**：2026-12-04 16:16

## 即时接手

- **已完成进展**：
  - 完成 `managit` 零外部依赖 Rust 2021 CLI（`init`、`finalize`、`check`、`remote probe`/`setup` 及行内交互向导）、编译期嵌入的 `project-template/{common,zh,en}` 双语单源模板、`skills/managit/` + 薄别名 `skills/mana/`、13 项仓内集成测试、`action.yml`、单仓 `.github/workflows/{ci,release}.yml`、`install/{install.sh,install.ps1}` 与根 [README.md](../../README.md)。
  - 已落地实战反馈：初始化默认在 `TBD` 技术栈下也直接完成首次提交 `chore: initialize repository`；生成项目的 `docs/project/roadmap.md` 保持纯净 `<Phase N>` 模板占位态（用户未提供较完整愿景与需求前不自动拆解模糊阶段）。
  - 已完成本机安装并与当前 `HEAD` 校验一致：`~/.local/bin/{managit,mana}`、`~/.agents/skills/{managit,mana}` 及 `~/.gemini/config/skills.json` 共享挂载（Codex 与 Antigravity 双端共用单份 Skill）。
  - 已清理旧目录名备注，等待用户执行目录改名 `mv` 后在新会话接手远端建仓与推送。
- **已确认决策**：
  - 零第三方 crate Rust 单二进制 + 单仓 GitHub Releases 预编译五平台分发 + `action.yml` 下游 CI 校验。
  - 内置 `en`/`zh` 双语模板，其他语言引导使用 `managit` / `mana` Agent Skill 本地化并通过 `managit finalize` 收口。
  - 两段式推送/合入门禁 + 三层 `Merge Policy` 自动降级；`managit remote setup` 为显式 opt-in。
  - GitHub 远端仓库创建与推送交由下一会话在更名后的 `managit` 工作区中执行。
- **下一步直接动作**：
  - 确认用户的正式 GitHub `owner/repo` 与可见性（`public` / `private`），使用 `gh`（或 `managit remote setup`）创建远端仓库并推送 `main`。
  - 若正式 `owner/repo` 不同于默认占位 `managit/managit`，同步替换 `README.md`、`install/install.sh`、`install/install.ps1` 与 `src/remote.rs` 中的默认仓库名（并视需要重编更新本机二进制）。
  - 按需确认 Git `user.name` / `user.email`（本机此前使用自动推断作者信息），并决定是否打首个 `v0.1.0` tag 在真实 GitHub Actions 验证 `ci.yml`、`release.yml` 与 `action.yml`。
- **待按需读取路径**：
  - [README.md](../../README.md)
  - [AGENTS.md](../../AGENTS.md)
  - [managit.md](../specs/official/managit.md)
  - [SKILL.md](../../skills/managit/SKILL.md)
- **验证入口**：
  - `cargo fmt --all -- --check`
  - `cargo clippy --locked --all-targets -- -D warnings`
  - `cargo test --locked`
  - `managit check --exclude project-template`
  - `sh -n install/install.sh`

## 未决风险与阻塞

- 仓库尚未配置 Git 远端，`release.yml` 五平台构建（含 `ubuntu-24.04-arm` 在非公开仓的可用性）与 `action.yml` / `install.ps1` 尚未在真实 GitHub Runner / Windows 环境实测。
- `README.md`、`install/{install.sh,install.ps1}` 与 `src/remote.rs` 中默认仓库占位为 `managit/managit`，绑定正式 GitHub `owner/repo` 后须同步更新。
