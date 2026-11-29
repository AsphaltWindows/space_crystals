#!/usr/bin/env bash
# Usage: perfab.sh <cpu> <rounds> <binA> <binB> <test>... : interleaved A/B pinned to one CPU. The figure per run: movement_perf's
# mean; nav_perf::library's sum of the cases' avg us; otherwise the sum of the multi-tick phases' means (ms): the "whole tick"
# lines (named phases too), or the lines of more than 10 ticks giving a whole tick's mean: "N ticks, mean X ms ... per
# whole sim tick" (or "N ticks: mean"), "N ticks; whole tick mean X ms".
C=${1:?cpu}; R=${2:?rounds}; A=${3:?A}; B=${4:?B}; shift 4
fig() {
  local o; o=$(taskset -c "$C" "$1" --ignored --exact "$2" --nocapture --test-threads 1 2>&1)
  case $2 in
    movement_perf*) echo "$o" | grep -oE 'mean [0-9.]+ ms' | head -1 | awk '{print $2}' ;;
    nav_perf::library*) echo "$o" | awk -F'|' '/^\| [A-Z]/ && $6 ~ /[0-9]/ {s+=$6} END{print s}' ;;
    *) echo "$o" | python3 -c '
import re, sys
s = 0.0
for line in sys.stdin:
    m = re.search(r"^\s*whole tick.*?mean\s+([0-9.]+) ms.*?worst\s+([0-9.]+) ms", line)
    if m:
        s += float(m.group(1)) if m.group(1) != m.group(2) else 0.0
        continue
    m = re.search(r"(\d+) ticks[,:;]\s+(?:whole tick\s+)?mean\s+([0-9.]+) ms", line)
    if m and "whole" in line and int(m.group(1)) > 10:
        s += float(m.group(2))
print(round(s, 4))' ;;
  esac
}
out=$(for t in "$@"; do for i in $(seq "$R"); do for side in A B; do
  bin=$A; [ "$side" = B ] && bin=$B; echo "$t $side $(fig "$bin" "$t")"; done; done; done)
echo "$out" > "${PERFAB_LOG:-/dev/null}"
echo "$out" | awk '{s[$1" "$2]+=$3; n[$1" "$2]++} END{for (k in s) print k, s[k]/n[k]}' | sort | awk '{v[$2]=$3; if ($2=="B") printf "%-62s A %9.4f  B %9.4f  %+.1f%%\n", $1, v["A"], v["B"], (v["A"]>0 ? (v["B"]/v["A"]-1)*100 : 0)}'
uptime
