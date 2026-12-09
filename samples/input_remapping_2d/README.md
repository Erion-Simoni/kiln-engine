# Persistent action remapping

Open `kiln.toml` in matching **v27** tools. Choose Remap Fire and press a fresh
key/chord or gamepad button. Escape or Cancel Capture cancels. Restore Defaults
restores the authored bindings. Select Play and hold the action: the blue marker
moves and the proof turns green. Escape reopens settings.

F5/F9 saves/restores gameplay. Bindings are independent preferences: loading an
older slot keeps newer bindings, and a fresh game without F9 still uses them.
Corrupt/unwritable preferences report an error and preserve prior valid bindings.

View → Input Rebinding edits project defaults with Escape cancellation,
Undo Bindings/Redo Bindings and ordinary Save/reopen. Player overrides do not edit
that project document. See `docs/INPUT_REMAPPING_2D.md` in the source repository.
