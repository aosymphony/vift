#!/usr/bin/env bash
# advise placement.sh — standalone shell form of ../../../specs/run/wf/atomic/advise.placement.yaml.
# Where a new VM or container fits best: every host ranked, each with
# its reasons
# 1 step(s).
# Required (export as environment variables): MEMORY
# Optional (--flag, or environment variable): --workflow, --workload,
# --cpus, --kind, --name, --label, --output, --time-limit, --memory-
# limit
# Generated from the wfen workflow by ao/gen-wf-scripts.py — edit the yaml.

set -euo pipefail

: "${MEMORY:?required — set the MEMORY environment variable}"

WORKFLOW="${WORKFLOW:-wfen}"
WORKLOAD="${WORKLOAD:-wlen}"
CPUS="${CPUS:-}"
KIND="${KIND:-}"
NAME="${NAME:-}"
LABEL="${LABEL:-}"
OUTPUT="${OUTPUT:-text}"
TIME_LIMIT="${TIME_LIMIT:-}"
MEMORY_LIMIT="${MEMORY_LIMIT:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    --workflow) WORKFLOW="$2"; shift 2 ;;
    --workload) WORKLOAD="$2"; shift 2 ;;
    --cpus) CPUS="$2"; shift 2 ;;
    --kind) KIND="$2"; shift 2 ;;
    --name) NAME="$2"; shift 2 ;;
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
${TIME_LIMIT:+timeout ${TIME_LIMIT}} aoex vift advise placement --cpus "${CPUS}" --memory "${MEMORY}" --kind "${KIND}" --name "${NAME}" --label "${LABEL}" --output "${OUTPUT}"

log "advise placement complete."
