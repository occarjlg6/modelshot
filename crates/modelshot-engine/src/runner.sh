#!/bin/sh
# Runs only inside the pinned, disposable Linux image. Verify cgroup v2
# enforcement before even reading the submission. Fail closed on missing controls.
set -eu
[ "$(cat /sys/fs/cgroup/memory.max)" = 805306368 ] || exit 70
[ "$(cat /sys/fs/cgroup/memory.swap.max)" = 0 ] || exit 70
[ "$(cat /sys/fs/cgroup/pids.max)" = 64 ] || exit 70
[ "$(cat /sys/fs/cgroup/cpu.max)" = '100000 100000' ] || exit 70
grep -q '^Seccomp:[[:space:]]*2' /proc/self/status || exit 70
grep -q '^NoNewPrivs:[[:space:]]*1' /proc/self/status || exit 70

cat > candidate.rs
timeout -k 1s 15s rustc --edition 2024 --crate-type bin candidate.rs -o candidate || {
    case $? in
        124|137) exit 43 ;;
        1) exit 41 ;;
        *) exit 70 ;;
    esac
}
printf '%s' "$1" | timeout -k 1s 3s ./candidate || {
    case $? in
        124|137) exit 43 ;;
        *) exit 42 ;;
    esac
}
