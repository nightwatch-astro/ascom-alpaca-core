#!/usr/bin/env bash
# Picks the ConformU device tests a pull request affects. Needs EVENT_NAME, EVENT_BEFORE and
# BASE_REF in the environment; writes devices and any_changed to $GITHUB_OUTPUT.
set -eu

if [ "$EVENT_NAME" = "push" ]; then
  BASE="$EVENT_BEFORE"
else
  # Ensure base ref is available for comparison
  git fetch origin "$BASE_REF" --depth=1 2>/dev/null || true
  BASE="origin/$BASE_REF"
fi

# Get changed files (fallback to full run if diff fails or returns empty)
CHANGED=$(git diff --no-renames --name-only "$BASE" HEAD 2>/dev/null) || CHANGED="FULL_RUN"
if [ -z "$CHANGED" ]; then
  CHANGED="FULL_RUN"
fi
echo "Changed files: $CHANGED"

# Shared files that affect all devices
SHARED_PATTERNS="src/types/|src/device/|src/registry/|src/discovery/|src/management/|src/lib.rs|src/conformu/dispatch.rs|src/conformu/management.rs"

# Each matrix entry: {"device": "type/num", "settings": "file", "name": "label"}
# Telescope is split into core (slews, tracking) and pier (SideOfPier + 7-min meridian wait)
ALL_ENTRIES='[{"device":"safetymonitor/0","settings":"base","name":"safetymonitor-0"},{"device":"camera/0","settings":"base","name":"camera-0"},{"device":"camera/1","settings":"base","name":"camera-1"},{"device":"switch/0","settings":"base","name":"switch-0"},{"device":"covercalibrator/0","settings":"base","name":"covercalibrator-0"},{"device":"dome/0","settings":"base","name":"dome-0"},{"device":"filterwheel/0","settings":"base","name":"filterwheel-0"},{"device":"focuser/0","settings":"base","name":"focuser-0"},{"device":"observingconditions/0","settings":"base","name":"observingconditions-0"},{"device":"rotator/0","settings":"base","name":"rotator-0"},{"device":"telescope/0","settings":"telescope-core","name":"telescope-core"},{"device":"telescope/0","settings":"telescope-pier","name":"telescope-pier"}]'

if echo "$CHANGED" | grep -qE "$SHARED_PATTERNS" || echo "$CHANGED" | grep -q "FULL_RUN"; then
  echo "devices=$ALL_ENTRIES" >> "$GITHUB_OUTPUT"
  echo "any_changed=true" >> "$GITHUB_OUTPUT"
  echo "Shared files changed — testing all devices"
  exit 0
fi

# Map file paths to device entries
ENTRIES=""
SEEN=""

add_entry() {
  local pattern="$1" device="$2" settings="$3" name="$4"
  if echo "$CHANGED" | grep -q "$pattern"; then
    if ! echo "$SEEN" | grep -q "$name"; then
      [ -n "$ENTRIES" ] && ENTRIES="${ENTRIES},"
      ENTRIES="${ENTRIES}{\"device\":\"${device}\",\"settings\":\"${settings}\",\"name\":\"${name}\"}"
      SEEN="${SEEN} ${name}"
    fi
  fi
}

add_entry "src/safety_monitor/" "safetymonitor/0" "base" "safetymonitor-0"
add_entry "src/conformu/mocks/safety_monitor" "safetymonitor/0" "base" "safetymonitor-0"
add_entry "src/camera/" "camera/0" "base" "camera-0"
add_entry "src/conformu/mocks/camera" "camera/0" "base" "camera-0"
add_entry "src/switch/" "switch/0" "base" "switch-0"
add_entry "src/conformu/mocks/switch" "switch/0" "base" "switch-0"
add_entry "src/cover_calibrator/" "covercalibrator/0" "base" "covercalibrator-0"
add_entry "src/conformu/mocks/cover_calibrator" "covercalibrator/0" "base" "covercalibrator-0"
add_entry "src/dome/" "dome/0" "base" "dome-0"
add_entry "src/conformu/mocks/dome" "dome/0" "base" "dome-0"
add_entry "src/filter_wheel/" "filterwheel/0" "base" "filterwheel-0"
add_entry "src/conformu/mocks/filter_wheel" "filterwheel/0" "base" "filterwheel-0"
add_entry "src/focuser/" "focuser/0" "base" "focuser-0"
add_entry "src/conformu/mocks/focuser" "focuser/0" "base" "focuser-0"
add_entry "src/observing_conditions/" "observingconditions/0" "base" "observingconditions-0"
add_entry "src/conformu/mocks/observing_conditions" "observingconditions/0" "base" "observingconditions-0"
add_entry "src/rotator/" "rotator/0" "base" "rotator-0"
add_entry "src/conformu/mocks/rotator" "rotator/0" "base" "rotator-0"
# Telescope changes trigger both core and pier jobs
add_entry "src/telescope/" "telescope/0" "telescope-core" "telescope-core"
add_entry "src/conformu/mocks/telescope" "telescope/0" "telescope-core" "telescope-core"
add_entry "src/telescope/" "telescope/0" "telescope-pier" "telescope-pier"
add_entry "src/conformu/mocks/telescope" "telescope/0" "telescope-pier" "telescope-pier"

# Camera changes also need color camera test
if echo "$SEEN" | grep -q "camera-0"; then
  [ -n "$ENTRIES" ] && ENTRIES="${ENTRIES},"
  ENTRIES="${ENTRIES}{\"device\":\"camera/1\",\"settings\":\"base\",\"name\":\"camera-1\"}"
fi

if [ -z "$ENTRIES" ]; then
  echo "any_changed=false" >> "$GITHUB_OUTPUT"
  echo "devices=[]" >> "$GITHUB_OUTPUT"
  echo "No device files changed — skipping ConformU"
else
  echo "any_changed=true" >> "$GITHUB_OUTPUT"
  echo "devices=[${ENTRIES}]" >> "$GITHUB_OUTPUT"
  echo "Devices to test: [${ENTRIES}]"
fi
