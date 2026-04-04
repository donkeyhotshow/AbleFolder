# Runbook: Live Autodetect, Link, OSC

## Scope
- Live installations scan/select default.
- Link status monitoring and UI display.
- Experimental OSC transport controls.

## Preconditions
- App database migration applied (schema v16 or newer).
- Manual fallback path available in Settings (`ableton_exe_path`).

## Operational Steps
1. Open Settings and click **Scan** in Ableton Live Installations.
2. Select default installation with radio button.
3. Validate project launch with **Open in Ableton** flow.
4. Confirm Link status appears in TopBar and Insights.
5. For OSC: enable **Experimental OSC**, set host/port, send Play/Stop.

## Diagnostics (<= 5 min)
- If scan returns empty:
  - verify expected install paths exist on disk;
  - keep manual fallback path in Settings.
- If Link appears offline:
  - confirm Ableton Link traffic exists on local network;
  - check that status transitions from `waiting` to `connected`.
- If OSC fails:
  - verify `experimental_osc_enabled=true`;
  - verify host/port and target receiver.

## Rollback (<= 10 min)
1. Disable `experimental_osc_enabled`.
2. Revert to manual `ableton_exe_path`.
3. Ignore Live autodetect list and continue with manual launch.
4. Keep Link widget read-only; if noisy, hide via UI toggle in hotfix.
