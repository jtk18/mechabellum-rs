# macOS helpers for driving the game

Small tools used alongside `grounds` on a Mac. None of them is needed for an ordinary run from
Terminal.

Build the two Swift helpers once (Xcode's command line tools); the binaries are ignored by git:

```sh
cd crates/grounds/tools/macos
swiftc -O -o click click.swift
swiftc -O -o cursor cursor.swift
```

- **`click left|right|move X Y`** clicks, right-clicks or moves the mouse at a point given in
  the 2560x1600 reference coordinates `grounds` uses, inside the game's window (letterboxed
  the same way). `click bounds` prints the window's id and bounds. For finding where a button
  is before teaching `grounds` to press it.
- **`cursor [seconds]`** prints the cursor's position once a second. A `grounds` run stops
  when the mouse moves; this shows whether something is moving it.
- **`runner.command` and `gq`** are for a program that lacks macOS's Accessibility and Screen
  Recording permissions, such as an agent host that runs commands for an AI assistant: the
  runner, started in Terminal, runs queued requests with Terminal's permissions. It runs only
  `target/release/grounds` and `click`; anything else is refused.

  ```sh
  open -a Terminal crates/grounds/tools/macos/runner.command   # once
  crates/grounds/tools/macos/gq grounds verify board.txt       # from the other program
  touch ~/.cache/grounds-queue/stop                            # when done
  ```

  `gq` waits for the answer (`GQ_TIMEOUT` seconds, default 600), prints the output, and exits
  with the program's exit code. Arguments go one per line, so pass board code as a file. The
  queue is `~/.cache/grounds-queue`, or `GROUNDS_QUEUE` if set (the same in both). The runner
  stops by itself after 30 idle minutes, and leaves its Terminal window open.

Driving the game takes over the mouse: run these only when nobody else is using the computer.
