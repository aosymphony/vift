#!/usr/bin/env bash
# report estates.sh — standalone shell form of ../../../specs/run/wf/atomic/report.estates.yaml.
# Per estate and host: the VMs, the containers, the capacity given and
# free, the hosts draining or retired
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --estate, --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
ESTATE="${ESTATE:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --estate) ESTATE="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: estates"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift report estates --estate "${ESTATE}" --output "${OUTPUT}"

log "report estates complete."
