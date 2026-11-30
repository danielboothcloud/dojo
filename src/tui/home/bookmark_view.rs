//! Bookmark view: the state of one bookmark on each remote, and two logs:
//!
//! - **In the bookmark**: the changes that the bookmark contains, from
//!   `trunk()` to the bookmark and its remote copies. These are the changes
//!   that you get when you switch to the bookmark or fetch it.
//! - **After the bookmark**: your changes on top of the local bookmark, up
//!   to the working copy. They are not in the bookmark. `b` sets the
//!   bookmark to the selected one of them (`jj bookmark set`).

use ratatui::prelude::*;
use ratatui::widgets::{Block, BorderType, Paragraph};

use super::log_pane::LogPane;
use super::view::{WIDE, border_style, dim, key_style};
use crate::jujutsu::bookmarks::BookmarkRow;

/// The two logs of the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// The changes in the bookmark.
    In,
    /// The changes after the local bookmark, up to the working copy.
    After,
}

pub(crate) struct BookmarkView {
    pub row: BookmarkRow,
    /// The changes in the bookmark.
    pub log: LogPane,
    /// The changes after the local bookmark. `None`: there are none (or
    /// there is no local bookmark).
    pub after: Option<LogPane>,
    /// The log that the keys act on.
    pub focus: Part,
    /// Remote columns, push remote first.
    pub remotes: Vec<String>,
    pub push_remote: String,
    pub upstream_remote: String,
    /// The bookmark has no commits after `trunk()`: the log shows its
    /// recent history instead.
    pub history_only: bool,
}

impl BookmarkView {
    /// The log that has the focus.
    pub(crate) fn focused_log(&mut self) -> &mut LogPane {
        match (self.focus, self.after.as_mut()) {
            (Part::After, Some(after)) => after,
            _ => &mut self.log,
        }
    }

    /// The selected change of the log that has the focus.
    pub(crate) fn selected_change(&self) -> Option<&str> {
        match (self.focus, self.after.as_ref()) {
            (Part::After, Some(after)) => after.selected_change(),
            _ => self.log.selected_change(),
        }
    }

    /// Move the focus to the other log (when there are two).
    pub(crate) fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Part::In if self.after.is_some() => Part::After,
            _ => Part::In,
        };
    }
}

