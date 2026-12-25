#!/bin/sh
# A STAND-IN for `aoex` (example drain-balance-and-take-back, AO_VIFT_AOEX):
# an estate of three simulated hosts — the inventory's answers from the
# files beside it in $STAND_IN, every call to a member recorded in
# $STAND_IN/calls and answered as done. Never a host, never a platform.
echo "$*" >> "$STAND_IN/calls"
case "$*" in
  'estm list workloads'*) cat "$STAND_IN/workloads.json" ;;
  'estm list capacity'*) cat "$STAND_IN/capacity.json" ;;
  'estm list platforms'*) cat "$STAND_IN/platforms.json" ;;
  v[vc]ft' migrate '*) # refused where $STAND_IN/refuse names the workload's URI (URI|reason)
    while IFS='|' read -r uri why; do case "$*" in *"$uri "*) echo "{\"refused\": \"$why\"}"; exit 1 ;; esac; done < "$STAND_IN/refuse"
    echo '{"ok": true}' ;;
  'vvft update host'*) echo '{"ok": true}' ;;
  'vift list estates'*) echo '{"estates": [], "hosts": []}' ;;
  *) echo "the stand-in has no answer for: $*" >&2; exit 2 ;;
esac
