//! State and key handling of the home view. No I/O here: a key gives an
//! [`Intent`], and the event loop in `mod.rs` does the jj work.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::actions::{HomeAction, Outcome, Preview, offer_action};
use super::bookmark_view::{BookmarkView, Part};
use super::detail::Detail;
use super::keymap::{self, Place, Words};
use super::log_pane::LogPane;
use crate::jujutsu::bookmarks::BookmarkRow;
use crate::tui::op_log_pane::OpLogPane;

/// Everything the home view shows, loaded by `mod.rs`.
#[derive(Debug, Clone, Default)]
pub(crate) struct HomeData {
    pub repo_name: String,
    /// Remote columns, push remote first.
    pub remotes: Vec<String>,
    pub push_remote: String,
    /// The forge remote that `dojo sync` rebases onto.
    pub upstream_remote: String,
    pub rows: Vec<BookmarkRow>,
    pub log_ansi: String,
    pub line_heads: Vec<Option<String>>,
    /// Change id of `@`.
    pub working_copy: Option<String>,
    /// The bookmark of the current work (see `flow::push`).
    pub current_bookmark: Option<String>,
    /// Set when jj has no user name or email.
    pub identity_hint: Option<String>,
    /// Names of the remotes and the forge, for the key texts.
    pub words: Words,
    /// Name of the jj workspace that dojo runs in.
    pub workspace: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pane {
    Log,
    Bookmarks,
}

pub(crate) enum Screen {
    Home,
    Bookmark(Box<BookmarkView>),
    Detail(Box<Detail>),
    OpLog(Box<OpLogPane>),
}

pub(crate) enum Modal {
    Preview(Preview),
    /// Shown while a command runs (the UI waits for it).
    Running(String),
    Outcome {
        outcome: Outcome,
        scroll: u16,
    },
    /// The key menu (`?`): the keys of `place`, `sel` is the selected one.
    Keys {
        place: Place,
        sel: usize,
    },
}

/// What the event loop must do after a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Intent {
    None,
    Quit,
    Refresh,
    /// Dry-run the action and show the command preview.
    Preview(HomeAction),
    /// Run the action (the user saw its commands).
    Run(HomeAction),
    /// Open the change detail for this revision.
    OpenDetail(String),
    /// Open the bookmark view for this bookmark.
    OpenBookmark(String),
    OpenOpLog,
    /// Leave and open the workspace TUI (`dojo ws tui`).
    Workspaces,
}

pub(crate) struct Home {
    pub data: HomeData,
    pub log: LogPane,
    /// Index into `data.rows`.
    pub bookmark_sel: usize,
    pub focus: Pane,
    /// The screen on top.
    pub screen: Screen,
    /// Screens below it; `Esc` goes back to the last one.
    pub back: Vec<Screen>,
    pub modal: Option<Modal>,
    /// One-line message: `(text, is_error)`.
    pub status: Option<(String, bool)>,
}

/// Navigation keys of the bookmark view. `None`: not a navigation key.
fn bookmark_nav(view: &mut BookmarkView, code: KeyCode) -> Option<Intent> {
    match code {
        KeyCode::Tab | KeyCode::BackTab => view.toggle_focus(),
        KeyCode::Down | KeyCode::Char('j') => view.focused_log().down(),
        KeyCode::Up | KeyCode::Char('k') => view.focused_log().up(),
        KeyCode::Char('g') | KeyCode::Home => view.focused_log().top(),
        KeyCode::Char('G') | KeyCode::End => view.focused_log().bottom(),
        KeyCode::Enter => {
            return Some(
                view.selected_change()
                    .map_or(Intent::None, |c| Intent::OpenDetail(c.to_string())),
            );
        }
        _ => return None,
    }
    Some(Intent::None)
}

/// The action of `b` in the bookmark view: set the local bookmark to the
/// selected change of the "after" log. `Err`: why it cannot.
fn set_bookmark_action(view: &BookmarkView) -> Result<HomeAction, String> {
    let name = &view.row.name;
    if view.row.local.is_none() {
        return Err(format!(
            "{name} has no local bookmark. Switch to it (s) first."
        ));
    }
    if view.after.is_none() {
        return Err(format!(
            "No changes after {name}: your working copy is not on top of it."
        ));
    }
    if view.focus != Part::After {
        return Err(format!(
            "Press Tab, then select a change in \"After {name}\"."
        ));
    }
    let change = view
        .selected_change()
        .ok_or_else(|| "No change selected.".to_string())?;
    Ok(set_bookmark(name, short_change(change)))
}

