//! The keys of the home view in one place. The key menu (`?`), the footer
//! and the command preview read the name of a key and its effect from here,
//! so they always tell the same story.
//!
//! Each key that changes something states its effect on three things:
//!
//! - **files**: the files in your workspace directory (the working copy).
//! - **repo**: the local jj repo (changes, bookmarks, descriptions).
//! - **remote**: the remotes (Sundae, the forge) and the forge itself
//!   (pull requests, CI).
//!
//! The texts can contain placeholders that [`Words::fill`] replaces with
//! the names of this repo: `{push}`, `{upstream}`, `{fetch}`, `{forge}`,
//! `{tool}`, `{request}`, `{forward}` and `{bookmark}`.

use crossterm::event::KeyCode;

use crate::flow::Ctx;
use crate::jujutsu::remotes::Forge;

/// What a key does to your work. The key menu groups the keys by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    /// Only shows something.
    View,
    /// Changes the local repo or your files. The remotes do not change.
    Local,
    /// Talks to the remotes or the forge.
    Remote,
}

impl Group {
    pub(crate) const ALL: [Self; 3] = [Self::Remote, Self::Local, Self::View];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Remote => "Remote: talks to the remotes and the forge",
            Self::Local => "Local: changes this repo or your files, not the remotes",
            Self::View => "View: changes nothing",
        }
    }
}

/// The screens of the home view, for "where does this key work".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Home,
    Bookmark,
    Detail,
    OpLog,
}

const MAIN: &[Place] = &[Place::Home, Place::Bookmark, Place::Detail];
const LISTS: &[Place] = &[Place::Home, Place::Bookmark];
const BACK: &[Place] = &[Place::Bookmark, Place::Detail, Place::OpLog];
const DETAIL: &[Place] = &[Place::Detail];

/// One key of the home view.
#[derive(Debug)]
pub(crate) struct KeyInfo {
    /// The key as the user sees it.
    pub key: &'static str,
    /// The key that the menu sends when you select this entry.
    pub code: KeyCode,
    pub name: &'static str,
    pub group: Group,
    /// Effect on the files in the workspace directory. Empty: no effect.
    pub files: &'static str,
    /// Effect on the local repo. Empty: no effect.
    pub repo: &'static str,
    /// Effect on the remotes and the forge. Empty: no effect.
    pub remote: &'static str,
    pub places: &'static [Place],
}

impl KeyInfo {
    /// True when the key changes nothing.
    pub(crate) fn is_view(&self) -> bool {
        self.group == Group::View
    }
}

const NO_CHANGE: &str = "No change.";

