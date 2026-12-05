# AI-IMS repository instructions

Read the request and every related source/configuration/test before changing it. Preserve architecture and APIs; change only the requested scope. Distinguish VERIFIED, INFERRED, ASSUMED and NOT_VERIFIED. Never invent APIs, dependencies, results or passing tests. No incomplete implementations or hidden fallback claims.

Use PostgreSQL, Rust/Axum/SQLx, React/TypeScript/Tauri 2, Tailwind/shadcn, ECharts and local Qwen3.5-0.8B/llama.cpp. Do not replace the stack. P1/P2 work waits until P0 acceptance passes. New dependencies within the approved master prompt are authorized; verify versions, compatibility and licenses, document risk and lock them.

Do not commit, push, merge, reset, rebase, clean, deploy publicly, use paid inference, alter other repositories, delete user data or prune Docker resources. Test resets must verify an isolated AI-IMS test namespace. Review diffs and run appropriate checks, covering normal/boundary/invalid/environment/security cases. Report commands, actual outcomes, static checks and unverified behavior.

If `.codegraph/` exists, use CodeGraph before searching or reading code to locate/understand symbols. Do not create an index without the owner's decision.
