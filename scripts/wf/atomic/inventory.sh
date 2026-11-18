#!/usr/bin/env bash
# inventory.sh — standalone shell form of ../../../specs/run/wf/atomic/inventory.yaml.
# Every VM and container on the registered platforms, live
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --host, --kind, --label, --output, --owner, --state, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
HOST="${HOST:-}"
KIND="${KIND:-}"
LABEL="${LABEL:-}"
OUTPUT="${OUTPUT:-text}"
OWNER="${OWNER:-}"
STATE="${STATE:-}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --kind) KIND="$2"; shift 2 ;;
    --label) LABEL="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --owner) OWNER="$2"; shift 2 ;;
    --state) STATE="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: inventory"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift inventory --host "${HOST}" --kind "${KIND}" --label "${LABEL}" --output "${OUTPUT}" --owner "${OWNER}" --state "${STATE}"

log "inventory complete."
