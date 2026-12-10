# managit 治理 CLI 与 Skill 系统（managit）

本维度约束 `managit` 单一零依赖 Rust CLI、内置 `common`/`zh`/`en` 单源模板、多语言本地化闭环、行内交互向导、文档防漂移检查、两段式门禁与三层 `Merge Policy` 降级、`remote probe`/`setup` 以及单仓 CI/CD 与 `skills/managit/` 契约。

## MG-001 零依赖 Rust CLI 与编译期单源模板嵌入

- **要求** 仓库使用纯 Rust 2021 标准库（零第三方 crate 依赖）构建唯一可执行文件 `managit`，完全移除仓内与生成项目内的 `python3` 脚本依赖。模板源拆分为 `project-template/{common,zh,en}`，`build.rs` 在编译期校验 `zh` 与 `en` 相对路径集合严格一致、与 `common` 互不相交，并将其静态嵌入二进制；同时支持 `--template-source <dir>` 覆盖。
- **来源** Phase 2（本地对话确认；替代 `PI-001`）
- **验收** `Cargo.toml` 无 `[dependencies]`；`cargo build` 在无 Python 环境下编译通过；`build.rs` 校验 `zh`/`en` 路径完全一致。

## MG-002 GitHub Flow 初始化、8 项白名单占位符与条件首次提交

- **要求** `managit init` 默认在目标目录执行 `git init` 并将初始分支设为 `main`（不建 `dev`，不装 Git hooks，默认不触碰远端/网络）。仅替换 8 项白名单项目级占位符（`<Project Name>`、`<Project Type>`、`<Project Description>`、`<Tech Stack>`、`<Documentation Language>`、`<User Identity>`、`<Review Method>`、`<Merge Policy>`），保留任务级占位符。初始化默认在通过零残留项目占位符、`managit check`、本地化完成、独立空历史仓库、非合并模式、可用 Git 作者身份且无预暂存路径门禁后立即创建唯一初始提交 `chore: initialize repository`（技术栈为 `TBD` 不阻断首次提交，留待功能开发前确认）；拒绝覆盖既有文件，且 `--dry-run` 不写入磁盘。生成项目的 `docs/project/roadmap.md` 保持纯净模板占位状态（不预填假设性的模糊 `Phase 1/2`），直至用户给出较完整的愿景与需求后再共同拆解阶段。
- **来源** Phase 2（本地对话确认；替代 `PI-002`、`PI-005`）
- **验收** `tests/init_and_finalize_tests.rs` 覆盖 `zh`/`en`（含默认 `TBD` 技术栈）一步建提交、非空合并模式延后、冲突拒绝覆盖、`--dry-run` 零落盘与 `roadmap.md` 纯模板态校验。

## MG-003 内置双语模板与非内置语言 Skill 本地化闭环

- **要求** 根 `AGENTS.md` 始终保持英文；`docs/` 内置 `zh` 与 `en` 两套完整模板。当 `--documentation-language` 命中 `zh` 或 `en` 别名时，`managit init` 输出 `localization_required: false` 并一步校验提交；为其他语言（如 `한국어`、`日本語`）时，默认渲染英文基底、输出 `localization_required: true` 并以 `localization_pending` 延后提交，提示使用 `managit` / `mana` Agent Skill 本地化 `docs/**/*.md` 后调用 `managit finalize` 复验并完成首次提交。
- **来源** Phase 2（本地对话确认；替代 `PI-004`）
- **验收** `zh` 与 `en` 初始化均 `localization_required: false` 且一次建提交；`한국어` 初始化延后提交，破坏相对链接后 `managit finalize` 失败阻断，修复后成功创建唯一提交。

## MG-004 人类行内交互向导

- **要求** `managit`（TTY 无参）与 `managit init --interactive` 提供行内终端交互向导，按步引导确认项目名、类型、简介、文档语言（内置 `en`/`zh`；选择其他语言时提示改用 `managit` / `mana` Agent Skill 并允许取消或生成 `localization_pending` 基底）、技术栈、用户身份、审阅方式与 `Merge Policy`，确认摘要后落盘；完成后默认以 `No` 询问是否衔接 `managit remote setup`。非 TTY 或设置 `NO_COLOR` 时自动关闭 ANSI 颜色输出。
- **来源** Phase 2（本地对话确认）
- **验收** `tests/wizard_and_remote_tests.rs` 通过管道输入验证其他语言引导取消分支与英文交互建仓全流程。

## MG-005 零 Python 文档防漂移检查与下游复合 Action

- **要求** `managit check [--root <dir>] [--exclude <path>]...` 在进程内完成受管 Markdown 文档的 YAML frontmatter（`summary` <= 160 字符、`read_when` 1~5 项每项 <= 120 字符、frontmatter <= 20 行、禁止 tab 与非法键）、相对路径链接（忽略代码块/行内代码/URI scheme，拦截断链与越界）与软篇幅预算（一般 150 行、`docs/.agent/` 300 行，仅告警不失败）校验；根目录提供 `action.yml` 供下游 GitHub Actions 下载预编译 release 二进制、校验 SHA256 后执行 `managit check`。
- **来源** Phase 2（本地对话确认；替代 `PI-007`）
- **验收** `tests/check_docs_tests.rs` 覆盖合法文档、各类 frontmatter 错误、断链/越界拦截、软预算仅告警与 `--exclude`；本仓 `cargo run -- check --exclude project-template` 0 error / 0 warning。

## MG-006 两段式推送/合入门禁与三层 Merge Policy 降级

