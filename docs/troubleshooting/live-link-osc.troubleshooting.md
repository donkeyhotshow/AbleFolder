# Troubleshooting: Live / Link / OSC

## Live autodetect finds nothing
- Check common install directories:
  - Windows: `Program Files/Ableton/...`
  - macOS: `/Applications/Ableton Live*.app`
- Use manual path selection as immediate fallback.
- Re-run scan after path correction.

## Default installation cannot be selected
- Ensure selected path still exists.
- Re-scan installations and reselect default.
- Confirm settings key `ableton_exe_path` updates after selection.

## Link stays offline
- Ensure Ableton Link is enabled in source DAW.
- Confirm local UDP traffic availability.
- Verify app status transitions: `waiting -> connected` when packets arrive.

## OSC commands fail
- Confirm `experimental_osc_enabled` is true.
- Validate host/port and receiver service.
- Test with `Play` first, then `Tempo`, then `Click`.
- If unstable, disable OSC flag and continue without OSC.
