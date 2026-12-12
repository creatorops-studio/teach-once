# FEATURE atomic-config-save — merged

- design record: design-1797063864
- design: DESIGN atomic-config-save: write new config to temp file in the same directory, fsync, rename over old file; on error leave old file intact. Return Result, never unwrap. Ship with regression test test_atomic_config_save.
- review: REVIEW v2: APPROVED — temp+fsync+rename, Result, regression test present. All 3 checks pass.
- merge: all gates passed (design present, review APPROVED, regression test present)
- merged_ts: 1797063864
