#!/bin/sh
# A STAND-IN for `aoex` (scenario hosts-and-estates, AO_VIFT_AOEX): the
# inventory's and vvft's answers from files in $STAND_IN, every call recorded
# in $STAND_IN/calls. Never a host, never a platform.
echo "$*" >> "$STAND_IN/calls"
case "$*" in
  'invt list workloads'*) cat "$STAND_IN/workloads.json" ;;
  'invt list capacity'*) cat "$STAND_IN/capacity.json" ;;
  'vvft evacuate host'*) cat "$STAND_IN/evacuate.json" ;;
  'vvft update host'*) echo '{"ok": true}' ;;
  'vift list estates'*) echo '{"estates": [], "hosts": []}' ;;
  *) echo "the stand-in has no answer for: $*" >&2; exit 2 ;;
esac
