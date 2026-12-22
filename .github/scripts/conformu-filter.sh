#!/usr/bin/env bash
# Picks the ConformU device tests to run. It writes devices and any_changed to $GITHUB_OUTPUT.
#
# CONFORMU_MODE selects the set:
#   all       every device leg, including telescope-pier (7 minute meridian wait). The nightly
#             run, a release PR (the release gate), the ci:heavy label and a manual dispatch use
#             it; it reads no diff.
#   queue     every device leg except telescope-pier, whatever changed; it reads no diff. The
#             merge queue uses it, so a queued change waits for the 3 minute legs, not the
#             10 minute pier leg. The release gate and the nightly run still certify pier.
#   affected  the legs a pull request touches, and never telescope-pier. Run it in a checkout of
#             the pull request merge commit with depth 2.
set -eu

MODE="${CONFORMU_MODE:?set CONFORMU_MODE to all, queue or affected}"

# Each matrix entry: {"device": "type/num", "settings": "file", "name": "label"}
# GitHub starts matrix legs in the order listed and queues the rest when the runners are busy, so
# the longest legs come first: pier (7 minute meridian wait), then the rates, motion and slew
# legs, then dome and the cameras, then the short legs. From run 50910555980 (job time with the
# build): rates 5.5 minutes before the split, motion 3.3, slew 2.9, dome 2.9, camera 2.3, the rest
# about 1 to 1.5.
# Telescope is split into six parallel legs, each on its own harness. Every leg reads the
# properties, because ConformU takes the Can* values the method tests need from that phase. The
# rates, motion, pulse-guide and slew legs run the checks of the old telescope-core leg between them:
#   telescope-rates-ra   the RightAscensionRate offset writes (16 steps of 8 s, about 2 minutes)
#   telescope-rates-dec  the DeclinationRate offset writes (the same)
#                        ConformU tests both axes in one run and cannot select one, so each leg
#                        starts the harness with CONFORMU_TELESCOPE_RATE_AXES (the axes field):
#                        the mock then reports CanSet…Rate false for the other axis and ConformU
#                        skips that axis's sweep.
#   telescope-motion  CanMoveAxis, park, AbortSlew, AxisRate, FindHome, MoveAxis
#   telescope-pulseguide  PulseGuide (16 steps of 5 s, in four directions at four positions)
#   telescope-slew    slew and sync tests, and the performance tests
#   telescope-pier    SideOfPier and the 7-minute meridian wait
# Pier runs only in `all` mode, in parallel with the other legs.
PIER_ENTRY='{"device":"telescope/0","settings":"telescope-pier","name":"telescope-pier"},'
CORE_ENTRIES='{"device":"telescope/0","settings":"telescope-rates","name":"telescope-rates-dec","axes":"dec"},{"device":"telescope/0","settings":"telescope-rates","name":"telescope-rates-ra","axes":"ra"},{"device":"telescope/0","settings":"telescope-motion","name":"telescope-motion"},{"device":"telescope/0","settings":"telescope-pulseguide","name":"telescope-pulseguide"},{"device":"telescope/0","settings":"telescope-slew","name":"telescope-slew"},{"device":"dome/0","settings":"base","name":"dome-0"},{"device":"camera/0","settings":"base","name":"camera-0"},{"device":"camera/1","settings":"base","name":"camera-1"},{"device":"safetymonitor/0","settings":"base","name":"safetymonitor-0"},{"device":"switch/0","settings":"base","name":"switch-0"},{"device":"covercalibrator/0","settings":"base","name":"covercalibrator-0"},{"device":"filterwheel/0","settings":"base","name":"filterwheel-0"},{"device":"focuser/0","settings":"base","name":"focuser-0"},{"device":"observingconditions/0","settings":"base","name":"observingconditions-0"},{"device":"rotator/0","settings":"base","name":"rotator-0"}'

case "$MODE" in
  all)
    echo "devices=[${PIER_ENTRY}${CORE_ENTRIES}]" >> "$GITHUB_OUTPUT"
    echo "any_changed=true" >> "$GITHUB_OUTPUT"
    echo "Mode all: every device leg, pier included"
    exit 0
    ;;
  queue)
    echo "devices=[${CORE_ENTRIES}]" >> "$GITHUB_OUTPUT"
    echo "any_changed=true" >> "$GITHUB_OUTPUT"
    echo "Mode queue: every device leg except pier"
    exit 0
    ;;
  affected) ;;
  *) echo "CONFORMU_MODE must be all, queue or affected, got: $MODE" >&2; exit 1 ;;
esac

ALL_ENTRIES="[${CORE_ENTRIES}]"

# The planner compares the pull request merge commit with its first parent. Do the same.
BASE="HEAD^1"

# Get changed files (fallback to full run if diff fails or returns empty)
CHANGED=$(git diff --no-renames --name-only "$BASE" HEAD 2>/dev/null) || CHANGED="FULL_RUN"
if [ -z "$CHANGED" ]; then
  CHANGED="FULL_RUN"
