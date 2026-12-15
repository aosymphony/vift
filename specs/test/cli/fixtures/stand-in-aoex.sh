#!/bin/sh
# A STAND-IN for `aoex` (scenarios hosts-and-estates and hosts-and-platforms, AO_VIFT_AOEX): the
# inventory's, the members' and uasm's answers from files in $STAND_IN, every call recorded
# in $STAND_IN/calls. Never a host, never a platform.
echo "$*" >> "$STAND_IN/calls"
case "$*" in
  'invt list workloads'*) cat "$STAND_IN/workloads.json" ;;
  'invt list capacity'*) cat "$STAND_IN/capacity.json" ;;
  'invt list platforms'*) cat "$STAND_IN/platforms.json" ;;
  v[vc]ft' migrate '*) # refused where $STAND_IN/refuse names the workload's URI (URI|reason)
    while IFS='|' read -r uri why; do case "$*" in *"$uri "*) echo "{\"refused\": \"$why\"}"; exit 1 ;; esac; done < "$STAND_IN/refuse"
    echo '{"ok": true}' ;;
  'vvft update host'*) echo '{"ok": true}' ;;
  'vvft list events'*) cat "$STAND_IN/vvft-events.json" 2> /dev/null || { echo 'vvft is not installed here' >&2; exit 1; } ;;
  'vcft list events'*) cat "$STAND_IN/vcft-events.json" 2> /dev/null || { echo 'vcft is not installed here' >&2; exit 1; } ;;
  'uasm show --code dc:kvm1-u12 '*|'uasm show --serial Supermicro:S1 '*|'uasm show --id 7f3a9c2e1b4d '*|'uasm show --id 7f3a9c2e1b4d5e6f '*) cat "$STAND_IN/asset.json" ;;
  'uasm show'*) echo 'UASM1101E no asset answers to that' >&2; exit 1 ;;
  'vift list estates'*) echo '{"estates": [], "hosts": []}' ;;
  *) echo "the stand-in has no answer for: $*" >&2; exit 2 ;;
esac