/// `jj bookmark set` of `name` to `change`. No `--allow-backwards`: jj
/// refuses a move that is not forward.
pub(crate) fn set_bookmark(name: &str, change: &str) -> HomeAction {
    HomeAction::jj(
        &format!("Set {name} to change {change}"),
        &["bookmark", "set", "--revision", change, "--", name],
        "move the bookmark forward to the change; the changes between the old place and \
         the change become part of the bookmark",
        false,
    )
}

/// Length of change ids in commands (unique in practice, readable).
const ID_LEN: usize = 12;

pub(crate) fn short_change(id: &str) -> &str {
    &id[..id.len().min(ID_LEN)]
}

impl Home {
    pub(crate) fn new(data: HomeData) -> Self {
        let mut log = LogPane::new(&data.log_ansi, data.line_heads.clone());
        if let Some(wc) = &data.working_copy {
            log.select_change(wc);
        }
        let bookmark_sel = data
            .current_bookmark
            .as_ref()
            .and_then(|b| data.rows.iter().position(|r| &r.name == b))
            .unwrap_or(0);
        let status = data.identity_hint.as_ref().map(|h| {
            let first = h.lines().next().unwrap_or_default();
            (format!("{first} See `dojo status`."), true)
        });
        Self {
            data,
            log,
            bookmark_sel,
            focus: Pane::Log,
            screen: Screen::Home,
            back: Vec::new(),
            modal: None,
            status,
        }
    }

    /// Replace the data after a refresh; keep the selections where possible.
    pub(crate) fn set_data(&mut self, data: HomeData) {
        let old_bookmark = self.selected_bookmark().map(|r| r.name.clone());
        let old_change = self.log.selected_change().map(str::to_string);
        self.log = LogPane::new(&data.log_ansi, data.line_heads.clone());
        let kept = old_change.is_some_and(|c| self.log.select_change(&c));
        if !kept && let Some(wc) = &data.working_copy {
            self.log.select_change(wc);
        }
        self.bookmark_sel = old_bookmark
            .and_then(|b| data.rows.iter().position(|r| r.name == b))
            .unwrap_or(0);
        self.data = data;
    }

    /// Show a screen on top of the current one.
    pub(crate) fn open(&mut self, screen: Screen) {
        let below = std::mem::replace(&mut self.screen, screen);
        self.back.push(below);
    }

    /// Go back to the screen below.
    pub(crate) fn go_back(&mut self) {
        self.screen = self.back.pop().unwrap_or(Screen::Home);
    }

    /// The screen on top, for the key menu.
    pub(crate) fn place(&self) -> Place {
        match &self.screen {
            Screen::Home => Place::Home,
            Screen::Bookmark(_) => Place::Bookmark,
            Screen::Detail(_) => Place::Detail,
            Screen::OpLog(_) => Place::OpLog,
        }
    }

    pub(crate) fn selected_bookmark(&self) -> Option<&BookmarkRow> {
        self.data.rows.get(self.bookmark_sel)
    }

    /// The change the change keys (describe, new, edit, ...) act on.
    pub(crate) fn target_change(&self) -> Option<String> {
        match &self.screen {
            Screen::Detail(d) => Some(d.info.change_id.clone()),
            Screen::Bookmark(b) => b.selected_change().map(str::to_string),
            Screen::OpLog(_) => None,
            Screen::Home => match self.focus {
                Pane::Log => self.log.selected_change().map(str::to_string),
                Pane::Bookmarks => self.selected_bookmark().and_then(|r| {
                    r.local
                        .as_ref()
                        .and_then(|l| l.change_id.clone())
                        .or_else(|| r.remotes.iter().find_map(|c| c.change_id.clone()))
                }),
            },
        }
    }

