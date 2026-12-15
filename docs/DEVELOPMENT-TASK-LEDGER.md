# SA4C-TERMINAL Development Task Ledger

Branch: `second-edition` only  
Milestone: 120 distinct, substantive development tasks before the next APK build.

## Counting rules

- Count a meaningful feature, fix, security improvement, or test as one task.
- Multiple commits for the same task count once.
- Every task has a unique ID and records its associated commit SHA(s).
- Do not infer task totals from commit totals.
- Historical task audit is pending; no previous tasks are counted in this initial ledger until their changes are reviewed.

## Verified tasks

| Task ID | Description | Commit SHA(s) | Status |
|---|---|---|---|
| D11-T01 | Limit bootstrap manifest repair workflow push trigger to changes in its own workflow file, while retaining manual dispatch, to avoid unnecessary Actions runs on unrelated pushes. | `9cb8441c9faa21e3180ae16d8d2909730568f80a` | Committed; workflow configuration verified |

## Progress

- Verified distinct tasks recorded: 1
- Target: 120
- Historical task audit: pending
- APK build: deferred until 120 verified tasks are complete
