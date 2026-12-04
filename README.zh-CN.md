# managit

[English](README.md) | 简体中文

零外部依赖的 Rust 项目治理命令行工具（`managit`，可选短别名 `mana`）及配套 Agent Skills（`skills/managit/` 与薄别名 `skills/mana/`）。

`managit` 用于初始化并持续校验受治理的 GitHub Flow + SDD 仓库：根 `AGENTS.md` 始终保持英文，内置 `en` / `zh` 双语文档模板（其他语言由 Agent Skill 本地化并用 `managit finalize` 收口），保持纯净模板态的立项 `roadmap.md`，支持主线/分支双路径跨会话交接、可配置 PR Review 与三层 `Merge Policy` 自动降级、零 Python 依赖的 `managit check` 文档防漂移检查，以及显式 opt-in 的 `managit remote setup`。

## 快速安装（CLI + Agent Skills）

> **Fork / 自定义发布提示**：若从自定义仓库或镜像安装，可通过环境变量覆盖默认的 `MANAGIT_REPO=AMindFlow/managit`。

### 方式 A：通过 GitHub Releases 安装（零 Rust / 零 Python）

安装预编译静态二进制（自动校验 SHA256，同时安全创建 `mana` 别名）：

```bash
# macOS / Linux（默认安装到 ~/.local/bin）
curl -fsSL https://github.com/AMindFlow/managit/releases/latest/download/install.sh | sh
```

```powershell
# Windows PowerShell（安装 managit.exe 与 mana.cmd 到 %USERPROFILE%\.local\bin）
irm https://github.com/AMindFlow/managit/releases/latest/download/install.ps1 | iex
```

从同一 Release 安装配套 Agent Skills（`managit` 与 `/mana` / `$mana` 薄别名）：

```bash
# Codex / 跨 Agent 共享目录（~/.agents/skills）
mkdir -p ~/.agents/skills
curl -fsSL https://github.com/AMindFlow/managit/releases/latest/download/managit-skill.tar.gz \
  | tar -xz -C ~/.agents/skills
```

### 方式 B：从源码构建（克隆本仓库后）

需要 Rust 1.75+（`cargo`），零第三方 crate 依赖：

```bash
cargo build --release --locked
mkdir -p ~/.local/bin
install -m 0755 target/release/managit ~/.local/bin/managit
ln -sf ~/.local/bin/managit ~/.local/bin/mana

# 安装主 Skill 与薄别名 Skill
mkdir -p ~/.agents/skills
rm -rf ~/.agents/skills/managit ~/.agents/skills/mana
cp -R skills/managit ~/.agents/skills/managit
cp -R skills/mana ~/.agents/skills/mana
```

### 各 Agent 运行时的 Skill 发现路径

- **Codex**：自动发现 `~/.agents/skills/{managit,mana}`（无需额外配置）。
- **Antigravity（`agy`）**：在 `~/.gemini/config/skills.json` 中挂载 `~/.agents/skills`，即可与 Codex 共享同一份 Skill：
  ```json
  {
    "entries": [
      { "path": "~/.agents/skills" }
    ]
  }
  ```
- **Claude Code**：将 `managit` 与 `mana` 复制安装到 `~/.claude/skills/`（或项目级 `.claude/skills/`）。

## 核心命令

```bash
# 在交互式终端（TTY）启动行内初始化向导
managit
managit init --interactive

# 确定性非交互初始化（内置 en / zh 模板）
managit init \
  --target /path/to/new-project \
  --project-name "Example" \
  --project-type "CLI tool" \
  --project-description "Automate local workspace diagnostics." \
  --documentation-language "中文"

# 非内置语言由 Agent 完成本地化后，复验占位符与文档并完成首次提交
managit finalize --target /path/to/new-project

# 零 Python 文档防漂移检查（frontmatter、相对链接、软篇幅预算）
managit check --root .

# 只读探测远端仓库与 Merge Queue 能力（L1 / L2 / L3）
managit remote probe --target /path/to/project

# 显式 opt-in 创建远端仓库并配置分支保护（鉴权委托给已登录的 `gh` CLI）
managit remote setup --target /path/to/project --interactive
```

## 下游 GitHub Actions CI

由 `managit` 初始化的下游仓库可直接引用本仓库的复合 [action.yml](action.yml)，在无 Python 环境下运行 `managit check`：

```yaml
name: Docs Check
on:
  pull_request:
  merge_group:
permissions:
  contents: read
jobs:
  docs-check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: AMindFlow/managit@v0
```

## 仓库结构与权威文档

- `src/`、`build.rs`、`Cargo.toml`：零外部依赖 Rust CLI，编译期自动嵌入 `project-template/`。
- `project-template/{common,zh,en}/`：唯一受版本控制的生成项目模板源（见 [project-template/AGENTS.md](project-template/AGENTS.md)）。
- `skills/managit/` 与 `skills/mana/`：主 Agent Skill（[SKILL.md](skills/managit/SKILL.md)）、输入契约（[input-contract.md](skills/managit/references/input-contract.md)）及薄别名（[skills/mana/SKILL.md](skills/mana/SKILL.md)）。
- `install/`、`action.yml`、`.github/workflows/`：跨平台安装脚本、下游复合 Action 与 CI/Release 流水线。
- 治理文档：[AGENTS.md](AGENTS.md)、[项目概述](docs/project/overview.md)、[项目路线图](docs/project/roadmap.md)、[当前状态](docs/project/current-state.md) 与 [官方规格](docs/specs/official/managit.md)。
