#!/usr/bin/env bash
# check placement.sh — standalone shell form of ../../../specs/run/wf/atomic/check.placement.yaml.
# Check that every placement rule holds where everything runs now — or
# would hold for a new workload on a host; exit 1 when a must rule
# does not
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --kind, --host, --label, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-}"
KIND="${KIND:-}"
HOST="${HOST:-}"
LABEL="${LABEL:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --kind) KIND="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --label) LABEL="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: placement"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift check placement --workload "${WORKLOAD}" --kind "${KIND}" --host "${HOST}" --label "${LABEL}" --output "${OUTPUT}"

log "check placement complete."