    /// The bookmark that switch, sync, push and pr act on.
    fn target_bookmark(&self) -> Option<String> {
        match (&self.screen, self.focus) {
            (Screen::Bookmark(b), _) => Some(b.row.name.clone()),
            (Screen::Home, Pane::Bookmarks) => self.selected_bookmark().map(|r| r.name.clone()),
            _ => self.data.current_bookmark.clone(),
        }
    }

    fn set_status(&mut self, text: impl Into<String>, error: bool) {
        self.status = Some((text.into(), error));
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Intent {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Intent::Quit;
        }
        if self.modal.is_some() {
            return self.handle_modal_key(key);
        }
        let code = key.code;
        let back = matches!(code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace);
        if back && !matches!(self.screen, Screen::Home) {
            self.go_back();
            return Intent::None;
        }
        let handled = match &mut self.screen {
            Screen::Home => return self.home_key(code),
            Screen::Detail(d) => d.handle_key(code).then_some(Intent::None),
            Screen::Bookmark(view) if code == KeyCode::Char('b') => {
                match set_bookmark_action(view) {
                    Ok(action) => Some(Intent::Preview(action)),
                    Err(why) => {
                        self.set_status(why, true);
                        Some(Intent::None)
                    }
                }
            }
            Screen::Bookmark(view) => bookmark_nav(view, code),
            Screen::OpLog(pane) => {
                if code == KeyCode::Char('o') {
                    self.go_back();
                    return Intent::None;
                }
                if code != KeyCode::Char('u') {
                    pane.handle_key(code);
                    return Intent::None;
                }
                None
            }
        };
        if let Some(intent) = handled {
            return intent;
        }
        self.common_key(code)
    }

    fn handle_modal_key(&mut self, key: KeyEvent) -> Intent {
        let Some(modal) = &mut self.modal else {
            return Intent::None;
        };
        match modal {
            Modal::Running(_) => Intent::None,
            Modal::Keys { place, sel } => {
                let keys = keymap::keys_for(*place);
                let chosen = match key.code {
                    KeyCode::Down | KeyCode::Char('j') => {
                        *sel = (*sel + 1).min(keys.len().saturating_sub(1));
                        return Intent::None;
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        *sel = sel.saturating_sub(1);
                        return Intent::None;
                    }
                    KeyCode::Char('g') | KeyCode::Home => {
                        *sel = 0;
                        return Intent::None;
                    }
                    KeyCode::Char('G') | KeyCode::End => {
                        *sel = keys.len().saturating_sub(1);
                        return Intent::None;
                    }
                    KeyCode::Esc | KeyCode::Char('?' | 'q') => None,
                    KeyCode::Enter => keys.get(*sel).map(|k| k.code),
                    // Press the key of an entry to run it.
                    code => keys.iter().find(|k| k.code == code).map(|k| k.code),
                };
                self.modal = None;
                match chosen {
                    Some(code) => self.handle_key(KeyEvent::new(code, KeyModifiers::NONE)),
                    None => Intent::None,
                }
            }
            Modal::Preview(p) => match key.code {
                KeyCode::Enter | KeyCode::Char('y') if p.runnable => {
                    let action = p.action.clone();
                    self.modal = None;
                    Intent::Run(action)
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    p.scroll = p.scroll.saturating_add(1);
                    Intent::None
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    p.scroll = p.scroll.saturating_sub(1);
                    Intent::None
                }
                KeyCode::Esc | KeyCode::Char('n' | 'q') | KeyCode::Enter => {
                    self.modal = None;
                    Intent::None
                }
                _ => Intent::None,
            },
            Modal::Outcome { outcome, scroll } => match key.code {
                // The offer's commands are on screen: one key runs it.
                KeyCode::Enter if outcome.offer.is_some() => {
                    let action = outcome.offer.as_ref().map(offer_action);
                    self.modal = None;
                    action.map_or(Intent::None, Intent::Run)
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    *scroll = scroll.saturating_add(1);
                    Intent::None
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *scroll = scroll.saturating_sub(1);
                    Intent::None
                }
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter => {
                    self.modal = None;
                    Intent::None
                }
                _ => Intent::None,
            },
        }
    }