- **要求** 模板与本仓 `docs/workflow/git.md`、`docs/.agent/conventions/git.md` 及 `handoff.md` 将“推送前门禁（本地同步最新 `origin/main`、本地验证、普通推送更新交接/最终收口推送清理分支临时交接）”与“合入前门禁（审阅与人工验收闭环、临时交接已清理、必需检查基于最新 `main` 通过）”解耦，并引入三层可配置 `Merge Policy`：`L1 merge-queue` → `L2 pr-update-and-merge` → `L3 local-verify-and-merge`，默认 `auto` 按远端能力自动降级。
- **来源** Phase 2（本地对话确认；替代 `PI-006`）
- **验收** 检查本仓与 `zh`/`en` 模板中的 `AGENTS.md`、`docs/workflow/git.md` 与 `docs/.agent/conventions/git.md` 均正确包含两段式门禁、`<Merge Policy>` 渲染及三层降级链路。

## MG-007 显式 opt-in 远端探测与自动建仓配置

- **要求** `managit remote probe` 只读探测 `origin`、托管平台及（GitHub + 已登录 `gh` 时）`main` 分支 Merge Queue 可用性并输出推荐层级（`L1`/`L2`/`L3`）。`managit remote setup` 为独立 opt-in 子命令，支持 `github`（委托已授权 `gh` CLI，不读取/存储 Token，默认 `private`，按需建仓、推送、配置双轨合并与 `main` ruleset；若套餐/平台拒绝 `merge_queue` 自动降级至 `pr-update-and-merge` 并同步更新文档；启用 Merge Queue 时同步生成含 `merge_group` 的 `.github/workflows/docs-check.yml`）与 `custom`（绑定任意 Remote URL 并可选推送）。
- **来源** Phase 2（本地对话确认）
- **验收** `tests/wizard_and_remote_tests.rs` 使用本地裸仓库与 mock `gh` 覆盖 `probe`（L1/L3）、`custom` 建远端+推送、GitHub MQ 启用、GitHub 套餐拒绝 MQ 自动降级 L2 与未登录 `gh` 快速失败。

## MG-008 `managit` / `mana` Skill 与单仓跨平台发布流水线

- **要求** `skills/managit/` 仅保留纯文本主 Skill 与输入契约（`SKILL.md`、`agents/openai.yaml`、`references/input-contract.md`），并配套极简薄别名包装 `skills/mana/`（仅含 `SKILL.md` 与 `agents/openai.yaml`，委托 `../managit/SKILL.md` 且不复制流程正文）以在遵循 `agentskills.io` 规范的客户端中原生支持 `/mana` / `$mana` 显式唤起；缺失二进制时提示用户安装而非静默下载；单仓 `.github/workflows/ci.yml` 与 `release.yml` 分别负责 PR 质量门禁与 `v*` tag 五平台静态构建、`managit` + `mana` 双目录 Skill 打包、`SHA256SUMS` 与 GitHub Release 发布；`install/install.sh` 与 `install/install.ps1` 校验 SHA256 安装并安全创建 `mana` 别名。
- **来源** Phase 2（本地对话确认）
- **验收** 检查 `skills/managit/`、`skills/mana/`、`.github/workflows/{ci,release}.yml`、`action.yml` 与 `install/{install.sh,install.ps1}` 完整存在，`managit check` 验证 `skills/mana/SKILL.md` 指向 `../managit/SKILL.md` 相对链接有效、`sh -n install/install.sh` 通过且 `skills/project-init/` 已清理。

## MG-009 前端规范按需加载

- **要求** 本仓与生成项目的英文根 `AGENTS.md` 分别路由通用[工程规范](../../.agent/conventions/engineering.md)与[前端规范](../../.agent/conventions/frontend.md)。前端规范仅匹配前端、Web / GUI、界面视觉设计、布局、导航、交互或真实界面验证任务；纯后端、CLI、数据库和非 UI 库任务沿通用工程路由按需加载。前端规范覆盖视觉约束、交互可用性、客户端与服务端信任边界及真实界面验收，并以跨领域的人机交互与浏览体验哲学章节指导画布优先与按真实业务频次的空间/动作分层（高频动作留在主层级、低频动作收进按需次层级、常驻分栏适用边界）、Return-to-Origin 导航连续性，以及调动设计世界知识与参考成熟规范/标杆产品做创意推导（拒绝机械复制固定模板）与经典 HCI 法则（含 Perceived Responsiveness / Doherty Threshold 感知响应与异步过渡哲学：立即呈现新视角框架与清晰加载占位或状态反馈、不令旧画布僵死等待、避免单次交互因重复或冗余串行等待拖慢响应）。
- **来源** 本地对话确认（内置双语模板基线补充）。
- **验收** `zh` 与 `en` 的 `managit init` 均生成含本地化 HCI 章节的 `frontend.md`，初始化集成测试验证章节、空间/动作分层、Return-to-Origin、Perceived Responsiveness / Doherty Threshold 及其他经典 HCI / 设计参考锚点、独立工程和前端路由及生成项目的 `managit check`。三份前端文档保持语义一致、仓内中文与中文模板逐字节一致且均少于 60 行，本仓文档检查通过。

## 设计决定

- **D-001 纯 Rust 标准库（零第三方 crate）**：以 `build.rs` 嵌入模板、手写轻量 CLI 解析与行内向导，保证离线编译 <2s、零供应链风险、跨平台静态二进制体积小且严格遵守 `dependency.md`。
- **D-002 单仓发布 + GitHub Releases 纳管二进制**：不在 Git 中提交编译产物；通过 `release.yml` 发版预编译五平台产物并由 `action.yml` / `install.sh` 按 SHA256 下载复用，避免拆分多仓库维护成本。
- **D-003 独立 `remote setup` 保持 `init` 纯本地安全**：将有网络与外部可见副作用的远端建仓拆离为显式 opt-in 子命令，保障默认 `init` 可离线、可重试、零外部泄露风险。
