---
name: Settings Write Flow
description: Two-phase pending → commit pipeline with external-change detection and audit trail.
---

# Settings Write Flow

File: [src/settings_diff.py](../../legacy-python/src/settings_diff.py)

## Rationale

Writes are safety-critical (device wear: 300 k write cycles per register). Three design goals:

1. **Batch editing** — user adjusts several settings, reviews diff, then commits.
2. **External-change detection** — someone adjusted the Navigator locally between read and commit.
3. **Audit trail** — every attempted write (ok / skipped / external_change / error) hits `logs/writes_YYYY-MM.csv`.

## State machine

```
   User edits widget
         │
         ▼
   PendingStore.stage(reg, old, new)
         │
         │     (user clicks Alle übernehmen)
         ▼
   For each PendingChange:
     ├─ re-read current value from device
     ├─ current == new ─────────────────→ skipped_equal  (discard)
     ├─ current != old and not force ───→ external_change (keep pending)
     └─ write(reg, new) ────────────────→ ok (discard)  or  error (keep)
```

## Result statuses

| status | Meaning | Pending removed? |
|---|---|---|
| `ok` | Write succeeded | yes |
| `skipped_equal` | Device already at target value | yes |
| `external_change` | Current ≠ `old_value`; user must confirm with "Auch bei extern geänderten Werten überschreiben" | no |
| `error` | Re-read or write raised exception | no |

## Audit CSV

Path: `logs/writes_YYYY-MM.csv`

Columns: `timestamp, register_key, addr, dtype, old, new, status, message`

Written by `_append_audit()` for **every** attempted commit, including skipped and errored ones.

## `force_external` flag

UI exposes a checkbox "Auch bei extern geänderten Werten überschreiben". Passed through to `commit_all(store, client, force_external=True)`. Use with care — defeats the external-change guard.

## Testing

[tests/test_settings_diff.py](../../legacy-python/tests/test_settings_diff.py) covers:

- Stage / discard / equal-value idempotency
- Each of the 4 result statuses
- Audit CSV formatting
- `force_external` override