    fn home_key(&mut self, code: KeyCode) -> Intent {
        match code {
            KeyCode::Char('q') => Intent::Quit,
            KeyCode::Tab | KeyCode::BackTab | KeyCode::Left | KeyCode::Right => {
                self.focus = match self.focus {
                    Pane::Bookmarks => Pane::Log,
                    Pane::Log => Pane::Bookmarks,
                };
                Intent::None
            }
            KeyCode::Char('h') => {
                self.focus = Pane::Log;
                Intent::None
            }
            KeyCode::Char('l') => {
                self.focus = Pane::Bookmarks;
                Intent::None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.move_selection(1);
                Intent::None
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.move_selection(-1);
                Intent::None
            }
            KeyCode::Char('g') | KeyCode::Home => {
                self.move_selection(i32::MIN);
                Intent::None
            }
            KeyCode::Char('G') | KeyCode::End => {
                self.move_selection(i32::MAX);
                Intent::None
            }
            KeyCode::Enter => match self.focus {
                Pane::Bookmarks => self
                    .selected_bookmark()
                    .map_or(Intent::None, |r| Intent::OpenBookmark(r.name.clone())),
                Pane::Log => self
                    .log
                    .selected_change()
                    .map_or(Intent::None, |c| Intent::OpenDetail(c.to_string())),
            },
            KeyCode::Char('p') if self.focus == Pane::Log => {
                Intent::Preview(HomeAction::Push(None))
            }
            KeyCode::Char('s') if self.focus == Pane::Log => {
                self.set_status(
                    "Select a bookmark (Tab) to switch to it, or press n for a new change here.",
                    false,
                );
                Intent::None
            }
            code => self.common_key(code),
        }
    }

    /// Keys that work on every screen.
    fn common_key(&mut self, code: KeyCode) -> Intent {
        match code {
            KeyCode::Char('?') => {
                self.modal = Some(Modal::Keys {
                    place: self.place(),
                    sel: 0,
                });
                Intent::None
            }
            KeyCode::Char('r') => Intent::Refresh,
            KeyCode::Char('o') => Intent::OpenOpLog,
            KeyCode::Char('w') => Intent::Workspaces,
            KeyCode::Char('f') => Intent::Preview(HomeAction::Fetch),
            KeyCode::Char('s') => self.with_bookmark("switch to", HomeAction::Switch),
            KeyCode::Char('p') => self.with_bookmark("push", |b| HomeAction::Push(Some(b))),
            KeyCode::Char('y') => self.with_bookmark("sync", HomeAction::Sync),
            KeyCode::Char('P') => self.with_bookmark("open a pull request for", HomeAction::Pr),
            code => self.change_key(code),
        }
    }

    fn with_bookmark(&mut self, verb: &str, make: fn(String) -> HomeAction) -> Intent {
        match self.target_bookmark() {
            Some(b) => Intent::Preview(make(b)),
            None => {
                self.set_status(
                    format!("No bookmark to {verb}. Select one in the bookmarks pane."),
                    true,
                );
                Intent::None
            }
        }
    }

    /// Keys that act on one change (in the log, the detail, or the
    /// selected bookmark's change).
    fn change_key(&mut self, code: KeyCode) -> Intent {
        if code == KeyCode::Char('u') {
            return Intent::Preview(HomeAction::jj(
                "Undo the last jj operation",
                &["undo"],
                "undo the last operation (jj op log shows it)",
                false,
            ));
        }
        let make: fn(&str) -> HomeAction = match code {
            KeyCode::Char('d') => |c| {
                HomeAction::jj(
                    &format!("Describe change {c}"),
                    &["describe", c],
                    "edit the description in your editor",
                    true,
                )
            },
            KeyCode::Char('n') => |c| {
                HomeAction::jj(
                    &format!("New change on top of {c}"),
                    &["new", c],
                    "start a new empty change on top of it",
                    false,
                )
            },
            KeyCode::Char('e') => |c| {
                HomeAction::jj(
                    &format!("Edit change {c}"),
                    &["edit", c],
                    "make it the working-copy change",
                    false,
                )
            },
            KeyCode::Char('S') => |c| {
                HomeAction::jj(
                    &format!("Squash change {c} into its parent"),
                    &["squash", "--revision", c],
                    "move its changes into the parent (jj asks for a description when both have one)",
                    true,
                )
            },
            KeyCode::Char('a') => |c| {
                HomeAction::jj(
                    &format!("Abandon change {c}"),
                    &["abandon", c],
                    "remove the change; its children move to its parent (jj undo brings it back)",
                    false,
                )
            },
            KeyCode::Char('x') => |c| {
                HomeAction::jj(
                    &format!("Split change {c}"),
                    &["split", "--revision", c],
                    "choose the part for the first change in the diff editor",
                    true,
                )
            },
            _ => return Intent::None,
        };
        match self.target_change() {
            Some(c) => Intent::Preview(make(short_change(&c))),
            None => {
                self.set_status("No change selected.", true);
                Intent::None
            }
        }
    }

