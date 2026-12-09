// At hand: one key brings an app's window to where you are, floating in the middle, and the
// same key puts it away again, into a workspace of its own at the end of the screen's list.

use apolline_niri::{POCKET, Request, State, Window};

// How much of the screen a window brought to hand takes when it starts floating, in percent.
const WIDTH: u8 = 60;
const HEIGHT: u8 = 70;

#[derive(Debug, PartialEq)]
pub enum Plan {
    // Nothing of the app is open: start it, and bring its window when niri opens it.
    Start,
    Ask(Vec<Request>),
}

// What the key does now, for windows whose app id `ours` says are the app's. Of several, the
// one focused last is the one that comes.
pub fn toggle(state: &State, ours: impl Fn(&str) -> bool) -> Plan {
    let Some(here) = state.focused_workspace() else {
        return Plan::Ask(Vec::new());
    };
    let Some(window) = state
        .recent()
        .into_iter()
        .find(|w| w.app_id.as_deref().is_some_and(&ours))
    else {
        return Plan::Start;
    };
    if window.is_focused && window.workspace_id == Some(here) {
        Plan::Ask(put_away(state, window.id))
    } else {
        Plan::Ask(bring(state, window, here))
    }
}

pub fn bring(state: &State, window: &Window, here: u64) -> Vec<Request> {
    let id = window.id;
    let mut asked = Vec::new();
    if window.workspace_id != Some(here) {
        asked.push(Request::MoveWindowToWorkspace {
            window: id,
            workspace: here,
        });
    }
    // A window already floating keeps the size it was given.
    if !window.is_floating {
        asked.extend([
            Request::MoveWindowToFloating(id),
            Request::SetWindowWidth(id, WIDTH),
            Request::SetWindowHeight(id, HEIGHT),
        ]);
    }
    asked.extend([Request::CenterWindow(id), Request::FocusWindow(id)]);
    // The pocket goes with its last window: unnamed and empty, niri takes it away.
    if let Some(pocket) = state.pocket()
        && pocket.id != here
        && window.workspace_id == Some(pocket.id)
        && state.windows_on(pocket.id).len() == 1
    {
        asked.push(Request::UnsetWorkspaceName(pocket.id));
    }
    asked
}

