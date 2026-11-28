#!/bin/bash
# clr_pick.sh <NN> <agent id>: verify a CLR phase's commits and cherry-pick them onto cl-integrated.
S=/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad
I=/home/iv/dev/space_crystals/.claude/worktrees/cl-integration
NN=$1; B=worktree-agent-$2; W=/home/iv/dev/space_crystals/.claude/worktrees/agent-$2; D=${3:-clr}
base=$(git merge-base $B cl-integrated)
dirty=$(git -C $W status --porcelain | grep -v '^??' | wc -l)
commits=$(git rev-list --reverse $base..$B)
attr=$(for c in $commits; do git log -1 --format=%B $c | grep -cE '^(Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>|Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69)$'; done | tr '\n' ',')
outside=$(git diff --name-only $base $B | grep -vxF -f $S/$D/share_$NN.txt | tr '\n' ' ')
code=$(git diff -U0 $base $B -- '*.rs' | grep -E '^[-+]' | grep -vE '^(\+\+\+|---)' | grep -vE '^[-+]\s*//' | grep -vE '^[-+]\s*$' | wc -l)
echo "${D^^}$NN: commits=$(echo $commits | wc -w) attribution=$attr uncommitted=$dirty outside=[$outside] code-lines=$code $(git diff --shortstat $base $B)"
if [ -n "$outside" ] || [ "$code" != 0 ] || [ "$dirty" != 0 ] || [ -z "$commits" ]; then echo "NOT PICKED"; exit 1; fi
for c in $commits; do git -C $I cherry-pick $c > /dev/null 2>&1 && echo "picked $(git -C $I log -1 --format='%h %s' | cut -c1-80)" || { echo "CONFLICT on $c"; git -C $I cherry-pick --abort; exit 1; }; done
