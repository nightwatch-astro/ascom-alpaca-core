#!/usr/bin/env bash
# Fails when the ConformU results file for $NAME holds errors or issues.
# AXES (ra or dec, set by the telescope-rates legs) names the one rate-offset axis the leg tests.
# The mock accepts a zero write to the other axis, because ConformU's rate-offset sweep writes
# zero to it between steps, so ConformU reports one expected issue in that leg: CanSet<axis>Rate
# is false but a write did not fail. The check drops at most one issue, and only that one, in a
# leg named telescope-rates-<axes>. The reported counts must equal the lists.
set -eu

python3 - <<PYEOF
import json, sys, os
name = os.environ["NAME"]
axes = os.environ.get("AXES", "")
f = f"conformu-{name}.json"
skipped = {"ra": "Declination", "dec": "RightAscension"}.get(axes)
expected = None
if skipped and name == f"telescope-rates-{axes}":
    expected = f"CanSet{skipped}Rate is False but setting {skipped}Rate did not generate an error"
try:
    data = json.load(open(f))
    errors = data.get("ErrorCount", 0)
    reported = data.get("IssueCount", 0)
    issue_list = list(data.get("Issues", []))
    if reported != len(issue_list):
        print(f"::error::ConformU {name}: IssueCount {reported} does not match its {len(issue_list)} listed issues")
        sys.exit(1)
    if errors != len(data.get("Errors", [])):
        print(f"::error::ConformU {name}: ErrorCount {errors} does not match its {len(data.get('Errors', []))} listed errors")
        sys.exit(1)
    for i, issue in enumerate(issue_list):
        if expected is not None and issue["Value"] == expected:
            del issue_list[i]
            break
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
