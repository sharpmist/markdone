//! `t plan` without a terminal (every Today item moves to Later), the planned date, and the
//! reminder staying out of pipes. The fzf path and the reminder on a terminal are in
//! test/run.zsh.

mod common;
use common::*;
use std::fs;

const ABCD: &str = "## Today\n- [ ] A\n- [ ] B\n\n## Later\n- [ ] C\n- [ ] D\n\n## Done\n";

fn plan_file(s: &Sandbox) -> std::path::PathBuf {
    s.lists.join(".Todo.md.plan")
}

#[test]
fn without_a_terminal_every_today_item_moves_to_later() {
    let s = Sandbox::new(ABCD);
    assert_eq!(
        s.t(&["plan"]).all(),
        "0|Moved to Later: 3, 4\nBring back: t today 3 4\n"
    );
    assert_eq!(
        s.file(),
        "## Today\n\n## Later\n- [ ] C\n- [ ] D\n- [ ] A\n- [ ] B\n\n## Done\n"
    );
    assert_eq!(read(&plan_file(&s)), format!("{}\n", today()));
    // The printed line brings them back.
    assert_eq!(
        s.t(&["today", "3", "4"]).all(),
        "0|Moved to Today as 1: A\nMoved to Today as 2: B\n"
    );
}

#[test]
fn one_undo_reverses_it_and_the_date_stays() {
    let s = Sandbox::new(ABCD);
    s.t(&["plan"]);
    assert_eq!(s.t(&["undo"]).status, 0);
    assert_eq!(s.file(), ABCD);
    assert_eq!(read(&plan_file(&s)), format!("{}\n", today()));
}

#[test]
fn nothing_to_plan() {
    let s = Sandbox::new("## Today\n\n## Later\n- [ ] C\n\n## Done\n");
    assert_eq!(
        s.t(&["plan"]).all(),
        format!("0|Nothing in Today; planned for {}.\n", today())
    );
    assert_eq!(s.file(), "## Today\n\n## Later\n- [ ] C\n\n## Done\n");
    assert!(plan_file(&s).exists());

    let s = Sandbox::new(EMPTY);
    assert_eq!(
        s.t(&["plan"]).all(),
        format!("0|Nothing to plan; planned for {}.\n", today())
    );
    assert_eq!(s.file(), EMPTY);
    assert_eq!(read(&plan_file(&s)), format!("{}\n", today()));
}

#[test]
fn plan_takes_no_arguments() {
    let s = Sandbox::new(ABCD);
    assert_eq!(s.t(&["plan", "now"]).all(), "1|t: usage: t plan\n");
    assert_eq!(s.file(), ABCD);
    assert!(!plan_file(&s).exists());
}

#[test]
fn another_list_with_at() {
    let s = Sandbox::new(EMPTY);
    s.t(&["lists", "add", "Work"]);
    fs::write(s.lists.join("Work.md"), ABCD).unwrap();
    assert_eq!(s.t(&["@Work", "plan"]).status, 0);
    assert!(read(&s.lists.join("Work.md")).starts_with("## Today\n\n## Later\n"));
    assert!(s.lists.join(".Work.md.plan").exists());
    assert!(!plan_file(&s).exists(), "the default list wasn't planned");
}

#[test]
fn a_date_that_cant_be_written_is_only_a_warning() {
    let s = Sandbox::new(ABCD);
    fs::create_dir(plan_file(&s)).unwrap();
    let out = s.t(&["plan"]);
    assert_eq!(out.status, 0);
    assert_eq!(
        out.stdout,
        "Moved to Later: 3, 4\nBring back: t today 3 4\n"
    );
    assert_eq!(
        out.stderr,
        format!(
            "t: could not write {}; t list may remind you to plan again\n",
            plan_file(&s).display()
        )
    );
    assert!(
        s.file().starts_with("## Today\n\n## Later\n"),
        "the list changed"
    );
}

#[test]
fn no_reminder_through_a_pipe() {
    let s = Sandbox::new(ABCD);
    fs::write(plan_file(&s), "2026-01-02\n").unwrap();
    let out = s.t(&["list"]);
    assert_eq!(
        out.all(),
        "0|  1  Today  A\n  2  Today  B\n  3  Later  C\n  4  Later  D\n"
    );
}
