use std::time::{Duration, Instant};

use iced::Task;

use super::{Message, Shell};
use crate::hand::Plan;
use crate::{apps, bar, niri};

// An app slow to start still comes to hand; a window much later is left where niri put it.
const WAIT: Duration = Duration::from_secs(30);

impl Shell {
    pub(super) fn hand(&mut self, app: &str) -> Task<Message> {
        let Some(state) = &self.niri else {
            return Task::none();
        };
        match crate::hand::toggle(state, |id| self.is_app(id, app)) {
            Plan::Ask(asked) => niri::send_all(asked),
            Plan::Start => {
                self.hand_waiting = Some((app.to_owned(), Instant::now()));
                if apps::find(&self.apps, app).is_some() {
                    self.launch(app, false)
                } else {
                    self.spawn(app)
                }
            }
        }
    }

    // A window niri just opened: brought to hand if it's the app `apolline hand` started.
    pub(super) fn hand_opened(&mut self, window: u64) -> Task<Message> {
        let Some((app, since)) = &self.hand_waiting else {
            return Task::none();
        };
        if since.elapsed() > WAIT {
            self.hand_waiting = None;
            return Task::none();
        }
        let Some(state) = &self.niri else {
            return Task::none();
        };
        let (Some(opened), Some(here)) = (state.window(window), state.focused_workspace()) else {
            return Task::none();
        };
        if !opened
            .app_id
            .as_deref()
            .is_some_and(|id| self.is_app(id, app))
        {
            return Task::none();
        }
        let asked = crate::hand::bring(state, opened, here);
        self.hand_waiting = None;
        niri::send_all(asked)
    }

    // A window's app id against what the key named: the id itself, or the same launcher entry.
    fn is_app(&self, id: &str, app: &str) -> bool {
        id.eq_ignore_ascii_case(app)
            || bar::app_key(&self.apps, id) == bar::app_key(&self.apps, app)
    }
}
