#!/bin/sh
# The host's memory, kept: every two seconds, each process of this worktree's EinAf (its command line names
# PATTERN) whose resident memory passes LIMIT_KB (12 GB by default) is killed, and a line appended to LOG: the time,
# the pid, its resident memory and its command line. Run beside a plan's runs (run.sh starts and stops it), as
# S2.2f.3 did after one of its runs reached 26 GB of the host's 32 (E-134).
#
#   sh watchdog.sh LOG PATTERN &
LOG=${1:?the log}
PATTERN=${2:?what the command line names}
LIMIT_KB=${LIMIT_KB:-12582912}
while :; do
    for pid in $(pgrep -f "$PATTERN"); do
        rss=$(awk '/^VmRSS:/ {print $2}' "/proc/$pid/status" 2>/dev/null)
        [ -n "$rss" ] || continue
        if [ "$rss" -gt "$LIMIT_KB" ]; then
            cmd=$(tr '\0' ' ' < "/proc/$pid/cmdline" 2>/dev/null)
            if kill -9 "$pid" 2>/dev/null; then
                printf '%s\tkilled\t%s\t%s kB\t%s\n' "$(date +%FT%T)" "$pid" "$rss" "$cmd" >> "$LOG"
            fi
        fi
    done
    sleep 2
done
