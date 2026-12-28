#!/bin/sh
# A stand-in of the notifier (AO_NOTIFY_BIN): every notice it is sent is one
# line of $STAND_IN/told; it answers as ntfr does when no route takes it.
echo "$*" >> "${STAND_IN:?}/told"
echo '{"delivered":[]}'
