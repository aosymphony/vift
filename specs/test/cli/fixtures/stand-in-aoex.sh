#!/bin/sh
# A STAND-IN for `aoex` (scenarios hosts-and-estates and hosts-and-platforms, AO_VIFT_AOEX): the
# inventory's and the members' answers from files in $STAND_IN, every call recorded
# in $STAND_IN/calls. Never a host, never a platform.
echo "$*" >> "$STAND_IN/calls"
case "$*" in
  'invt list workloads'*) cat "$STAND_IN/workloads.json" ;;
  'invt list capacity'*) cat "$STAND_IN/capacity.json" ;;
  'invt list platforms'*) cat "$STAND_IN/platforms.json" ;;
  'vvft evacuate host'*) cat "$STAND_IN/evacuate.json" ;;
  'vvft update host'*) echo '{"ok": true}' ;;
  'vvft list events'*) cat "$STAND_IN/vvft-events.json" 2> /dev/null || { echo 'vvft is not installed here' >&2; exit 1; } ;;
  'vcft list events'*) cat "$STAND_IN/vcft-events.json" 2> /dev/null || { echo 'vcft is not installed here' >&2; exit 1; } ;;
  'vift list estates'*) echo '{"estates": [], "hosts": []}' ;;
  *) echo "the stand-in has no answer for: $*" >&2; exit 2 ;;
esac
