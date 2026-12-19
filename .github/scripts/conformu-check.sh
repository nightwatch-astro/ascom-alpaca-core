#!/usr/bin/env bash
# Fails when the ConformU results file for $NAME holds errors or issues.
set -eu

python3 - <<PYEOF
import json, sys, os
name = os.environ["NAME"]
f = f"conformu-{name}.json"
try:
    data = json.load(open(f))
    errors = data.get("ErrorCount", 0)
    issues = data.get("IssueCount", 0)
    print(f"ConformU {name}: {errors} errors, {issues} issues")
    if errors > 0:
        for e in data.get("Errors", []):
            print(f"  ERROR: {e['Key']}: {e['Value']}")
        print(f"::error::ConformU found {errors} conformance errors for {name}")
        sys.exit(1)
    if issues > 0:
        for i in data.get("Issues", []):
            print(f"  ISSUE: {i['Key']}: {i['Value']}")
        print(f"::error::ConformU found {issues} issues for {name}")
        sys.exit(1)
except Exception as e:
    print(f"::error::Failed to parse results: {e}")
    sys.exit(1)
PYEOF
