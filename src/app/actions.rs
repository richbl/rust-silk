//! Window actions (menu items and keyboard shortcuts)

use relm4::actions::{AccelsPlus, RelmAction, RelmActionGroup};
use relm4::adw;
use relm4::adw::prelude::*;
use relm4::prelude::*;

use super::format::FormatKind;
use super::search::SearchCommand;
use super::{Action, App, Msg};

// The action types used by the `menu!` macro in `component.rs` must be visible to the parent module
relm4::new_action_group!(pub(super) WinActions, "win");
relm4::new_stateless_action!(pub(super) NewAction, WinActions, "new");
relm4::new_stateless_action!(pub(super) PrintAction, WinActions, "print");
relm4::new_stateless_action!(pub(super) OpenAction, WinActions, "open");
relm4::new_stateless_action!(pub(super) SaveAction, WinActions, "save");
relm4::new_stateless_action!(pub(super) SaveAsAction, WinActions, "save-as");
relm4::new_stateless_action!(pub(super) PreferencesAction, WinActions, "preferences");
relm4::new_stateless_action!(pub(super) AboutAction, WinActions, "about");
relm4::new_stateless_action!(pub(super) FindAction, WinActions, "find");
relm4::new_stateless_action!(pub(super) FindReplaceAction, WinActions, "find-replace");
relm4::new_stateless_action!(pub(super) FindNextAction, WinActions, "find-next");
relm4::new_stateless_action!(pub(super) FindPreviousAction, WinActions, "find-previous");
relm4::new_stateless_action!(pub(super) FormatBoldAction, WinActions, "format-bold");
relm4::new_stateless_action!(pub(super) FormatItalicAction, WinActions, "format-italic");
relm4::new_stateless_action!(pub(super) FormatStrikethroughAction, WinActions, "format-strikethrough");
relm4::new_stateless_action!(pub(super) FormatCodeAction, WinActions, "format-code");
relm4::new_stateless_action!(pub(super) FormatHeadingAction, WinActions, "format-heading");
relm4::new_stateless_action!(pub(super) FormatQuoteAction, WinActions, "format-quote");
relm4::new_stateless_action!(pub(super) FormatBulletsAction, WinActions, "format-bullets");
relm4::new_stateless_action!(pub(super) FormatNumberedAction, WinActions, "format-numbered");
relm4::new_stateless_action!(pub(super) FormatTasksAction, WinActions, "format-tasks");
relm4::new_stateless_action!(pub(super) FormatOutdentAction, WinActions, "format-outdent");
relm4::new_stateless_action!(pub(super) FormatIndentAction, WinActions, "format-indent");
relm4::new_stateless_action!(pub(super) FormatLinkAction, WinActions, "format-link");
relm4::new_stateless_action!(pub(super) FormatImageAction, WinActions, "format-image");
relm4::new_stateless_action!(pub(super) InsertImageAction, WinActions, "insert-image");

// Set keyboard shortcuts for the actions
fn set_accelerators(app: &gtk::Application) {
    app.set_accelerators_for_action::<NewAction>(&["<Primary>n"]);
    app.set_accelerators_for_action::<OpenAction>(&["<Primary>o"]);
    app.set_accelerators_for_action::<SaveAction>(&["<Primary>s"]);
    app.set_accelerators_for_action::<SaveAsAction>(&["<Primary><Shift>s"]);
    app.set_accelerators_for_action::<PrintAction>(&["<Primary>p"]);
    app.set_accelerators_for_action::<PreferencesAction>(&["<Primary>comma"]);
    app.set_accelerators_for_action::<FindAction>(&["<Primary>f"]);
    app.set_accelerators_for_action::<FindReplaceAction>(&["<Primary>h"]);
    app.set_accelerators_for_action::<FindNextAction>(&["F3", "<Primary>g"]);
    app.set_accelerators_for_action::<FindPreviousAction>(&["<Shift>F3", "<Primary><Shift>g"]);
    app.set_accelerators_for_action::<FormatBoldAction>(&["<Primary>b"]);
    app.set_accelerators_for_action::<FormatItalicAction>(&["<Primary>i"]);
    app.set_accelerators_for_action::<FormatLinkAction>(&["<Primary>k"]);
    app.set_accelerators_for_action::<FormatStrikethroughAction>(&["<Primary><Shift>x"]);
    app.set_accelerators_for_action::<FormatCodeAction>(&["<Primary>e"]);
    app.set_accelerators_for_action::<FormatOutdentAction>(&["<Primary>bracketleft"]);
    app.set_accelerators_for_action::<FormatIndentAction>(&["<Primary>bracketright"]);
    app.set_accels_for_action("window.close", &["<Primary>w", "<Primary>q"]);
}

// Register window actions and keyboard shortcuts
pub(super) fn register_window_actions(
    root: &adw::ApplicationWindow,
    sender: &ComponentSender<App>,
) {
    let mut actions = RelmActionGroup::<WinActions>::new();

    macro_rules! action {
        ($ty:ty, $msg:expr) => {{
            let sender = sender.clone();
            actions.add_action(RelmAction::<$ty>::new_stateless(move |_| {
                sender.input($msg)
            }));
        }};
    }

    action!(NewAction, Msg::Request(Action::New));
    action!(OpenAction, Msg::Request(Action::Open));
    action!(SaveAction, Msg::Save(None));
    action!(SaveAsAction, Msg::SaveAs(None));
    action!(PrintAction, Msg::Print);
    action!(PreferencesAction, Msg::ShowPreferences);
    action!(AboutAction, Msg::ShowAbout);
    action!(FindAction, Msg::Search(SearchCommand::Find));
    action!(FindReplaceAction, Msg::Search(SearchCommand::Replace));
    action!(FindNextAction, Msg::Search(SearchCommand::Next));
    action!(FindPreviousAction, Msg::Search(SearchCommand::Previous));
    action!(FormatBoldAction, Msg::Format(FormatKind::Bold));
    action!(FormatItalicAction, Msg::Format(FormatKind::Italic));
    action!(
        FormatStrikethroughAction,
        Msg::Format(FormatKind::Strikethrough)
    );
    action!(FormatCodeAction, Msg::Format(FormatKind::Code));
    action!(FormatHeadingAction, Msg::Format(FormatKind::Heading));
    action!(FormatQuoteAction, Msg::Format(FormatKind::Quote));
    action!(FormatBulletsAction, Msg::Format(FormatKind::Bullets));
    action!(FormatNumberedAction, Msg::Format(FormatKind::Numbered));
    action!(FormatTasksAction, Msg::Format(FormatKind::Tasks));
    action!(FormatOutdentAction, Msg::Format(FormatKind::Outdent));
    action!(FormatIndentAction, Msg::Format(FormatKind::Indent));
    action!(FormatLinkAction, Msg::Format(FormatKind::Link));
    action!(FormatImageAction, Msg::Format(FormatKind::Image));
    action!(InsertImageAction, Msg::InsertImage);
    actions.register_for_widget(root);

    let app = relm4::main_application();
    set_accelerators(&app);
}
