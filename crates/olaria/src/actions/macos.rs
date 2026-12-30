//! Shortcuts on macOS: the ones of Visual Studio, with `Ctrl`, plus the same ones with `Cmd`.

use gpui_kit::{
    App, KeyBinding,
    base::input::{AddCursorAbove, AddCursorBelow},
    component::input,
};

/// The kit gives text fields the `Ctrl` keys of Windows only outside macOS.
pub fn bind_text_keys(cx: &mut App) {
    let context = Some("Input");
    cx.bind_keys([
        KeyBinding::new("ctrl-a", input::SelectAll, context),
        KeyBinding::new("ctrl-c", input::Copy, context),
        KeyBinding::new("ctrl-x", input::Cut, context),
        KeyBinding::new("ctrl-v", input::Paste, context),
        KeyBinding::new("ctrl-z", input::Undo, context),
        KeyBinding::new("ctrl-y", input::Redo, context),
        KeyBinding::new("ctrl-f", input::Search, context),
        KeyBinding::new("ctrl-h", input::Replace, context),
        KeyBinding::new("ctrl-.", input::ToggleCodeActions, context),
        KeyBinding::new("ctrl-home", input::MoveToStart, context),
        KeyBinding::new("ctrl-end", input::MoveToEnd, context),
        KeyBinding::new("ctrl-shift-home", input::SelectToStart, context),
        KeyBinding::new("ctrl-shift-end", input::SelectToEnd, context),
        KeyBinding::new("ctrl-left", input::MoveToPreviousWord, context),
        KeyBinding::new("ctrl-right", input::MoveToNextWord, context),
        KeyBinding::new("ctrl-shift-left", input::SelectToPreviousWordStart, context),
        KeyBinding::new("ctrl-shift-right", input::SelectToNextWordEnd, context),
        KeyBinding::new("shift-alt-up", AddCursorAbove, context),
        KeyBinding::new("shift-alt-down", AddCursorBelow, context),
        KeyBinding::new("ctrl-backspace", input::DeleteToPreviousWordStart, context),
        KeyBinding::new("ctrl-delete", input::DeleteToNextWordEnd, context),
    ]);
}

/// Repeats with `Cmd` the shortcuts bound after the first `skip`. The menus show the last one of
/// each action, so they show these.
pub fn repeat_with_cmd(skip: usize, cx: &mut App) {
    let keymap = cx.key_bindings();
    let repeated: Vec<_> =
        keymap.borrow().bindings().skip(skip).filter_map(|it| with_cmd(it, cx)).collect();
    cx.bind_keys(repeated);
}

fn with_cmd(binding: &KeyBinding, cx: &App) -> Option<KeyBinding> {
    // Chords stay as in Visual Studio.
    let [stroke] = binding.keystrokes() else { return None };
    let (modifiers, key) = (stroke.modifiers(), stroke.key());
    // `Cmd` with these belongs to the system or moves the cursor.
    let is_taken = matches!(key, "tab" | "space" | "`" | "h" | "m" | "up" | "down");
    let is_function = key.len() > 1 && key.starts_with('f');
    if !modifiers.control || modifiers.alt || is_taken || is_function {
        return None;
    }
    let shift = if modifiers.shift { "shift-" } else { "" };
    let (action, context) = (binding.action().boxed_clone(), binding.predicate());
    KeyBinding::load(&format!("cmd-{shift}{key}"), action, context, false, None, cx).ok()
}
