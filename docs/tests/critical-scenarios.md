# Critical Test Scenarios

## Manual Critical Paths
1. Smart collection creation and evaluation in Library.
2. Similar tab returns results before and after cache warm-up.
3. Live installation scan + default selection + open in Ableton.
4. Link status transitions in TopBar/Insights (`waiting`, `connected`, `offline`).
5. CLI:
   - `AbleFolder-cli search ...`
   - `AbleFolder-cli project zip ...`
   - `AbleFolder-cli project export-cue ...`
   - `AbleFolder-cli project consolidate-samples ...`
   - `AbleFolder-cli health recalc-all`
6. OSC:
   - disabled flag blocks command;
   - enabled flag allows play/stop/tempo/click.

## Failure Scenarios
- Missing/invalid Live path.
- OSC host/port invalid.
- No Link packets (offline fallback).
- Empty smart collection result set.

## Recovery Scenarios
- Revert to manual Ableton path.
- Disable OSC flag.
- Re-scan Live installations.

