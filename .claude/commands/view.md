Build the replay binary, run the default view replay, then display the screenshot.
The replay binary (`liveatc-replay.exe`) is separate from the interactive game (`liveatc.exe`),
so the user's running game instance is never touched.

Run these steps in order from `C:\code\LiveATC`:

1. `cargo build --bin liveatc-replay --quiet` — if this fails, stop and report the error
2. `cargo run --bin liveatc-replay -- --replay inputs/default_view.json --output current.png`
3. Read and display `screenshots/current.png`