fn put_away(state: &State, window: u64) -> Vec<Request> {
    if let Some(pocket) = state.pocket() {
        let mut asked = vec![Request::MoveWindowToWorkspace {
            window,
            workspace: pocket.id,
        }];
        asked.extend(
            state
                .pocket_moved()
                .map(|index| Request::MoveWorkspaceToIndex {
                    workspace: pocket.id,
                    index,
                }),
        );
        return asked;
    }
    // niri keeps an empty workspace at the end of each screen. It becomes the pocket and niri
    // adds another after it, so the workspaces you count with stay where they were.
    let Some(last) = state
        .workspaces_on(state.focused_output())
        .last()
        .filter(|w| !state.is_busy(w.id))
        .map(|w| w.id)
    else {
        return Vec::new();
    };
    vec![
        Request::MoveWindowToWorkspace {
            window,
            workspace: last,
        },
        Request::SetWorkspaceName {
            workspace: last,
            name: POCKET.to_owned(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use apolline_niri::Event;

    // One screen: workspaces 1 and 2 with windows, 3 empty at the end, or the pocket as 3 and
    // the empty one as 4.
    fn state(windows: &str, pocket: bool) -> State {
        let mut workspaces = vec![
            r#"{"id":1,"idx":1,"name":null,"output":"eDP-1","is_active":true,"is_focused":true}"#,
            r#"{"id":2,"idx":2,"name":null,"output":"eDP-1","is_active":false,"is_focused":false}"#,
        ];
        if pocket {
            workspaces.push(r#"{"id":3,"idx":3,"name":"apolline-hand","output":"eDP-1","is_active":false,"is_focused":false}"#);
            workspaces.push(r#"{"id":4,"idx":4,"name":null,"output":"eDP-1","is_active":false,"is_focused":false}"#);
        } else {
            workspaces.push(r#"{"id":3,"idx":3,"name":null,"output":"eDP-1","is_active":false,"is_focused":false}"#);
        }
        let mut state = State::default();
        for line in [
            format!(
                r#"{{"WorkspacesChanged":{{"workspaces":[{}]}}}}"#,
                workspaces.join(",")
            ),
            format!(r#"{{"WindowsChanged":{{"windows":[{windows}]}}}}"#),
        ] {
            state.apply(Event::parse(&line).unwrap());
        }
        state
    }

    fn window(id: u64, app: &str, workspace: u64, focused: bool, floating: bool) -> String {
        format!(
            r#"{{"id":{id},"title":null,"app_id":"{app}","workspace_id":{workspace},"is_focused":{focused},"is_floating":{floating}}}"#
        )
    }

    fn telegram(app: &str) -> bool {
        app == "org.telegram.desktop"
    }

    #[test]
    fn nothing_open_starts_the_app() {
        let state = state(&window(1, "foot", 1, true, false), false);
        assert_eq!(toggle(&state, telegram), Plan::Start);
    }

    #[test]
    fn a_tiled_window_elsewhere_comes_floating_and_centered() {
        let windows = [
            window(1, "foot", 1, true, false),
            window(2, "org.telegram.desktop", 2, false, false),
        ]
        .join(",");
        assert_eq!(
            toggle(&state(&windows, false), telegram),
            Plan::Ask(vec![
                Request::MoveWindowToWorkspace {
                    window: 2,
                    workspace: 1
                },
                Request::MoveWindowToFloating(2),
                Request::SetWindowWidth(2, 60),
                Request::SetWindowHeight(2, 70),
                Request::CenterWindow(2),
                Request::FocusWindow(2),
            ])
        );
    }

    #[test]
    fn the_first_put_away_names_the_empty_workspace_at_the_end() {
        let windows = [
            window(1, "foot", 1, false, false),
            window(2, "org.telegram.desktop", 1, true, true),
        ]
        .join(",");
        assert_eq!(
            toggle(&state(&windows, false), telegram),
            Plan::Ask(vec![
                Request::MoveWindowToWorkspace {
                    window: 2,
                    workspace: 3
                },
                Request::SetWorkspaceName {
                    workspace: 3,
                    name: POCKET.into()
                },
            ])
        );
    }

    #[test]
    fn the_last_window_out_of_the_pocket_takes_its_name_away() {
        let windows = [
            window(1, "foot", 1, true, false),
            window(2, "org.telegram.desktop", 3, false, true),
        ]
        .join(",");
        assert_eq!(
            toggle(&state(&windows, true), telegram),
            Plan::Ask(vec![
                Request::MoveWindowToWorkspace {
                    window: 2,
                    workspace: 1
                },
                Request::CenterWindow(2),
                Request::FocusWindow(2),
                Request::UnsetWorkspaceName(3),
            ])
        );
        let two = [
            window(1, "foot", 1, true, false),
            window(2, "org.telegram.desktop", 3, false, true),
            window(5, "obsidian", 3, false, true),
        ]
        .join(",");
        let Plan::Ask(asked) = toggle(&state(&two, true), telegram) else {
            panic!("it's open");
        };
        assert!(!asked.contains(&Request::UnsetWorkspaceName(3)));
    }

    #[test]
    fn the_pocket_is_left_out_of_the_workspaces_the_bar_counts() {
        let state = state(&window(1, "foot", 1, true, false), true);
        let ids: Vec<u64> = state.workspaces().iter().map(|w| w.id).collect();
        assert_eq!(ids, [1, 2, 4]);
        assert_eq!(state.pocket().map(|w| w.id), Some(3));
        assert_eq!(state.pocket_moved(), None);
    }
}

// Run by tools/niri-place.sh against a real niri with three foot windows open.
#[cfg(test)]
mod live {
    use super::*;
    use apolline_niri::Event;
    use std::io::{BufRead, BufReader, Write};

    fn niri(what: &str) -> String {
        let out = std::process::Command::new("niri")
            .args(["msg", "-j", what])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    }

    fn ask(request: Request) {
        let path = apolline_niri::socket().unwrap();
        let mut stream = std::os::unix::net::UnixStream::connect(path).unwrap();
        stream.write_all(request.clone().line().as_bytes()).unwrap();
        let mut reply = String::new();
        BufReader::new(stream).read_line(&mut reply).unwrap();
        assert!(apolline_niri::is_ok(&reply), "{request:?}: {reply}");
    }

    fn now() -> State {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let mut state = State::default();
        for line in [
            format!(
                r#"{{"WorkspacesChanged":{{"workspaces":{}}}}}"#,
                niri("workspaces")
            ),
            format!(r#"{{"WindowsChanged":{{"windows":{}}}}}"#, niri("windows")),
        ] {
            state.apply(Event::parse(&line).unwrap());
        }
        state
    }

    fn press(app: &str) -> State {
        match toggle(&now(), |id| id == app) {
            Plan::Ask(asked) => asked.into_iter().for_each(ask),
            Plan::Start => panic!("{app} isn't open"),
        }
        now()
    }

    fn of<'a>(state: &'a State, app: &str) -> &'a Window {
        state
            .all_windows()
            .into_iter()
            .find(|w| w.app_id.as_deref() == Some(app))
            .unwrap()
    }

    #[test]
    fn a_real_niri_brings_it_and_puts_it_away() {
        if std::env::var_os("APOLLINE_NIRI_PLACE").is_none() {
            return;
        }
        let here = now().focused_workspace().unwrap();
        let state = press("place-a");
        let a = of(&state, "place-a");
        assert!(a.is_focused && a.is_floating, "{a:#?}");
        assert_eq!(a.workspace_id, Some(here));

        // Counted after it came: the workspace it left, empty now, is gone.
        let counted = state.workspaces().len();
        let state = press("place-a");
        let pocket = state.pocket().expect("a pocket");
        assert_eq!(of(&state, "place-a").workspace_id, Some(pocket.id));
        assert_eq!(
            state.workspaces().len(),
            counted,
            "{:#?}",
            state.workspaces()
        );
        assert_eq!(state.pocket_moved(), None, "{:#?}", state.pocket());

        // A workspace of yours opens after the pocket; the next put-away moves the pocket last.
        let end = state.workspaces().last().unwrap().id;
        let c = of(&state, "place-c").id;
        ask(Request::MoveWindowToWorkspace {
            window: c,
            workspace: end,
        });
        ask(Request::FocusWindow(c));
        assert!(now().pocket_moved().is_some());
        let state = press("place-b");
        let b = of(&state, "place-b");
        assert!(b.is_focused && b.is_floating, "{b:#?}");
        let state = press("place-b");
        assert_eq!(state.pocket_moved(), None, "{:#?}", state.pocket());
        assert_eq!(state.windows_on(state.pocket().unwrap().id).len(), 2);

        press("place-a");
        let state = press("place-b");
        assert!(state.pocket().is_none(), "{:#?}", state.pocket());
        let b = of(&state, "place-b");
        assert!(b.is_focused && b.is_floating, "{b:#?}");
    }
}
