#!/usr/bin/env bash
# Fails when the ConformU results file for $NAME holds errors or issues.
# AXES (ra or dec, set by the telescope-rates legs) names the one rate-offset axis the leg
# tests. The mock accepts a zero write to the other axis, because ConformU's rate-offset sweep
# writes zero to it between steps, so ConformU reports that one expected issue: CanSet<axis>Rate
# is false but a write did not fail. It is the only issue the check ignores.
set -eu

python3 - <<PYEOF
import json, sys, os
name = os.environ["NAME"]
skipped = {"ra": "Declination", "dec": "RightAscension"}.get(os.environ.get("AXES", ""))
expected = f"CanSet{skipped}Rate is False but setting {skipped}Rate did not generate an error" if skipped else None
f = f"conformu-{name}.json"
try:
    data = json.load(open(f))
    errors = data.get("ErrorCount", 0)
    issue_list = [i for i in data.get("Issues", []) if i["Value"] != expected]
    issues = len(issue_list)
    print(f"ConformU {name}: {errors} errors, {issues} issues")
    if errors > 0:
        for e in data.get("Errors", []):
            print(f"  ERROR: {e['Key']}: {e['Value']}")
        print(f"::error::ConformU found {errors} conformance errors for {name}")
        sys.exit(1)
    if issues > 0:
        for i in issue_list:
            print(f"  ISSUE: {i['Key']}: {i['Value']}")
        print(f"::error::ConformU found {issues} issues for {name}")
        sys.exit(1)
except Exception as e:
    print(f"::error::Failed to parse results: {e}")
    sys.exit(1)
PYEOF
