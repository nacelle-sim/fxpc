#!/usr/bin/env bash
# Run one agy brief headlessly with the standard prompt (PROTOCOL.md, "Invocation"), then print the
# outcome and the safety check. Usage, from anywhere:  orchestration/run.sh 001-upstream-license-inventory [model]
set -u
cd "$(dirname "$0")/.." || exit 1
n="${1:?usage: orchestration/run.sh NNN-slug [model]}"
model="${2:-gemini-3.1-pro-high}"
[ -f "orchestration/tasks/$n.md" ] || { echo "no brief orchestration/tasks/$n.md"; exit 1; }

prompt="Read orchestration/PROTOCOL.md, section 'Rules for agy', and orchestration/tasks/$n.md, then carry out the task exactly. Hard limits for this headless run: create the report file first and update it after each question. Run one simple command at a time, using only rg, grep, wc, sort, uniq, head, tail, cat, sed -n, ls, du, stat, file, cut, tr, basename, dirname, diff, echo, printf (pipes between these are fine). sed only as sed -n '<range>p' (no s/// edits; use rg -r, cut or tr instead). For rg without file names use -I, never -h (-h prints help). Never use xargs, find, git, awk, python, for/while loops, \$(...) substitution, heredocs, > or >> redirection, or scripts: any of these is denied and ends the run immediately."

start=$(date +%s)
agy -p "$prompt" --model "$model" --output-format json --print-timeout 30m \
  > "orchestration/logs/$n.json" 2> "orchestration/logs/$n.stderr.txt"
echo "== $n: exit=$? elapsed=$(( $(date +%s) - start ))s"
ls -la "orchestration/reports/$n.md" 2>&1
cat "orchestration/logs/$n.stderr.txt"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print("status:", d.get("status"), "| conversation:", d.get("conversation_id"), "| denied:", d.get("denied_actions"), "| tokens:", d.get("usage",{}).get("total_tokens"), "| secs:", round(d.get("duration_seconds",0)))' "orchestration/logs/$n.json"
echo "== safety check"
git status --short
for r in fbw-aircraft helpful-repos/*; do echo "-- $r"; git -C "$r" status --short; done
