#!/usr/bin/env bash
# Runs one ConformU device leg against its own fresh harness and fails when the leg finds errors or
# issues. A conformu job calls it once per leg of its group, so each leg is a step with the leg's
# name. Needs HARNESS_BIN (the built harness), NAME, DEVICE and SETTINGS in the environment; AXES
# (ra, dec or empty) goes to the harness as CONFORMU_TELESCOPE_RATE_AXES: the telescope-rates legs
# each test one rate-offset axis, and empty leaves both writable. ConformU must be on PATH.
set -eu

CONFORMU_TELESCOPE_RATE_AXES="${AXES:-}" "$HARNESS_BIN" &
harness=$!

# The next leg binds the same port, so the harness must be gone before this script ends.
stop_harness() {
  kill "$harness" 2>/dev/null || true
  wait "$harness" 2>/dev/null || true
}
trap stop_harness EXIT

# Poll for up to 30 s instead of a fixed sleep.
started=false
for _ in $(seq 1 60); do
  if curl -sf http://127.0.0.1:32888/management/apiversions > /dev/null; then
    started=true
    break
  fi
  kill -0 "$harness" 2>/dev/null || break
  sleep 0.5
done
if [ "$started" != true ]; then
  echo "::error::Harness failed to start for $NAME"
  exit 1
fi

bash .github/scripts/conformu-prepare.sh

# ConformU exits nonzero on findings; the check below reads the results file and decides.
conformu conformance-settings \
  --settingsfile "conformu-${NAME}-settings.json" \
  --resultsfile "conformu-${NAME}.json" \
  --logfilename "conformu-${NAME}.log" \
  || true

stop_harness
bash .github/scripts/conformu-check.sh