/// Every key of the home view, in menu order inside each group.
pub(crate) const KEYS: &[KeyInfo] = &[
    // --- Remote ---------------------------------------------------------
    KeyInfo {
        key: "f",
        code: KeyCode::Char('f'),
        name: "Fetch from all remotes",
        group: Group::Remote,
        files: NO_CHANGE,
        repo: "Downloads new commits and updates the remote bookmarks \
               (for example main@{upstream}). jj moves a tracked local bookmark \
               forward when it has no commits of its own.",
        remote: "No change. dojo only downloads from {fetch}.",
        places: MAIN,
    },
    KeyInfo {
        key: "p",
        code: KeyCode::Char('p'),
        name: "Push the bookmark to {push}",
        group: Group::Remote,
        files: NO_CHANGE,
        repo: "Can give an undescribed change a description, create or move the \
               bookmark onto your work, and start a new empty change on top.",
        remote: "Uploads the bookmark to {push}.{forward} In the log pane, p pushes \
                 the bookmark of your current work.",
        places: MAIN,
    },
    KeyInfo {
        key: "y",
        code: KeyCode::Char('y'),
        name: "Sync the bookmark with {upstream}",
        group: Group::Remote,
        files: "Can change. When your working copy is on the bookmark, jj moves it \
                on top of the new commits, and your files show them. Conflicts \
                are possible. Your edits are not lost.",
        repo: "Fetches, then rebases your commits on {bookmark} on top of the \
               commits that others pushed to {bookmark} on {upstream}.",
        remote: "No change. Sync does not push. After the sync, the result box \
                 offers the push, and Enter runs it.",
        places: MAIN,
    },
    KeyInfo {
        key: "P",
        code: KeyCode::Char('P'),
        name: "Open a {request} on {forge}",
        group: Group::Remote,
        files: NO_CHANGE,
        repo: "Can push first, as p does.",
        remote: "Pushes {bookmark} when {push} does not have it yet. Then `{tool}` \
                 creates a {request} on {forge} from {bookmark} into the default \
                 branch. dojo does not open a browser: the result box shows the \
                 link that {tool} prints.",
        places: MAIN,
    },
    // --- Local ----------------------------------------------------------
    KeyInfo {
        key: "s",
        code: KeyCode::Char('s'),
        name: "Switch to the bookmark",
        group: Group::Local,
        files: "Change to the content of {bookmark}.",
        repo: "Starts a new empty change on top of {bookmark} (jj new). The edits \
               in your old change stay in that change. Nothing is lost.",
        remote: "No change. dojo fetches first when it does not know the bookmark.",
        places: MAIN,
    },
    KeyInfo {
        key: "n",
        code: KeyCode::Char('n'),
        name: "New change on top of the change",
        group: Group::Local,
        files: "Change to the content of the selected change.",
        repo: "Starts a new empty change on top of the selected change and makes \
               it your working copy.",
        remote: NO_CHANGE,
        places: MAIN,
    },
    KeyInfo {
        key: "e",
        code: KeyCode::Char('e'),
        name: "Edit the change",
        group: Group::Local,
        files: "Change to the content of the selected change.",
        repo: "Makes the selected change your working copy. New edits go into it.",
        remote: NO_CHANGE,
        places: MAIN,
    },
    KeyInfo {
        key: "d",
        code: KeyCode::Char('d'),
        name: "Describe the change",
        group: Group::Local,
        files: NO_CHANGE,
        repo: "Changes the description of the change. jj opens your editor.",
        remote: NO_CHANGE,
        places: MAIN,
    },
    KeyInfo {
        key: "S",
        code: KeyCode::Char('S'),
        name: "Squash the change into its parent",
        group: Group::Local,
        files: NO_CHANGE,
        repo: "Moves the edits of the change into its parent and removes the change.",
        remote: NO_CHANGE,
        places: MAIN,
    },
    KeyInfo {
        key: "x",
        code: KeyCode::Char('x'),
        name: "Split the change",
        group: Group::Local,
        files: NO_CHANGE,
        repo: "Splits the change in two. You select the parts in the diff editor.",
        remote: NO_CHANGE,
        places: MAIN,
    },
    KeyInfo {
        key: "a",
        code: KeyCode::Char('a'),
        name: "Abandon the change",
        group: Group::Local,
        files: "Can change. When the change is below your working copy, its edits \
                go away from your files.",
        repo: "Removes the change. Its children move to its parent. Undo (u) \
               brings it back.",
        remote: NO_CHANGE,
        places: MAIN,
    },
    KeyInfo {
        key: "b",
        code: KeyCode::Char('b'),
        name: "Set the bookmark to the change (jj bookmark set)",
        group: Group::Local,
        files: NO_CHANGE,
        repo: "Moves {bookmark} forward to the change that you select in the \
               \"After\" log. That change and the changes below it become part of \
               {bookmark}. jj refuses to move it backwards or sideways.",
        remote: "No change. Push (p) uploads the new place of {bookmark}.",
        places: &[Place::Bookmark],
    },
    KeyInfo {
        key: "u",
        code: KeyCode::Char('u'),
        name: "Undo the last jj operation",
        group: Group::Local,
        files: "Can change back to the state before the operation.",
        repo: "Reverts the last jj operation. This can be any jj command, not only \
               a dojo action. The operation log (o) shows it.",
        remote: "No change. A push or a pull request stays on the remote.",
        places: &[Place::Home, Place::Bookmark, Place::Detail, Place::OpLog],
    },
    // --- View -----------------------------------------------------------
    KeyInfo {
        key: "Enter",
        code: KeyCode::Enter,
        name: "Open the selected change or bookmark",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: LISTS,
    },
    KeyInfo {
        key: "Tab",
        code: KeyCode::Tab,
        name: "Next pane",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: &[Place::Home, Place::Bookmark, Place::Detail],
    },
    KeyInfo {
        key: "w",
        code: KeyCode::Char('w'),
        name: "Workspaces: create, switch, sync, close",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: MAIN,
    },
    KeyInfo {
        key: "o",
        code: KeyCode::Char('o'),
        name: "Operation log (what jj and dojo did)",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: MAIN,
    },
    KeyInfo {
        key: "J",
        code: KeyCode::Char('J'),
        name: "Next file",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: DETAIL,
    },
    KeyInfo {
        key: "K",
        code: KeyCode::Char('K'),
        name: "Previous file",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: DETAIL,
    },
    KeyInfo {
        key: "]",
        code: KeyCode::Char(']'),
        name: "Next hunk",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: DETAIL,
    },
    KeyInfo {
        key: "[",
        code: KeyCode::Char('['),
        name: "Previous hunk",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: DETAIL,
    },
    KeyInfo {
        key: "v",
        code: KeyCode::Char('v'),
        name: "Show all of the description, or less",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: DETAIL,
    },
    KeyInfo {
        key: "r",
        code: KeyCode::Char('r'),
        name: "Refresh",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: MAIN,
    },
    KeyInfo {
        key: "Esc",
        code: KeyCode::Esc,
        name: "Go back",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: BACK,
    },
    KeyInfo {
        key: "q",
        code: KeyCode::Char('q'),
        name: "Quit dojo",
        group: Group::View,
        files: "",
        repo: "",
        remote: "",
        places: &[Place::Home],
    },
];

