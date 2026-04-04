# Staged Rollout Gates

## Gate 1: Build and Migration
- Frontend build passes (`npm run build`).
- DB migrations apply on existing profile and fresh profile.
- No blocking runtime errors in Settings/Library/Project Detail views.

## Gate 2: Core Feature Validation
- Smart Collections create/evaluate/delete works.
- Similar projects tab returns deterministic results (cache warm/cold paths).
- Live scan returns deterministic list and default selection.
- Link status visible in TopBar and Insights.

## Gate 3: Experimental Isolation
- OSC remains disabled by default.
- OSC commands fail gracefully when flag disabled.
- Enabling OSC does not affect non-OSC flows.

## Gate 4: Rollback Readiness
- Manual Ableton path still launches correctly.
- Disabling OSC immediately suppresses OSC actions.
- Live autodetect can be ignored without breaking launch workflow.
