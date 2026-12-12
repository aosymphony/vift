#!/usr/bin/env bash
# kinds: functional
# tests: add host, update host, remove host, drain host, list hosts, show host, events, inventory, list platforms
# needs: aoex and aoex usrm beside aoex-vift (the accounts of the case's own estate)
# ONE PERMISSION PER OPERATION, asked before anything is done — in an
# estate of the case's own that enforces the access check (AO_ACCESS_CLI),
# with accounts of its own (aoex usrm). A viewer reads (list hosts, show
# host, events, inventory, list platforms) and is refused add host, update
# host and remove host (configure) and drain host (operate) with exit 3, in
# either syntax order, the register unchanged and neither the inventory nor
# a member asked; an operator is refused add host too — registering a host
# is configure, not operate; the administrator registers and removes the
# host. A script, not a workflow: a workflow's step is admitted by its
# run, not by the account of the call. Against a stand-in of the inventory
# and the members (fixtures/stand-in-aoex.sh). Skips (77) without aoex or
# aoex usrm.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
bin="${AO_VIFT_BIN:-}"
for c in ${CARGO_TARGET_DIR:+"$CARGO_TARGET_DIR/debug/aoex-vift"} "$root/target/debug/aoex-vift"; do
    [ -n "$bin" ] || { [ -x "$c" ] && bin="$c"; } || true
done
[ -n "$bin" ] || { echo "SKIP: aoex-vift is not built"; exit 77; }
export PATH="$(dirname "$bin"):$PATH"
command -v aoex > /dev/null && command -v aoex-usrm > /dev/null || { echo "SKIP: aoex (aoex usrm) is not on PATH"; exit 77; }
tmp="${CASE_TMP:-$(mktemp -d)}"
work="$tmp/work"
export AO_DATA="$tmp/ao-data" AO_HOME="$tmp/ao-home" HOME="$tmp/user"
export AO_SESSION_FILE="$tmp/no-session" AO_USERS_FILE="$tmp/ao/users.toml" AO_ROLES_FILE="$tmp/no-roles.yaml" AO_ACCESS_CLI=enforce
export STAND_IN="$work" AO_VIFT_AOEX="$here/fixtures/stand-in-aoex.sh"
unset AO_SESSION AO_DRY_RUN
mkdir -p "$AO_DATA" "$AO_HOME" "$HOME" "$work" "$tmp/ao"
cd "$tmp"
echo '{"platforms":[]}' > "$work/platforms.json"
echo '{"workloads":[]}' > "$work/workloads.json"
echo '{"events":[]}' > "$work/vvft-events.json"
echo '{"events":[]}' > "$work/vcft-events.json"

aoex usrm define login-policy --factors 1 > /dev/null
printf 'Admin-pass-1\n' | aoex usrm add local-account --user admin --password-stdin > /dev/null
token() { printf '%s\n' "$2" | aoex usrm login --user "$1" --password-stdin --print-token 2> /dev/null | sed -n 's/^export AO_SESSION=//p'; }
admin="$(token admin Admin-pass-1)"
printf 'Viewer-pass-1\n' | AO_SESSION="$admin" aoex usrm add local-account --user vera --account-role viewer --password-stdin > /dev/null
printf 'Operator-pass-1\n' | AO_SESSION="$admin" aoex usrm add local-account --user olga --account-role operator --password-stdin > /dev/null
vera="$(token vera Viewer-pass-1)"; olga="$(token olga Operator-pass-1)"
test -n "$admin" && test -n "$vera" && test -n "$olga"

# the administrator registers a host
AO_SESSION="$admin" "$bin" add host --name kvm1 --label env=prod > "$work/add.txt" 2>&1
# what a viewer reads
for c in "list hosts" "show host --name kvm1" "events" "inventory" "list platforms"; do
    AO_SESSION="$vera" "$bin" $c > "$work/read.txt" 2>&1 || { echo "rights.sh: a viewer could not $c" >&2; cat "$work/read.txt" >&2; exit 1; }
done
# what a viewer never does — exit 3, the permission named, nothing asked, nothing changed
: > "$work/calls"
refused() { # <session> <permission> <command…>
    local s="$1" p="$2" rc=0; shift 2
    AO_SESSION="$s" "$bin" "$@" > "$work/refused.txt" 2>&1 || rc=$?
    test "$rc" = 3 || { echo "rights.sh: $* ended $rc" >&2; cat "$work/refused.txt" >&2; exit 1; }
    grep -q "does not hold the $p permission" "$work/refused.txt"
}
refused "$vera" configure add host --name kvm2
refused "$vera" configure host add --name kvm2
refused "$vera" configure update host --name kvm1 --label env=test
refused "$vera" configure remove host --name kvm1 --force
refused "$vera" operate drain host --name kvm1
# registering a host is configure, not operate: the operator is refused too
refused "$olga" configure add host --name kvm2
AO_SESSION="$olga" "$bin" list hosts > /dev/null 2>&1
test ! -s "$work/calls" || { echo "rights.sh: the inventory or a member was asked for a refused call" >&2; cat "$work/calls" >&2; exit 1; }
AO_SESSION="$admin" "$bin" list hosts --output json > "$work/hosts.json" 2> /dev/null
test "$(jq -r '[.hosts[] | "\(.name)|\(.labels.env)"] | join(",")' "$work/hosts.json")" = 'kvm1|prod'
# the administrator removes the host
AO_SESSION="$admin" "$bin" remove host --name kvm1 > "$work/remove.txt" 2>&1
AO_SESSION="$admin" "$bin" list hosts 2> /dev/null | grep -q 'no host under management'
echo "rights: ok"