    fn move_selection(&mut self, delta: i32) {
        match self.focus {
            Pane::Bookmarks => {
                let len = self.data.rows.len();
                if len == 0 {
                    return;
                }
                self.bookmark_sel = match delta {
                    i32::MIN => 0,
                    i32::MAX => len - 1,
                    d if d < 0 => self.bookmark_sel.saturating_sub(1),
                    _ => (self.bookmark_sel + 1).min(len - 1),
                };
            }
            Pane::Log => match delta {
                i32::MIN => self.log.top(),
                i32::MAX => self.log.bottom(),
                d if d < 0 => self.log.up(),
                _ => self.log.down(),
            },
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::jujutsu::bookmarks::{LocalCell, RemoteCell};

    pub(crate) fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    pub(crate) fn code(c: KeyCode) -> KeyEvent {
        KeyEvent::new(c, KeyModifiers::NONE)
    }

    fn remote(name: &str, change: &str, tracked: bool, ahead: u64) -> RemoteCell {
        RemoteCell {
            remote: name.into(),
            commit_id: Some(format!("{change}c0ffee")),
            change_id: Some(change.into()),
            tracked,
            local_ahead: Some(ahead),
            local_behind: Some(0),
        }
    }

    pub(crate) const FIX: &str = "qsspzlznyywrkmnvmqulnoyvqtzswotq";

    /// Fixed data for the state and snapshot tests.
    pub(crate) fn sample_data() -> HomeData {
        let wc = "rtssmotxlmvtwkqnzzpyoqklrzvnulnx";
        let main = "npppruztlspuknmrxvnszvyvlqtuuzrs";
        let rows = vec![
            BookmarkRow {
                name: "fix/goals".into(),
                local: Some(LocalCell {
                    commit_id: Some("72fc598a61f3".into()),
                    change_id: Some(FIX.into()),
                    conflict: false,
                    conflict_change_ids: Vec::new(),
                }),
                remotes: vec![
                    remote("sundae", FIX, true, 0),
                    remote("origin", "tpkvspyskppl", false, 1),
                ],
                protected: false,
            },
            BookmarkRow {
                name: "main".into(),
                local: Some(LocalCell {
                    commit_id: Some("0963c234283f".into()),
                    change_id: Some(main.into()),
                    conflict: false,
                    conflict_change_ids: Vec::new(),
                }),
                remotes: vec![
                    remote("sundae", main, false, 0),
                    remote("origin", main, true, 0),
                ],
                protected: true,
            },
            BookmarkRow {
                name: "from-forge".into(),
                local: None,
                remotes: vec![remote("origin", "zzwwkkppqqrr", false, 0)],
                protected: false,
            },
        ];
        let log_ansi = sample_log().0;
        HomeData {
            repo_name: "dojo".into(),
            remotes: vec!["sundae".into(), "origin".into()],
            push_remote: "sundae".into(),
            upstream_remote: "origin".into(),
            rows,
            log_ansi,
            line_heads: sample_log().1,
            working_copy: Some(wc.into()),
            current_bookmark: Some("fix/goals".into()),
            identity_hint: None,
            words: Words {
                push: "sundae".into(),
                upstream: "origin".into(),
                fetch: vec!["sundae".into(), "origin".into()],
                sundae: true,
                forge: Some(crate::jujutsu::remotes::Forge::GitHub),
            },
            workspace: Some("default".into()),
        }
    }

    pub(crate) fn sample_log() -> (String, Vec<Option<String>>) {
        let wc = "rtssmotxlmvtwkqnzzpyoqklrzvnulnx";
        let main = "npppruztlspuknmrxvnszvyvlqtuuzrs";
        let log_ansi = concat!(
            "@  rtssmotx test@example.com 2026-11-25 15:00 3d015f14\n",
            "│  (empty) (no description set)\n",
            "○  qsspzlzn forge@example.com 2026-11-25 14:00 fix/goals 72fc598a\n",
            "│  fix goals\n",
            "◆  npppruzt forge@example.com 2026-11-25 13:00 main 0963c234\n",
            "│  add goals\n",
            "~\n",
        )
        .to_string();
        let heads = [wc, wc, FIX, FIX, main, main]
            .iter()
            .map(|s| Some((*s).to_string()))
            .chain(std::iter::once(None))
            .collect();
        (log_ansi, heads)
    }

    pub(crate) const LATER: &str = "lkwnymxpvoxrtzlqsmnrkouwlpzyyqkt";

    /// The bookmark view of fix/goals: the bookmark and main in the "in"
    /// log, one change and the working copy in the "after" log.
    pub(crate) fn sample_bookmark_view(home: &Home) -> BookmarkView {
        let wc = "rtssmotxlmvtwkqnzzpyoqklrzvnulnx";
        let main = "npppruztlspuknmrxvnszvyvlqtuuzrs";
        let in_ansi = concat!(
            "○  qsspzlzn forge@example.com 2026-11-25 14:00 fix/goals 72fc598a\n",
            "│  fix goals\n",
            "◆  npppruzt forge@example.com 2026-11-25 13:00 main 0963c234\n",
            "│  add goals\n",
            "~\n",
        );
        let in_heads = [FIX, FIX, main, main]
            .iter()
            .map(|s| Some((*s).to_string()))
            .chain(std::iter::once(None))
            .collect();
        let mut log = LogPane::new(in_ansi, in_heads);
        log.select_change(FIX);
        let after_ansi = concat!(
            "@  rtssmotx test@example.com 2026-11-25 15:30 3d015f14\n",
            "│  (empty) (no description set)\n",
            "○  lkwnymxp test@example.com 2026-11-25 15:00 5e1a7c02\n",
            "│  test goals\n",
            "~\n",
        );
        let after_heads = [wc, wc, LATER, LATER]
            .iter()
            .map(|s| Some((*s).to_string()))
            .chain(std::iter::once(None))
            .collect();
        let mut after = LogPane::new(after_ansi, after_heads);
        after.select_change(LATER);
        BookmarkView {
            row: home.data.rows[0].clone(),
            log,
            after: Some(after),
            focus: Part::In,
            remotes: home.data.remotes.clone(),
            push_remote: "sundae".into(),
            upstream_remote: "origin".into(),
            history_only: false,
        }
    }

    #[test]
    fn bookmark_view_sets_the_bookmark_from_the_after_log() {
        let mut home = Home::new(sample_data());
        let view = sample_bookmark_view(&home);
        home.open(Screen::Bookmark(Box::new(view)));
        // The "in" log has the focus: b explains what to do.
        assert_eq!(home.handle_key(key('b')), Intent::None);
        assert!(
            home.status
                .as_ref()
                .is_some_and(|(t, e)| *e && t.contains("Tab"))
        );
        // Tab moves to the "after" log; Enter and b act on its change.
        home.handle_key(code(KeyCode::Tab));
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::OpenDetail(LATER.into())
        );
        match home.handle_key(key('b')) {
            Intent::Preview(HomeAction::Jj { args, .. }) => assert_eq!(
                args,
                vec![
                    "bookmark",
                    "set",
                    "--revision",
                    "lkwnymxpvoxr",
                    "--",
                    "fix/goals"
                ]
            ),
            other => panic!("unexpected {other:?}"),
        }
        // Change keys act on the selected change of the "after" log too.
        home.handle_key(key('k'));
        match home.handle_key(key('n')) {
            Intent::Preview(HomeAction::Jj { args, .. }) => {
                assert_eq!(args, vec!["new", "rtssmotxlmvt"]);
            }
            other => panic!("unexpected {other:?}"),
        }
        // Tab goes back to the "in" log.
        home.handle_key(code(KeyCode::Tab));
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::OpenDetail(FIX.into())
        );
    }