/// The keys that work on a screen, in menu order (grouped).
pub(crate) fn keys_for(place: Place) -> Vec<&'static KeyInfo> {
    Group::ALL
        .iter()
        .flat_map(|g| {
            KEYS.iter()
                .filter(move |k| k.group == *g && k.places.contains(&place))
        })
        .collect()
}

/// The entry of a key.
pub(crate) fn info(key: &str) -> Option<&'static KeyInfo> {
    KEYS.iter().find(|k| k.key == key)
}

/// The names of this repo's remotes and forge, for the placeholders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Words {
    /// The remote that dojo pushes to (`sundae` in a Sundae session).
    pub push: String,
    /// The forge remote that sync rebases onto (`origin`).
    pub upstream: String,
    /// All remotes, for "fetches from sundae and origin".
    pub fetch: Vec<String>,
    /// True when the push remote is a Sundae server that forwards pushes.
    pub sundae: bool,
    pub forge: Option<Forge>,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            push: "the push remote".to_string(),
            upstream: "the forge".to_string(),
            fetch: Vec::new(),
            sundae: false,
            forge: None,
        }
    }
}

impl Words {
    pub(crate) fn from_ctx(ctx: &Ctx) -> Self {
        let forge = ctx
            .remotes
            .forge()
            .and_then(|r| crate::jujutsu::remotes::forge_of_url(&r.fetch_url))
            .map(|(f, _, _)| f);
        Self {
            push: ctx.remotes.push.clone(),
            upstream: ctx.remotes.upstream.clone(),
            fetch: ctx.remotes.fetch.clone(),
            sundae: ctx.remotes.sundae,
            forge,
        }
    }

    /// "GitHub", "GitLab", or "the forge".
    pub(crate) fn forge_name(&self) -> &'static str {
        match self.forge {
            Some(Forge::GitHub) => "GitHub",
            Some(Forge::GitLab) => "GitLab",
            None => "the forge",
        }
    }

    /// "pull request" (GitHub) or "merge request" (GitLab).
    pub(crate) fn request(&self) -> &'static str {
        match self.forge {
            Some(Forge::GitLab) => "merge request",
            _ => "pull request",
        }
    }

    /// Short form for the footer: "PR" or "MR".
    pub(crate) fn request_short(&self) -> &'static str {
        match self.forge {
            Some(Forge::GitLab) => "MR",
            _ => "PR",
        }
    }

    fn tool(&self) -> &'static str {
        match self.forge {
            Some(Forge::GitHub) => "gh pr create",
            Some(Forge::GitLab) => "glab mr create",
            None => "gh or glab",
        }
    }

    fn forward(&self) -> String {
        if self.sundae && self.push != self.upstream {
            format!(
                " Sundae forwards it to {} ({}) in the same push. The forge can start CI.",
                self.upstream,
                self.forge_name()
            )
        } else {
            String::new()
        }
    }

    fn fetch_list(&self) -> String {
        match self.fetch.as_slice() {
            [] => "the remotes".to_string(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        }
    }

    /// Replace the placeholders. `bookmark`: the bookmark of the action;
    /// `None` uses "the bookmark".
    // The `{name}` strings are dojo placeholders, not format arguments.
    #[allow(clippy::literal_string_with_formatting_args)]
    pub(crate) fn fill(&self, text: &str, bookmark: Option<&str>) -> String {
        text.replace("{push}", &self.push)
            .replace("{upstream}", &self.upstream)
            .replace("{fetch}", &self.fetch_list())
            .replace("{forge}", self.forge_name())
            .replace("{tool}", self.tool())
            .replace("{request}", self.request())
            .replace("{forward}", &self.forward())
            .replace("{bookmark}", bookmark.unwrap_or("the bookmark"))
    }
}

