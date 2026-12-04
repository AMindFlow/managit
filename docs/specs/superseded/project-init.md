# 项目初始化系统（project-init，已替换）

本文件记录 Phase 1 原 `init-proj`（Python 3 脚本 + `skills/project-init`）的已替换规格条目。因项目升级为零外部依赖 Rust CLI 与全生命周期项目治理工具并更名为 `managit`，以下条目已全部由 [managit.md](../official/managit.md) 中的 `MG-001` ~ `MG-008` 替代。

## PI-001 ~ PI-007 原 `init-proj` Python 基线规格

- **原范围** `project-template/root/` 单中文模板、`skills/project-init/scripts/{init_project.py,package_skill.py}`、`scripts/check_docs.py` 及强依赖 `python3` 与 `gh mq` / Merge Queue 的初始方案。
- **替换原因** 消除目标环境无 `python3` 与无 GitHub Merge Queue（如 GitHub Free 私有库、非 GitHub 托管平台）时的使用阻塞，同时拓展人类可用的行内交互 CLI、内置 `zh`/`en` 双语模板与可选远端建仓配置能力（Phase 2 本地对话确认）。
- **后续条目** [managit.md](../official/managit.md)（`MG-001` ~ `MG-008`）。
