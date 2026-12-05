# Approval/rejection wording and stock verification

Owner reported no visible change after approval, then requested “Ghi sổ” become “Duyệt” and “Hủy” become “Từ chối”. App.tsx changes these labels, success messages, document status labels and approval-date wording. The approval success message explicitly says inventory was updated. Existing workflow-test selectors follow the wording. API actions remain post/cancel and persisted states remain POSTED/CANCELLED; business permissions and stock logic are unchanged.

At the diagnostic read, the Owner's historical receipt remained PENDING, with no posted_at or movements. It contains two quantity-one lines in WH002. Calling the existing post_stock function under the runtime database role inside a transaction produced POSTED and two movements, then the entire probe was rolled back; a fresh read confirmed PENDING/zero movements remained. This verifies the database path and preserves the Owner's pending document. It does not identify what happened during the Owner's original UI click. No matching backend WARN/ERROR was observed in the inspected log window. The original UI failure cause remains NOT_VERIFIED; this change is not represented as a proven fix for an unknown posting failure.

Exactly two real browser scenarios PASS on the explicitly verified ai-ims-agent-test/ai_ims_test namespace, with no reset or mocked routes:

1. MANAGER approves a test receipt of seven units. POST returns200; pending row disappears, success message appears, SQL status is POSTED and movement+7; stock rises40 to47 and the inventory table renders47.
2. An oversized test issue returns409/“Không đủ tồn kho” and stays pending. Clicking Từ chối returns200/CANCELLED, displays “Đã từ chối” in history, creates zero movements and retains47 units.

Commands: an existing-dependency Node/Playwright script against Vite and real API; docker exec/psql read checks; npm run tauri --prefix apps/desktop -- build for TypeScript/Vite/native packaging. Diff review checks UI-only translation and selectors. Full workflow suite, authenticated native functional flow and prior-click reproduction were not rerun. Source/data evidence and screenshots stay local in artifacts/approval-*; the first setup attempt failed a pre-write string assertion and used a wrong npm cwd, then was corrected without partial source writes.

Native/NSIS and TypeScript/Vite build PASS; installer /S exit0 and normalized installed/release payload match with only the exact Tauri UNK-to-NSS marker. Presentation update keeps version0.2.2; previous payloads retained. No authenticated native functional test was added.
