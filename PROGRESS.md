# Lunar 2.2.0

- Baseline ba640fa on main, v2.1.0 Inter redesign and both NSIS targets. Keep storage, scanner, WGL workaround and mpv context.
- A in progress. Next migrate cached cast entries and add independent group dismissals, then B window/navigation, C details/art, D player, E Windows tests and publication. No new checks yet.
- A · metadata.rs, shell_app and playback now decode legacy actors, refresh schema via existing IDs, render photos and persist group dismissal separately from resume. New tests pending CI. Next B borderless shell and navigation.
- B · 2b23e32 followed by window.rs shared WGL state, F10/F11 chrome, four navigation styles, glass and Appearance persistence. Format checked, CI pending. Next C card layout and artwork.