/// A jj string literal for a revset (`"name"`, escaped).
fn literal(name: &str) -> String {
    format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The local bookmark and all its remote copies.
pub(crate) fn tips(name: &str) -> String {
    let q = literal(name);
    format!("(bookmarks(exact:{q}) | remote_bookmarks(exact:{q}))")
}

/// Revsets of the "in the bookmark" log: the bookmark's own changes (with
/// `trunk()` as the base), and its recent history (when it has no own
/// changes, for example `main`). Neither contains changes after the
/// bookmark.
pub(crate) fn revsets(name: &str) -> (String, String) {
    let t = tips(name);
    (
        format!("trunk() | trunk()..{t}"),
        format!("ancestors({t}, 15)"),
    )
}

/// Revset of the "after the bookmark" log: the descendants of the local
/// bookmark that are ancestors of the working copy, without the changes
/// of the bookmark and its remote copies.
pub(crate) fn after(name: &str) -> String {
    let local = format!("bookmarks(exact:{})", literal(name));
    format!("({local}:: & ::@) ~ ::{}", tips(name))
}

/// Revset whose size tells whether the bookmark has own changes.
pub(crate) fn own_changes(name: &str) -> String {
    format!("trunk()..{}", tips(name))
}

/// One line about the bookmark on one remote, and the key that fixes it.
fn remote_status(view: &BookmarkView, remote: &str) -> (String, Option<(&'static str, String)>) {
    let row = &view.row;
    let Some(cell) = row.remote(remote) else {
        return if row.local.is_some() && remote == view.push_remote {
            (
                format!("not on {remote} yet"),
                Some(("p", "push".to_string())),
            )
        } else {
            (format!("not on {remote}"), None)
        };
    };
    let tracked = if cell.tracked { "" } else { " (not tracked)" };
    if row.local.is_none() {
        let id = cell.change_id.as_deref().unwrap_or("?");
        return (
            format!("at {}{tracked}", &id[..id.len().min(8)]),
            Some(("s", "switch: start work on it".to_string())),
        );
    }
    let plural = |n: u64| if n == 1 { "" } else { "s" };
    match (cell.local_ahead, cell.local_behind) {
        (Some(0), Some(0)) => (format!("same as local{tracked}"), None),
        (Some(a), Some(0)) => {
            let fix = (remote == view.push_remote).then(|| ("p", "push".to_string()));
            (
                format!("{a} local commit{} not on {remote}{tracked}", plural(a)),
                fix,
            )
        }
        (Some(0), Some(b)) => (
            format!(
                "{b} commit{} on {remote} that you do not have{tracked}",
                plural(b)
            ),
            Some(("y", "sync".to_string())),
        ),
        (Some(a), Some(b)) => (
            format!("diverged: {a} local, {b} on {remote}{tracked}"),
            Some(("y", "sync".to_string())),
        ),
        _ => (format!("unknown{tracked}"), None),
    }
}

fn summary_lines(view: &BookmarkView) -> Vec<Line<'static>> {
    let row = &view.row;
    let name_style = if row.protected {
        Style::default().fg(Color::Yellow).bold()
    } else {
        Style::default().fg(Color::Green).bold()
    };
    let mut first = vec![Span::styled(row.name.clone(), name_style)];
    match &row.local {
        Some(l) if l.conflict => first.push(Span::styled(
            "  local: CONFLICT (press y to sync)",
            Style::default().fg(Color::Red),
        )),
        Some(l) => {
            let id = l.change_id.as_deref().unwrap_or("?");
            first.push(Span::styled("  local ", dim()));
            first.push(Span::styled(
                id[..id.len().min(8)].to_string(),
                Style::default().fg(Color::Magenta),
            ));
        }
        None => first.push(Span::styled("  remote only", dim())),
    }
    if row.protected {
        first.push(Span::styled(
            "  protected: push it as a new bookmark",
            Style::default().fg(Color::Yellow),
        ));
    }
    let mut lines = vec![Line::from(first)];
    let width = view.remotes.iter().map(String::len).max().unwrap_or(6) + 2;
    for remote in &view.remotes {
        let (text, fix) = remote_status(view, remote);
        let mut spans = vec![
            Span::styled(format!("@{remote:<width$}"), dim()),
            Span::raw(text),
        ];
        if remote == &view.upstream_remote && remote != &view.push_remote {
            spans.push(Span::styled("  (forge)", dim()));
        }
        if let Some((key, label)) = fix {
            spans.push(Span::raw("   "));
            spans.push(Span::styled(key, key_style()));
            spans.push(Span::styled(format!(" {label}"), dim()));
        }
        lines.push(Line::from(spans));
    }
    lines
}

pub(crate) fn draw(frame: &mut Frame, area: Rect, view: &mut BookmarkView) {
    let summary = summary_lines(view);
    let h = u16::try_from(summary.len() + 2)
        .unwrap_or(u16::MAX)
        .min(area.height / 2);
    let [top, body] = Layout::vertical([Constraint::Length(h), Constraint::Min(3)]).areas(area);
    let block = Block::bordered()
        .title(" Bookmark ")
        .border_type(BorderType::Rounded)
        .border_style(border_style(false));
    frame.render_widget(Paragraph::new(summary).block(block), top);
    let name = &view.row.name;
    let in_title = if view.history_only {
        format!(" History of {name} (no own changes after trunk) ")
    } else {
        format!(" In {name} ")
    };
    let Some(after) = view.after.as_mut() else {
        view.log.draw(frame, body, true, &in_title);
        return;
    };
    // The later changes first: the two logs read as one graph, newest at
    // the top (or on the left).
    let [first, second] = if body.width >= WIDE {
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(body)
    } else {
        Layout::vertical([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(body)
    };
    let after_title = format!(" After {name}, not in it · b: set {name} here ");
    after.draw(frame, first, view.focus == Part::After, &after_title);
    view.log
        .draw(frame, second, view.focus == Part::In, &in_title);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revsets_quote_the_name() {
        assert_eq!(
            tips("fix/goals"),
            r#"(bookmarks(exact:"fix/goals") | remote_bookmarks(exact:"fix/goals"))"#
        );
        let (own, history) = revsets("a\"b");
        assert!(own.starts_with("trunk() | trunk()..(bookmarks(exact:\"a\\\"b\")"));
        assert!(history.starts_with("ancestors((bookmarks(exact:\"a\\\"b\")"));
        assert_eq!(
            after("b"),
            r#"(bookmarks(exact:"b"):: & ::@) ~ ::(bookmarks(exact:"b") | remote_bookmarks(exact:"b"))"#
        );
    }

    #[test]
    fn the_logs_do_not_mix() {
        // The "in" log has no path to the working copy any more.
        let (own, history) = revsets("b");
        assert!(!own.contains('@'), "{own}");
        assert!(!history.contains('@'), "{history}");
    }
}
