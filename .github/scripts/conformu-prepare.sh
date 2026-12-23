#!/usr/bin/env bash
# Writes conformu-${NAME}-settings.json for one ConformU device, so each leg of a group keeps its
# own settings file in the uploaded artifact. Needs NAME, DEVICE and SETTINGS in the environment.
set -eu

DEVICE_TYPE=$(echo "$DEVICE" | cut -d/ -f1)
DEVICE_NUM=$(echo "$DEVICE" | cut -d/ -f2)
SETTINGS_FILE=".github/conformu-settings/${SETTINGS}.json"

# Inject AlpacaDevice and DeviceTechnology into settings for conformance-settings command
python3 - "$SETTINGS_FILE" "$DEVICE_TYPE" "$DEVICE_NUM" "conformu-${NAME}-settings.json" <<'PYEOF'
import json, sys
settings_file, device_type, device_num, out_file = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
type_map = {
  "safetymonitor": "SafetyMonitor", "camera": "Camera", "switch": "Switch",
  "covercalibrator": "CoverCalibrator", "dome": "Dome", "filterwheel": "FilterWheel",
  "focuser": "Focuser", "observingconditions": "ObservingConditions",
  "rotator": "Rotator", "telescope": "Telescope"
}
with open(settings_file) as f:
    settings = json.load(f)
settings["AlpacaDevice"] = {
  "AscomDeviceType": type_map[device_type],
  "AlpacaDeviceNumber": device_num,
  "ServiceType": "Http",
  "IpAddress": "127.0.0.1",
  "IpPort": 32888,
  "InterfaceVersion": 1
}
settings["DeviceTechnology"] = "Alpaca"
settings["DeviceType"] = type_map[device_type]
with open(out_file, "w") as f:
    json.dump(settings, f, indent=2)
PYEOF
