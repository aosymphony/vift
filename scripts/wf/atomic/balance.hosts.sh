#!/usr/bin/env bash
# balance hosts.sh — standalone shell form of ../../../specs/run/wf/atomic/balance.hosts.yaml.
# Move workloads until the placement rules hold and no host is much
# more loaded than another
# 1 step(s).
# Optional (--flag, or environment variable): --workflow, --workload,
# --host, --kind, --limit, --threshold, --copy-storage, --dry-run,
# --output, --time-limit, --memory-limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
HOST="${HOST:-}"
KIND="${KIND:-}"
LIMIT="${LIMIT:-}"
THRESHOLD="${THRESHOLD:-}"
COPY_STORAGE="${COPY_STORAGE:-false}"
DRY_RUN="${DRY_RUN:-false}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --host) HOST="$2"; shift 2 ;;
    --kind) KIND="$2"; shift 2 ;;
    --limit) LIMIT="$2"; shift 2 ;;
    --threshold) THRESHOLD="$2"; shift 2 ;;
    --copy-storage) COPY_STORAGE="$2"; shift 2 ;;
    --dry-run) DRY_RUN="$2"; shift 2 ;;
    --output) OUTPUT="$2"; shift 2 ;;
    --time-limit) TIME_LIMIT="$2"; shift 2 ;;
    --memory-limit) MEMORY_LIMIT="$2"; shift 2 ;;
    -h | --help) grep "^# " "$0" | sed "s/^# //"; exit 0 ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
done

log() { printf '[%s] %s\n' "$(date -u +%FT%TZ)" "$*" >&2; }

log "Step 1/1: hosts"
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift balance hosts --host "${HOST}" --kind "${KIND}" --limit "${LIMIT}" --threshold "${THRESHOLD}" --copy-storage "${COPY_STORAGE}" --dry-run "${DRY_RUN}" --output "${OUTPUT}"

log "balance hosts complete."