    #[test]
    fn set_needs_a_local_bookmark_and_later_changes() {
        let home = Home::new(sample_data());
        let mut view = sample_bookmark_view(&home);
        view.focus = Part::After;
        view.after = None;
        let why = set_bookmark_action(&view).unwrap_err();
        assert!(why.contains("not on top of it"), "{why}");
        view.row.local = None;
        let why = set_bookmark_action(&view).unwrap_err();
        assert!(why.contains("no local bookmark"), "{why}");
        // Tab does nothing with one log.
        view.toggle_focus();
        assert_eq!(view.focus, Part::In);
    }

    #[test]
    fn starts_on_the_log_at_the_working_copy() {
        let home = Home::new(sample_data());
        assert_eq!(home.focus, Pane::Log);
        assert_eq!(home.selected_bookmark().unwrap().name, "fix/goals");
        assert_eq!(
            home.log.selected_change(),
            Some("rtssmotxlmvtwkqnzzpyoqklrzvnulnx")
        );
    }

    #[test]
    fn keys_give_previews_for_the_selected_item() {
        let mut home = Home::new(sample_data());
        // Log pane: change keys act on the selected change.
        home.handle_key(key('j'));
        match home.handle_key(key('n')) {
            Intent::Preview(HomeAction::Jj { args, .. }) => {
                assert_eq!(args, vec!["new", "qsspzlznyywr"]);
            }
            other => panic!("unexpected {other:?}"),
        }
        match home.handle_key(key('d')) {
            Intent::Preview(a) => assert!(a.interactive()),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            home.handle_key(key('p')),
            Intent::Preview(HomeAction::Push(None))
        );
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::OpenDetail(FIX.into())
        );
        // Bookmarks pane.
        home.handle_key(code(KeyCode::Tab));
        assert_eq!(
            home.handle_key(key('s')),
            Intent::Preview(HomeAction::Switch("fix/goals".into()))
        );
        assert_eq!(
            home.handle_key(key('y')),
            Intent::Preview(HomeAction::Sync("fix/goals".into()))
        );
        home.handle_key(key('j'));
        assert_eq!(
            home.handle_key(key('p')),
            Intent::Preview(HomeAction::Push(Some("main".into())))
        );
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::OpenBookmark("main".into())
        );
        assert_eq!(home.handle_key(key('q')), Intent::Quit);
    }

    #[test]
    fn bookmark_view_acts_on_its_bookmark_and_esc_goes_back() {
        let mut home = Home::new(sample_data());
        let view = sample_bookmark_view(&home);
        home.open(Screen::Bookmark(Box::new(view)));
        assert_eq!(
            home.handle_key(key('y')),
            Intent::Preview(HomeAction::Sync("fix/goals".into()))
        );
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::OpenDetail(FIX.into())
        );
        home.open(Screen::Detail(Box::new(
            crate::tui::home::detail::tests::sample_detail(),
        )));
        assert_eq!(home.handle_key(key('q')), Intent::None);
        assert!(matches!(home.screen, Screen::Bookmark(_)));
        assert_eq!(home.handle_key(code(KeyCode::Esc)), Intent::None);
        assert!(matches!(home.screen, Screen::Home));
    }

    #[test]
    fn preview_enter_runs_and_outcome_enter_runs_the_offer() {
        let mut home = Home::new(sample_data());
        home.modal = Some(Modal::Preview(Preview {
            action: HomeAction::Fetch,
            title: String::new(),
            effect: None,
            commands: Vec::new(),
            dojo: None,
            note: None,
            runnable: true,
            scroll: 0,
        }));
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::Run(HomeAction::Fetch)
        );
        assert!(home.modal.is_none());
        home.modal = Some(Modal::Outcome {
            outcome: Outcome {
                title: String::new(),
                lines: Vec::new(),
                ok: false,
                offer: Some(crate::flow::Offer {
                    label: "Sync".into(),
                    dojo: "dojo sync fix/goals".into(),
                    commands: Vec::new(),
                    action: crate::flow::OfferAction::Sync {
                        bookmark: "fix/goals".into(),
                    },
                }),
            },
            scroll: 0,
        });
        assert_eq!(
            home.handle_key(code(KeyCode::Enter)),
            Intent::Run(HomeAction::Sync("fix/goals".into()))
        );
    }
}
