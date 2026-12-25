//! The grown-ups' update dialog. The updater owns the download and installation.
use gpui_mobile_updater::{Reason, State};

pub(crate) struct Panel {
    pub title: String,
    pub message: String,
    pub action: &'static str,
    pub dismiss: &'static str,
    pub percent: Option<u8>,
}

fn size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{}\u{a0}KB", bytes.div_ceil(1000))
    } else {
        format!("{:.1}\u{a0}MB", bytes as f64 / 1_000_000.)
    }
}

fn failure(reason: Reason) -> &'static str {
    match reason {
        Reason::Network => "The download stopped. Check your internet connection.",
        Reason::Storage => "Free up some space on this device and try again.",
        Reason::Damaged => "The download was damaged. Download a fresh copy.",
        Reason::Rejected => "The download isn't a valid update for this copy of Click Clack.",
        Reason::Blocked => "This device blocked the update.",
        Reason::Incompatible => "This device can't run the new version.",
        Reason::System => "Android couldn't install the update.",
    }
}

pub(crate) fn panel(state: &State) -> Panel {
    let mut view = Panel {
        title: "Click Clack".into(),
        message: String::new(),
        action: "",
        dismiss: "Close",
        percent: None,
    };
    match state {
        State::Idle => {
            view.message = "Updates are unavailable. Restart the game and try again.".into()
        }
        State::Checking => view.message = "Checking for updates…".into(),
        State::Current => {
            view.title = "Up to date".into();
            view.message =
                "You're running the latest version of Click Clack for this device.".into();
        }
        State::Unreachable => {
            view.title = "Couldn't check for updates".into();
            view.message =
                "Try again later or check your connection. You can still play offline.".into();
            view.action = "Try again";
        }
        State::Available(update) => {
            view.title = format!("Click Clack {}", update.version);
            view.message = format!("{} download", size(update.size));
            if let Some(notes) = &update.notes {
                view.message.push_str(&format!("\n\n{notes}"));
            }
            view.action = "Update";
            view.dismiss = "Not now";
        }
        State::Permission(_) => {
            view.title = "Allow updates".into();
            view.message = "Android needs permission for Click Clack to install its updates. Turn on “Allow from this source”, then return to the game to continue.".into();
            view.action = "Open settings";
            view.dismiss = "Not now";
        }
        State::Downloading { update, done } => {
            let percent = (done.saturating_mul(100) / update.size.max(1)).min(100) as u8;
            view.title = format!("Downloading {}", update.version);
            view.message = format!("{percent}% of {}", size(update.size));
            view.percent = Some(percent);
            view.dismiss = "Cancel download";
        }
        State::Installing(update) => {
            view.title = format!("Installing {}", update.version);
            view.message =
                "Click Clack will close to finish the update. Open it again to play.".into();
        }
        State::Confirming(_) => {
            view.title = "Confirm the update".into();
            view.message = "Choose Update when Android asks to install Click Clack.".into();
            view.action = "Ask again";
            view.dismiss = "Not now";
        }
        State::Failed(_, reason) => {
            view.title = "Update failed".into();
            view.message = failure(*reason).into();
            view.action = "Try again";
        }
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_mobile_updater::{Notes, Update};

    fn release() -> Update {
        Update {
            version: "3.2.1".into(),
            size: 30_980_000,
            notes: Notes::parse("New toys\n• More bells\n• More balls\nEnjoy!"),
        }
    }

    #[test]
    fn offers_preserve_the_whole_ordered_list_and_support_older_releases() {
        let mut update = release();
        let offer = panel(&State::Available(update.clone()));
        assert_eq!(offer.title, "Click Clack 3.2.1");
        assert!(offer.message.starts_with("31.0\u{a0}MB download"));
        assert!(
            offer
                .message
                .ends_with("New toys\n• More bells\n• More balls\nEnjoy!")
        );
        assert_eq!((offer.action, offer.dismiss), ("Update", "Not now"));
        update.notes = None;
        update.size = 123_456;
        let old = panel(&State::Available(update));
        assert_eq!(old.message, "124\u{a0}KB download");
        assert_eq!(old.action, "Update");
    }

    #[test]
    fn only_a_download_has_progress_and_can_be_stopped() {
        let update = release();
        let downloading = panel(&State::Downloading {
            update: update.clone(),
            done: update.size / 2,
        });
        assert_eq!(downloading.percent, Some(50));
        assert_eq!(downloading.message, "50% of 31.0\u{a0}MB");
        assert_eq!(downloading.dismiss, "Cancel download");
        assert_eq!(
            panel(&State::Permission(update.clone())).action,
            "Open settings"
        );
        assert_eq!(
            panel(&State::Confirming(update.clone())).action,
            "Ask again"
        );
        for state in [
            State::Idle,
            State::Checking,
            State::Current,
            State::Installing(update),
        ] {
            let view = panel(&state);
            assert!(view.percent.is_none() && view.action.is_empty());
            assert_eq!(view.dismiss, "Close");
            assert!(!view.message.is_empty());
        }
    }

    #[test]
    fn every_failure_explains_what_happened_and_allows_a_retry() {
        let mut messages = std::collections::HashSet::new();
        for reason in [
            Reason::Network,
            Reason::Storage,
            Reason::Damaged,
            Reason::Rejected,
            Reason::Blocked,
            Reason::Incompatible,
            Reason::System,
        ] {
            let view = panel(&State::Failed(release(), reason));
            assert!(messages.insert(view.message));
            assert_eq!(view.action, "Try again");
        }
        let offline = panel(&State::Unreachable);
        assert!(offline.message.contains("play offline"));
        assert_eq!(offline.action, "Try again");
    }
}
