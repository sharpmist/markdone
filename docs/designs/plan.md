# Start the day with `t plan`

*   **Author:** sharpmist
*   **Status:** Proposed
*   **Date:** 2026-12-05
*   **Issue:** #34

--------------------------------------------------------------------------------

## Overview

Add `t plan`, run at the start of the day: it empties Today into Later, keeping only the items you
choose. `t list` reminds you when Today hasn't been planned today. `t today` and `t later` take
several item numbers, so items can be moved back in one command.

## The Problem

Today fills up and stays full. Unfinished items roll into the next day without anyone deciding
they still belong there, so Today stops being a plan for the day. Clearing it by hand takes one
`t later` per item, and nothing reminds you to do it.

## Goals

- One command starts the day: every Today item either stays because you chose it, or moves to
  Later.
- A reminder when Today hasn't been planned since the last day you planned it, whatever the
  calendar says (weekends and holidays don't matter).
- `t plan` is one change: one `t undo` reverses it.
- Works without fzf and from scripts, with no prompt.
- No change to the list's Markdown format.

## Non-Goals

- Changing the list on its own when the date changes. `t` only changes a list when you run a
  command that changes it (tidying aside); an automatic rollover would surprise people, scripts
  and agents reading `t list --json`, and would take the single undo slot.
- Tracking which items moved, or how long an item has been in Today.
- Planning several lists at once. `t plan` works on the current list, or the one `@<list>` names.

## Open Questions

1. Should the reminder be possible to turn off (a `TODO_*` setting) for people who never plan?
   It is on by default; this design adds no setting.
2. Should `t plan` also offer Later's items, unselected, so you can pull them into Today in the
   same step?

## Critical User Journeys (CUJs)

### CUJ 1: Monday morning

*   **Given**: Friday's Today still has four items; the list was last planned on Friday.
*   **When**: The person runs `t` on Monday.
*   **Then**: After the list, stderr shows `Today was last planned on 2026-12-04. Run t plan to
    start the day.`
*   **When**: They run `t plan`; fzf shows the four items, all selected. They deselect two and
    press Enter.
*   **Then**: The two move to the end of Later; the other two stay in Today, in order. `t` prints
    what moved. `t list` shows no reminder for the rest of the day.

### CUJ 2: An agent or script

*   **Given**: Today has items; stdout isn't a terminal.
*   **When**: `t plan` runs.
*   **Then**: Every Today item moves to Later, with no prompt, and `t` prints:
    ```
    Moved to Later: 3, 4, 5
    Bring back: t today 3 4 5
    ```

### CUJ 3: Changed mind

*   **Given**: The person just ran `t plan`.
*   **When**: They run `t undo`.
*   **Then**: Today is as it was before. The planned date stays today, so no reminder shows.

## Technical Plan

### `t plan`

1. Lock and tidy the list, as every list command does.
2. If Today has no open items, record today's date (below), print `Nothing in Today; planned for
   <date>.`, and stop.
3. **Interactive** (fzf on `PATH`, and stdin and stdout are terminals): show Today's items in fzf,
   all selected; release the lock while fzf is open, as `t pick` does (see "fzf" below).
   - Enter: the items left selected stay in Today; the ones you deselected move to Later.
   - Ctrl-L: every Today item moves to Later (fzf's `--expect`). This is the way to keep nothing,
     because fzf with nothing selected accepts the item under the cursor.
   - Esc: nothing changes and the date isn't recorded; `t` exits with fzf's status, as `t pick`
     does.
   - After fzf closes, lock and tidy again and find each shown item again by its text
     (`pick::find_again`). If any is gone or now ambiguous, change nothing and say so ("the list
     changed while fzf was open; run t plan again"). Items added to Today meanwhile weren't shown,
     so they weren't deselected: they stay.
4. **Non-interactive** (no fzf, not a terminal, or fzf too old): every Today item moves to Later.
5. Move the chosen items to the end of Later, in their order, in memory, and write once through
   `store::save`. Print `Moved to Later: <numbers>` and `Bring back: t today <numbers>`, with the
   numbers the items have now; if nothing moved, print `Kept everything in Today.`
6. Record today's date.

`@<list> plan` works like any other list command. `t plan` takes no arguments.

### fzf

`run_fzf` returns one line now. It gains a way to return every selected line (split on newlines),
and the plan call passes `--multi`, `--bind load:select-all`, `--expect ctrl-l`, a prompt and a
header naming the keys. With `--expect`, fzf's first output line is the key pressed (empty for
Enter).

The `load` event needs a recent fzf. `t plan` reads `fzf --version` and, when it is older than the
first version with `load`, warns `fzf <version> is too old for t plan; moving every item` and uses
the non-interactive path. The exact version is checked while implementing and written here.

### The planned date

One date per list: the last day the list was planned. It is a hidden file next to the list,
`.<list file>.plan`, holding `YYYY-MM-DD` and a newline, written owner-only like `.sum`. Its path
comes from `Lists::list` with the others (a `plan` field next to `bak` and `sum`). `t lists rename`
renames it and `t lists rm` deletes it, as they do the backup.

- `t plan` writes it after the list is saved (or when there was nothing to plan). If writing
  fails, `t` warns (`could not write <path>; t list will keep reminding you`) and still succeeds:
  the list changed as asked.
- A missing or unreadable file means "never planned".
- `t undo` doesn't touch it.

Only a date is kept: `t` doesn't record which items moved. The fallback output prints the numbers
to bring back at the moment they're known, which is all `t today` needs.

### The reminder

`t list` (and plain `t`), without `--json` or `--done`, prints one line on stderr after the list
when all of these hold:

- stdout is a terminal (so pipes, scripts and agents never see it);
- Today has open items;
- the planned date is before today, or missing.

```
Today was last planned on 2026-12-04. Run t plan to start the day.
Run t plan to start the day.            (never planned)
```

The reminder compares against the last day the list was planned, not yesterday: after a weekend
it names Friday.

### Several items for `t today` and `t later`

When every word after `t today` or `t later` is a number, each is an item: `t today 3 4 5`.
Otherwise the words join into one text reference as now, so `t today logout fix` still means the
item matching "logout fix".

- Every number is resolved against the list as it was before the command; a number that isn't an
  open item, or is already in the target section, is an error and nothing moves. A repeated
  number is an error.
- The items move in the order given, in memory, then one write. One line is printed per item,
  `Moved to Today as <n>: <text>`, with the numbers they end up with.
- Tab completion offers items again after a number: `t today 3 <Tab>` offers Later's other items.

### Messages

| When | Output |
| ---- | ------ |
| `t plan`, items moved | `Moved to Later: 3, 4` / `Bring back: t today 3 4` |
| `t plan`, nothing deselected | `Kept everything in Today.` |
| `t plan`, Today empty | `Nothing in Today; planned for 2026-12-05.` |
| list changed while fzf was open | `t: the list changed while fzf was open; nothing changed. Run t plan again.` |
| old fzf | `t: fzf 0.x is too old for t plan; moving every item` (warning) |
| date not written | `t: could not write <path>; t list will keep reminding you` (warning) |
| `t today 3 3` | `t: item 3 is given twice` |
| `t today 3 9`, 9 not open | `t: no open item 9` (nothing moved) |

### Documentation and contracts

- `USAGE`, `COMMANDS` (and the count in `tests/complete.rs`), the dispatch in `run()` (the last
  `match`, since `plan` works on a list), the README's Commands section.
- `ITEM_CMDS`/`words()` in `complete.rs` for several items after `today` and `later`.
- `src/EGM.md`: the command table, the planned-date file, the reminder, multi-item moves.
  `EGM.md`: the new hidden file next to `.bak` and `.sum`. `shell/EGM.md` if completion changes.
- `docs/designs/rust_port.md`: the hidden files list.

## Alternatives Considered

- **Automatic rollover on the first command of a new day.** Rejected; see Non-Goals.
- **Track the moved items** (a hidden file of texts, or a marker on each item) so a later `t list`
  can suggest exactly yesterday's items. A list of texts breaks when an item is reworded or the
  list edited by hand; a marker changes the file format. The numbers printed by `t plan` are
  enough.
- **Store the date in the list** (an HTML comment). It changes the file format and every plan
  would show up in synced or versioned lists.
- **fzf with nothing selected, choosing what stays.** Planning is mostly keeping; preselecting
  means fewer keystrokes, and Ctrl-L covers "keep nothing".
- **Also record the last day `t` ran.** Not needed: the reminder only needs the planned date.

## Non-Functional Requirements

- No new dependency; fzf stays optional.
- Works on macOS, Linux and Windows; nothing new is behind `cfg`.
- The list is written once per command, through `store::save`; lists that aren't valid UTF-8 keep
  working.

## Verification

- Rust tests (`tests/*.rs`): `t plan` without a terminal moves every Today item and prints the
  `t today` line; Today empty; `t undo` after `t plan`; the date file written, renamed by
  `t lists rename`, removed by `t lists rm`; a date file that can't be written warns; the reminder
  logic as a unit test (date before today, missing, today; Today empty); several items for
  `t today`/`t later`, including a text reference with spaces, repeated and unknown numbers;
  completion after a number.
- `test/run.zsh`, with a fake fzf on a terminal: deselecting, Ctrl-L, Esc, a change while fzf is
  open, an fzf that reports an old version; the reminder on a terminal and not through a pipe.
