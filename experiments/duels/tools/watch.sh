#!/bin/sh
# watch.sh [seconds]: waits on queue.mjs's log and ends, printing its tail, when a fight fails, the
# queue waits (mouse, charger) or ends, nothing has finished for 100 minutes, or time is up.
Q=experiments/duels/results/queue/log.txt
bad() { grep -cE 'FAILED|waiting|STILL OPEN' "$Q"; }
start=$(date +%s); last=$start; b=$(bad); n=$(wc -l < "$Q"); why=checkpoint
while [ $(($(date +%s) - start)) -lt "${1:-6900}" ]; do
  sleep 20
  m=$(wc -l < "$Q"); [ "$m" != "$n" ] && { n=$m; last=$(date +%s); }
  [ "$(bad)" -gt "$b" ] && { why=PROBLEM; break; }
  tail -1 "$Q" | grep -q 'queue done' && { why=END; break; }
  [ $(($(date +%s) - last)) -gt 6000 ] && { why=STALL; break; }
done
echo "$why"; date; tail -25 "$Q"
