---
phase: 11-grok-compatibility
plan: 01
completed: 2026-12-21
---

# Grok output compatibility

[Phase 11](11-01-PLAN.md) adds an explicit [Cursor output setting](../../../docs/install.md#grok-output). Both the manual reviewer and watch use the configured contract. Native output remains the default. Neither mode retries a review with the other contract. Tool restrictions, environment allowlist and process supervision stay in place.

Only a successful final result containing one JSON document is eligible for a Cursor draft. The local draft 2020-12 validator and status consistency check apply in both modes. Doctor checks the flags for the selected mode and reports a recorded Cursor rejection of native schema output.

The live test harness now compiles without enabling environment-controlled crash points. The in-memory crash probe is available to unit tests and the environment trigger remains feature-gated.

## Verification

- All 725 automated tests passed under coverage. Line coverage reached 91.43%. Checks included automatic watch delivery through a fake agent, CLI argument checks, malformed and ambiguous JSON, native isolation and doctor diagnostics.
- The owner authorized one model request using synthetic Python code in an empty directory with all file tools disabled. Grok returned a schema-valid finding for the expected file and line. No PR or repository contents were used.
- The installed CLI help check passed separately. The remaining live tests were excluded. After review, nextest took over the live test's timeout. The model request was not repeated.
- A regression test confirmed that JSON locations and schema errors identify the problem without quoting the model's response.
- The release build was installed with the owner's approval for new watch jobs. The existing runner resumed in Cursor mode and doctor confirmed the lock. The queue was empty before and after the restart. No prior review was resubmitted.
- Build, lint, documentation links, dependency age and cargo-deny checks passed. The existing duplicate and yanked transitive dependency warnings remain.

[Codex and reviewer selection](../12-reviewer-routing/12-01-PLAN.md) is planned next. No automatic provider selection has been enabled.
