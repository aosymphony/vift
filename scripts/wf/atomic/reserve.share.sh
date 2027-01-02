#!/usr/bin/env bash
# reserve share.sh — standalone shell form of ../../../specs/run/wf/atomic/reserve.share.yaml.
# Take a workload's share of a pool before it is made; refused above a
# limit, and then nothing is held
# 1 step(s).
# Required (export as environment variables): WORKLOAD
# Optional (--flag, or environment variable): --workflow, --pool,
# --kind, --cpus, --memory, --storage, --output, --time-limit,
# --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${WORKLOAD:?required — set the WORKLOAD environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
POOL="${POOL:-}"
KIND="${KIND:-}"
CPUS="${CPUS:-}"
MEMORY="${MEMORY:-}"
STORAGE="${STORAGE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --pool) POOL="$2"; shift 2 ;;
    --kind) KIND="$2"; shift 2 ;;
    --cpus) CPUS="$2"; shift 2 ;;
    --memory) MEMORY="$2"; shift 2 ;;
    --storage) STORAGE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: share"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift reserve share --pool "${POOL}" --workload "${WORKLOAD}" --kind "${KIND}" --cpus "${CPUS}" --memory "${MEMORY}" --storage "${STORAGE}" --output "${OUTPUT}"

log "reserve share complete."
