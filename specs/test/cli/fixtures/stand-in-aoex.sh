#!/bin/sh
# A STAND-IN for `aoex` (scenarios hosts-and-estates and hosts-and-platforms, AO_VIFT_AOEX): the
# inventory's, the members' and asum's answers from files in $STAND_IN, every call recorded
# in $STAND_IN/calls. Never a host, never a platform.
echo "$*" >> "$STAND_IN/calls"
case "$*" in
  'estm list workloads'*) cat "$STAND_IN/workloads.json" ;;
  'estm list capacity'*) cat "$STAND_IN/capacity.json" ;;
  'estm list platforms'*) cat "$STAND_IN/platforms.json" ;;
  v[vc]ft' migrate '*) # refused where $STAND_IN/refuse names the workload's URI (URI|reason)
    while IFS='|' read -r uri why; do case "$*" in *"$uri "*) echo "{\"refused\": \"$why\"}"; exit 1 ;; esac; done < "$STAND_IN/refuse"
    echo '{"ok": true}' ;;
  # a desired state: what the members list, and a call they refuse where $STAND_IN/refuse-calls names a part of it (part|reason)
  'vvft list vms'*) cat "$STAND_IN/vms.json" ;;
  'vvft show vm'*) cat "$STAND_IN/shown.json" 2> /dev/null || { echo 'the platform gave no answer' >&2; exit 1; } ;;
  'vvft show volume'*) echo '{"capacity": 10737418240}' ;;
  'vcft list containers'*) cat "$STAND_IN/containers.json" ;;
  v[vc]ft' create vm '*|v[vc]ft' create container '*|v[vc]ft' update vm '*|v[vc]ft' update container '*|v[vc]ft' start '*|v[vc]ft' stop '*|v[vc]ft' delete '*)
    [ -e "$STAND_IN/refuse-calls" ] && while IFS='|' read -r part why || [ -n "$part" ]; do case "$*" in *"$part"*) echo "$why" >&2; exit 3 ;; esac; done < "$STAND_IN/refuse-calls"
    echo '{"ok": true}' ;;
  'vvft update host'*) echo '{"ok": true}' ;;
  'vvft watch events --platform pve://'*) echo 'VVFT1042E only a libvirt platform is followed; the event log of pve is not read' >&2; exit 1 ;;
  v[vc]ft' watch events '*) sleep 1 ;;
  # onboarding: the discovery, the members' registration and probe, monitoring's register
  'disc discover connections ssh'*) [ -e "$STAND_IN/discover-fails" ] && { echo 'DISC1203E ssh: the host does not take the key' >&2; exit 1; }; echo '{"host": "kvm1", "services": 3, "applied": true}' ;;
  'vvft add platform'*|'vcft add engine'*) echo '{"ok": true}' ;;
  'vvft probe platform'*) echo "{\"platforms\": [{\"platform\": \"$5\", \"state\": \"$(cat "$STAND_IN/vm-platform-state" 2> /dev/null || echo running)\"}]}" ;;
  'vcft probe engine'*) echo "{\"engines\": [{\"engine\": \"$5\", \"state\": \"running\"}]}" ;;
  'disc export moni'*) echo '4 row(s) written' ;;
  'vvft list events'*) cat "$STAND_IN/vvft-events.json" 2> /dev/null || { echo 'vvft is not installed here' >&2; exit 1; } ;;
  'vcft list events'*) cat "$STAND_IN/vcft-events.json" 2> /dev/null || { echo 'vcft is not installed here' >&2; exit 1; } ;;
  'asum show --code dc:kvm1-u12 '*|'asum show --serial Supermicro:S1 '*|'asum show --id 7f3a9c2e1b4d '*|'asum show --id 7f3a9c2e1b4d5e6f '*) cat "$STAND_IN/asset.json" ;;
  'asum show'*) echo 'ASUM1101E no asset answers to that' >&2; exit 1 ;;
  'vift list estates'*) echo '{"estates": [], "hosts": []}' ;;
  *) echo "the stand-in has no answer for: $*" >&2; exit 2 ;;
esac
