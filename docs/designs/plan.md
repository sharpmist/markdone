# Start the day with `t plan`

*   **Author:** sharpmist
*   **Status:** Implemented
*   **Date:** 2026-12-05
*   **Issue:** #34

--------------------------------------------------------------------------------

## Overview

Add `t plan`, run at the start of the day: you choose, from all open items, what Today holds; the
rest of Today moves to Later. Once a list has been planned, `t list` reminds you when it hasn't
been planned today. `t today` and `t later` take several item numbers, so items can be moved in
one command.

## The Problem

Today fills up and stays full. Unfinished items roll into the next day without anyone deciding
they still belong there, so Today stops being a plan for the day. Clearing it by hand takes one
`t later` per item, and nothing reminds you to do it.

## Goals

- One command starts the day: every Today item either stays because you chose it, or moves to
  Later, and Later's items can be pulled into Today in the same step.
- A reminder when Today hasn't been planned since the last day you planned it, whatever the
  calendar says (weekends and holidays don't matter), for people who use `t plan`, and nobody
  else.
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

None left. Decided (#34):

1. **Turning the reminder off:** no setting. The reminder starts after a list's first `t plan`,
   so people who never plan never see it. A list's date file deleted by hand stops it again.
2. **Later's items in `t plan`:** yes. fzf shows every open item; what is selected when you
   confirm is Today.
3. **An fzf too old for `t plan`:** refuse with an error, as `t pick` does without fzf, instead of
   moving every item or changing what selecting means.

## Critical User Journeys (CUJs)

### CUJ 1: Monday morning

*   **Given**: Friday's Today still has four items; the list was last planned on Friday.
*   **When**: The person runs `t` on Monday.
*   **Then**: After the list, stderr shows `Today was last planned on 2026-12-04. Run t plan to
    start the day.`
*   **When**: They run `t plan`; fzf shows every open item, Today's four selected and Later's not.
    They deselect two of Today's, select one of Later's, and press Enter.
*   **Then**: The two move to the end of Later; the other two stay in Today, in order, and the
    Later item joins the end of Today. `t` prints what moved. `t list` shows no reminder for the
    rest of the day.

### CUJ 2: Someone who doesn't plan

*   **Given**: A list that has never been planned, with items in Today.
*   **When**: The person runs `t`.
*   **Then**: No reminder: the list has no planned date.

### CUJ 3: An agent or script

*   **Given**: Today has items; stdout isn't a terminal.
*   **When**: `t plan` runs.
*   **Then**: Every Today item moves to Later, with no prompt, and `t` prints:
    ```
    Moved to Later: 3, 4, 5
    Bring back: t today 3 4 5
    ```

### CUJ 4: Changed mind

*   **Given**: The person just ran `t plan`.
*   **When**: They run `t undo`.
*   **Then**: Today is as it was before. The planned date stays today, so no reminder shows.

## Technical Plan

### `t plan`

1. Lock and tidy the list, as every list command does.
2. If there are no open items, record today's date (below), print `Nothing to plan; planned for
   <date>.`, and stop.
3. **Interactive** (fzf on `PATH`, and stdin and stdout are terminals): show every open item in
   fzf, as `t list` rows (which name the section), Today's selected and Later's not. Release the
   lock while fzf is open, as `t pick` does (see "fzf" below). **What is selected when you confirm
   is Today.**
   - Enter: selected Today items stay; deselected Today items move to Later; selected Later items
     move to Today.
   - Ctrl-L: Today ends up empty: every Today item moves to Later, and no Later item moves (fzf's
     `--expect`).
   - Above the items is a row that isn't one, `  -  (keep this line selected: what else is
     selected is Today)`, selected at start and ignored in fzf's output. fzf's Enter returns the
     item under the cursor when nothing is selected, which can't be told from that item being
     selected; with this row selected there is always a selection, so deselecting every item, or
     Enter on an empty Today, means an empty Today. If the row is missing from fzf's output, `t`
     changes nothing and says so (#39; the first version had no such row, and Enter with nothing
     selected moved the item under the cursor).
   - Esc: nothing changes and the date isn't recorded; `t` exits with fzf's status, as `t pick`
     does.
   - After fzf closes, lock and tidy again and find each item that is to move again by its text
     (`pick::find_again`). If any is gone or now ambiguous, change nothing and say so ("the list
     changed while fzf was open; run t plan again"). Items added meanwhile weren't shown, so they
     stay where they are.
4. **fzf too old** (see "fzf"): refuse with an error; nothing changes and the date isn't recorded.
5. **Non-interactive** (no fzf, or stdin or stdout isn't a terminal): every Today item moves to
   Later; no Later item moves. If Today has no open items there is nothing to do: record the date
   and print `Nothing in Today; planned for <date>.`
6. Make the moves in memory and write once through `store::save`. Items leaving Today go to the
   end of Later, in their order; items joining Today go to the end of Today, in Later's order;
   kept Today items keep their order. Print what moved, with the numbers items have now:
   `Moved to Later: <numbers>` and `Bring back: t today <numbers>` when any left Today, and
   `Moved to Today: <numbers>` when any joined it. If nothing moved, print `Today is unchanged.`
7. Record today's date.

`@<list> plan` works like any other list command. `t plan` takes no arguments.

### fzf

`run_fzf` returns everything fzf printed; `t plan` splits it into lines. The plan call passes `--multi`, `--expect ctrl-l`, a prompt, a header naming the keys, and a
`load` binding that selects Today's lines. With `--expect`, fzf's first output line is the key
pressed (empty for Enter).

The keep row and Today's rows come first, so the binding selects the first *k* + 1 lines:
`--bind=load:pos(1)+toggle+pos(2)+toggle+…+pos(k+1)+toggle+first`. `--reverse` shows them top-down,
as `t list` does.

fzf added the `load` event and the `pos(...)` action in 0.36.0, so that is the
oldest version `t plan` works with.

`t plan` reads `fzf --version` and, when it is older than 0.36, stops with `t plan needs fzf 0.36
or later; yours is <version>`, changing nothing. A version it can't read is tried anyway: an fzf
that doesn't understand the binding exits with an error, and `t plan` passes its status through,
changing nothing. Moving every item instead would surprise someone at a terminal who
expected to choose; opening fzf with nothing selected would make the selection mean something
different depending on the fzf version.

### The planned date

One date per list: the last day the list was planned. It is a hidden file next to the list,
`.<list file>.plan`, holding `YYYY-MM-DD` and a newline, written owner-only like `.sum`. Its path
comes from `Lists::list` with the others (a `plan` field next to `bak` and `sum`). `t lists rename`
renames it and `t lists rm` deletes it, as they do the backup.

- `t plan` writes it after the list is saved (or when there was nothing to plan). If writing
  fails, `t` warns (`could not write <path>; t list may remind you to plan again`) and still succeeds:
  the list changed as asked.
- A missing or unreadable file means "never planned": no reminder.
- `t undo` doesn't touch it.

Only a date is kept: `t` doesn't record which items moved. The fallback output prints the numbers
to bring back at the moment they're known, which is all `t today` needs.

### The reminder

`t list` (and plain `t`), without `--json` or `--done`, prints one line on stderr after the list
when all of these hold:

- stdout is a terminal (so pipes, scripts and agents never see it);
- Today has open items;
- the list has a planned date, and it is before today.

```
Today was last planned on 2026-12-04. Run t plan to start the day.
```

The reminder compares against the last day the list was planned, not yesterday: after a weekend
it names Friday. A list that has never been planned gets no reminder, so there is no setting to
turn it off: people who don't use `t plan` never see it, and `t help`, Tab completion and the
README are where they find it.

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
| `t plan`, items left Today | `Moved to Later: 3, 4` / `Bring back: t today 3 4` |
| `t plan`, items joined Today | `Moved to Today: 2` |
| `t plan`, nothing moved | `Today is unchanged.` |
| `t plan`, no open items | `Nothing to plan; planned for 2026-12-05.` |
| `t plan` without fzf, Today empty | `Nothing in Today; planned for 2026-12-05.` |
| keep row deselected | `t: the first line in fzf was deselected, so t can't tell what you chose; nothing changed. Run t plan again and keep it selected.` |
| list changed while fzf was open | `t: the list changed while fzf was open; nothing changed. Run t plan again.` |
| old fzf | `t: t plan needs fzf 0.36 or later; yours is 0.35` (exit 1, nothing changed) |
| date not written | `t: could not write <path>; t list may remind you to plan again` (warning) |
| `t today 3 3` | `t: item 3 is given twice` |
| `t today 3 9`, 9 not open | `t: no open item 9; nothing moved` |
| `t today 3 1`, 1 in Today | `t: item 1 is already in Today; nothing moved` |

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
- **A `TODO_*` setting to turn the reminder off.** Not needed once only planned lists are
  reminded; one less setting to document and test.
- **Remind only on the first `t list` of the day.** Needs a second date per list.
- **Today's items only in `t plan`** (pull Later items with `t today 3 4` afterwards). Two steps
  for one plan; "what is selected is Today" is also the simpler rule.
- **With an old fzf, move every item, or open fzf with nothing selected.** See "fzf".

## Non-Functional Requirements

- No new dependency; fzf stays optional.
- Works on macOS, Linux and Windows; nothing new is behind `cfg`.
- The list is written once per command, through `store::save`; lists that aren't valid UTF-8 keep
  working.

## Verification

- Rust tests (`tests/*.rs`): `t plan` without a terminal moves every Today item and prints the
  `t today` line; Today empty; `t undo` after `t plan`; the date file written, renamed by
  `t lists rename`, removed by `t lists rm`; a date file that can't be written warns; the reminder
  logic as a unit test (date before today, missing, today; Today empty); the plan's moves from a
  selection as a unit test (kept, deselected and pulled items, their order, Ctrl-L); several
  items for `t today`/`t later`, including a text reference with spaces, repeated and unknown
  numbers; completion after a number.
- `test/run.zsh`, with a fake fzf on a terminal: deselecting a Today item, selecting a Later item,
  Ctrl-L, Esc, a change while fzf is open, an fzf that reports an old version (refused, nothing
  changed); the reminder on a terminal, not through a pipe, and not for a never-planned list.