/// The effect of an action, with the placeholders filled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Effect {
    pub files: String,
    pub repo: String,
    pub remote: String,
}

impl Effect {
    pub(crate) fn of(info: &KeyInfo, words: &Words, bookmark: Option<&str>) -> Option<Self> {
        if info.is_view() {
            return None;
        }
        Some(Self {
            files: words.fill(info.files, bookmark),
            repo: words.fill(info.repo, bookmark),
            remote: words.fill(info.remote, bookmark),
        })
    }

    /// `(label, text)` rows for display.
    pub(crate) fn rows(&self) -> [(&'static str, &str); 3] {
        [
            ("Your files", self.files.as_str()),
            ("Local repo", self.repo.as_str()),
            ("Remotes", self.remote.as_str()),
        ]
    }
}

/// Word-wrap `text` to `width` columns. Continuation lines start with
/// `indent` spaces. Words longer than a line are not cut.
pub(crate) fn wrap(text: &str, width: usize, indent: usize) -> Vec<String> {
    use unicode_width::UnicodeWidthStr;
    let width = width.max(indent + 8);
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    // True while the current line has no word yet.
    let mut empty = true;
    for word in text.split_whitespace() {
        let w = UnicodeWidthStr::width(word);
        if !empty && used + 1 + w > width {
            lines.push(std::mem::replace(&mut line, " ".repeat(indent)));
            used = indent;
            empty = true;
        }
        if !empty {
            line.push(' ');
            used += 1;
        }
        line.push_str(word);
        used += w;
        empty = false;
    }
    if !empty {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> Words {
        Words {
            push: "sundae".into(),
            upstream: "origin".into(),
            fetch: vec!["sundae".into(), "origin".into()],
            sundae: true,
            forge: Some(Forge::GitHub),
        }
    }

    #[test]
    fn keys_are_unique_and_described() {
        for (i, k) in KEYS.iter().enumerate() {
            assert!(
                KEYS[i + 1..].iter().all(|o| o.key != k.key),
                "duplicate key {}",
                k.key
            );
            if !k.is_view() {
                assert!(!k.files.is_empty(), "{}: no files effect", k.key);
                assert!(!k.repo.is_empty(), "{}: no repo effect", k.key);
                assert!(!k.remote.is_empty(), "{}: no remote effect", k.key);
            }
        }
    }

    #[test]
    fn home_menu_has_workspaces_and_groups_in_order() {
        let keys = keys_for(Place::Home);
        assert!(keys.iter().any(|k| k.key == "w"));
        let groups: Vec<Group> = keys.iter().map(|k| k.group).collect();
        let first_local = groups.iter().position(|g| *g == Group::Local).unwrap();
        let first_view = groups.iter().position(|g| *g == Group::View).unwrap();
        assert!(groups[..first_local].iter().all(|g| *g == Group::Remote));
        assert!(first_local < first_view);
        // Detail-only keys are not on the home screen.
        assert!(keys.iter().all(|k| k.key != "J"));
    }

    #[test]
    fn placeholders_name_the_remotes_and_the_forge() {
        let w = words();
        let pr = info("P").unwrap();
        assert_eq!(w.fill(pr.name, None), "Open a pull request on GitHub");
        let e = Effect::of(pr, &w, Some("fix/goals")).unwrap();
        assert!(e.remote.contains("`gh pr create`"), "{}", e.remote);
        assert!(e.remote.contains("from fix/goals"), "{}", e.remote);
        let push = Effect::of(info("p").unwrap(), &w, None).unwrap();
        assert!(
            push.remote
                .contains("Sundae forwards it to origin (GitHub)")
        );
        let sync = Effect::of(info("y").unwrap(), &w, Some("b")).unwrap();
        assert!(sync.repo.contains("pushed to b on origin"), "{}", sync.repo);
        assert!(sync.remote.starts_with("No change"));
        let gitlab = Words {
            forge: Some(Forge::GitLab),
            ..words()
        };
        assert_eq!(gitlab.fill(pr.name, None), "Open a merge request on GitLab");
        assert!(
            Effect::of(info("f").unwrap(), &w, None)
                .unwrap()
                .remote
                .contains("from sundae and origin")
        );
        assert!(Effect::of(info("w").unwrap(), &w, None).is_none());
    }

    #[test]
    fn wrap_indents_continuation_lines() {
        let lines = wrap("one two three four five six", 12, 4);
        assert_eq!(
            lines,
            vec!["one two", "    three", "    four", "    five six"]
        );
        assert!(lines.iter().all(|l| l.len() <= 12));
    }
}