fi
echo "Changed files: $CHANGED"

all_but_pier() {
  echo "devices=$ALL_ENTRIES" >> "$GITHUB_OUTPUT"
  echo "any_changed=true" >> "$GITHUB_OUTPUT"
  echo "$1 — testing every leg except pier"
  exit 0
}

# Paths that cannot change a device test, by exact name or a narrow glob: documentation, the
# crate's own tests, the release-please files and the CI files that do not feed this workflow.
# Any other path, including one nobody has seen yet (src/new-format.md, .github/new-input.bin, a
# changed ci.yml or ci-lanes.yml, the harness, Cargo.toml), is not listed, so it falls through
# to the unmapped rule below and runs every leg except pier. Keep this list equal to the
# exclusions of the conformu lane in .github/ci-lanes.yml.
IGNORED='^(README\.md|CHANGELOG\.md|CLA\.md|CONTRIBUTING\.md|LICENSE|docs/architecture\.md|release-please-config\.json|\.release-please-manifest\.json)$'
IGNORED="$IGNORED|^tests/(common/)?[^/]+\.rs\$|^tests/fixtures/(AlpacaDeviceAPI_v1|AlpacaManagementAPI_v1)\.yaml\$"
IGNORED="$IGNORED|^\.github/(CODEOWNERS|pull_request_template\.md|renovate\.json5|release-families\.yml)\$"
IGNORED="$IGNORED|^\.github/ISSUE_TEMPLATE/[^/]+\.yml\$"
IGNORED="$IGNORED|^\.github/workflows/(codeql|nightly|publish-dry-run|release)\.yml\$"

# A device path selects its legs. The harness builds from the whole crate, so a path that maps to
# no device (shared modules, mocks/mod.rs, the harness, Cargo.toml, a new build.rs, ...) selects
# every leg except pier. A mock matches at a file or directory boundary, so mocks/camera_extra.rs
# does not count as the camera mock.
DEVICES='safety_monitor|camera|switch|cover_calibrator|dome|filter_wheel|focuser|observing_conditions|rotator|telescope'
DEVICE_PATHS="^src/($DEVICES)/|^src/conformu/mocks/($DEVICES)(/|\.rs\$)"

if echo "$CHANGED" | grep -q "^FULL_RUN$"; then
  all_but_pier "No usable diff"
fi

SCOPED=$(echo "$CHANGED" | grep -Ev "$IGNORED" || true)
UNMAPPED=$(echo "$SCOPED" | grep -Ev "$DEVICE_PATHS" | grep -v '^$' || true)
if [ -n "$UNMAPPED" ]; then
  echo "No device owns: $UNMAPPED"
  all_but_pier "Shared or unmapped files changed"
fi
CHANGED="$SCOPED"

# Map file paths to device entries, longest legs first (see the order of CORE_ENTRIES).
ENTRIES=""
SEEN=""

# Adds the leg when a changed path is in the device's source directory or is its mock.
add_entry() {
  local module="$1" device="$2" settings="$3" name="$4" axes="${5:-}"
  if echo "$CHANGED" | grep -Eq "^src/${module}/|^src/conformu/mocks/${module}(/|\.rs\$)"; then
    if ! echo "$SEEN" | grep -q "$name"; then
      [ -n "$ENTRIES" ] && ENTRIES="${ENTRIES},"
      ENTRIES="${ENTRIES}{\"device\":\"${device}\",\"settings\":\"${settings}\",\"name\":\"${name}\""
      [ -n "$axes" ] && ENTRIES="${ENTRIES},\"axes\":\"${axes}\""
      ENTRIES="${ENTRIES}}"
      SEEN="${SEEN} ${name}"
    fi
  fi
}

# A telescope change runs the rates, motion, pulse-guide and slew legs. The pier leg waits 7 minutes for the
# meridian, so it runs in `all` mode only.
add_entry "telescope" "telescope/0" "telescope-rates" "telescope-rates-dec" "dec"
add_entry "telescope" "telescope/0" "telescope-rates" "telescope-rates-ra" "ra"
add_entry "telescope" "telescope/0" "telescope-motion" "telescope-motion"
add_entry "telescope" "telescope/0" "telescope-pulseguide" "telescope-pulseguide"
add_entry "telescope" "telescope/0" "telescope-slew" "telescope-slew"
add_entry "dome" "dome/0" "base" "dome-0"
add_entry "camera" "camera/0" "base" "camera-0"
add_entry "safety_monitor" "safetymonitor/0" "base" "safetymonitor-0"
add_entry "switch" "switch/0" "base" "switch-0"
add_entry "cover_calibrator" "covercalibrator/0" "base" "covercalibrator-0"
add_entry "filter_wheel" "filterwheel/0" "base" "filterwheel-0"
add_entry "focuser" "focuser/0" "base" "focuser-0"
add_entry "observing_conditions" "observingconditions/0" "base" "observingconditions-0"
add_entry "rotator" "rotator/0" "base" "rotator-0"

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
