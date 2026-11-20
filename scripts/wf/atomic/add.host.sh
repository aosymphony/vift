#!/usr/bin/env bash
# add host.sh — standalone shell form of ../../../specs/run/wf/atomic/add.host.yaml.
# Register a host under management: its address, its connections, its
# labels
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --address, --connection, --label, --name, --output, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
ADDRESS="${ADDRESS:-}"
CONNECTION="${CONNECTION:-}"
LABEL="${LABEL:-}"
NAME="${NAME:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --address) ADDRESS="$2"; shift 2 ;;
    --connection) CONNECTION="$2"; shift 2 ;;
    --label) LABEL="$2"; shift 2 ;;
    --name) NAME="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: host"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift add host --address "${ADDRESS}" --connection "${CONNECTION}" --label "${LABEL}" --name "${NAME}" --output "${OUTPUT}"

log "add host complete."
