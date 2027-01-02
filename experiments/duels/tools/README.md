# Running many duels unattended

Node scripts, no packages; run them from the repo's root. The queue drives the game on Windows.

| Script | Does |
|---|---|
| `gen.mjs` | Writes the experiment files of a set (unit prices and footprints, who meets whom) and `queue.txt`. |
| `gen-techs.mjs` | Writes the sets that compare techs, `anti-air/` and `all-techs/`, and their queues, `queue-anti-air.txt` and `queue-all-techs.txt`. |
| `queue.mjs [file] [--until TIME] [--now]` | Fights every file in the queue, skipping what's done. Starts the game if needed, waits for the charger and for 10 quiet minutes (`--now` starts at once), retries, keeps the computer awake, and closes the game at the end. |
| `watch.sh [seconds]` | Waits on the queue's log and returns when something needs a look. |
| `results.mjs` | Reads the recorded fights, for the other two. |
| `summarize.mjs [folder]` | Puts the results so far into each set's README. |

```sh
cargo build --release -p mechabellum-grounds
node experiments/duels/tools/gen.mjs
node experiments/duels/tools/queue.mjs --until 2027-01-01T10:00
node experiments/duels/tools/summarize.mjs
```

The log and each file's output are in `experiments/duels/results/queue/`. To stop: move the mouse
(it goes on after 10 quiet minutes), or create a file named `stop` there, which ends the queue
after the file at hand. The files it writes are ordinary experiment files ([docs/duels.md](../../../docs/duels.md)).
