# FEATURE secret-safe-logging — merged

- design record: design-1797063861
- design: DESIGN secret-safe-logging: log structured fields only; redact api_key/token before any log line; never log raw request bodies. Return Result, never unwrap. Ship with regression test test_no_secret_in_logs.
- review: REVIEW v2: APPROVED — api_key redacted, structured fields only, regression test present. All 3 checks pass.
- merge: all gates passed (design present, review APPROVED, regression test present)
- merged_ts: 1797063861
