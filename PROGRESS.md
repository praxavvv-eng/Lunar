# Lunar 2.2.0

- Baseline ba640fa on main, v2.1.0 Inter redesign and both NSIS targets. Keep storage, scanner, WGL workaround and mpv context.
- A in progress. Next migrate cached cast entries and add independent group dismissals, then B window/navigation, C details/art, D player, E Windows tests and publication. No new checks yet.
- A · metadata.rs, shell_app and playback now decode legacy actors, refresh schema via existing IDs, render photos and persist group dismissal separately from resume. New tests pending CI. Next B borderless shell and navigation.
- B · 2b23e32 followed by window.rs shared WGL state, F10/F11 chrome, four navigation styles, glass and Appearance persistence. Format checked, CI pending. Next C card layout and artwork.
- C · 0297d65 CI identified a viewport borrow conflict, corrected in window.rs. Poster-only grids, hero prefetch, adaptive DPI variants and legacy disk lookup implemented. Next mapping and About, then branding.
- C · a1ceda9 followed by mapping.rs modal, requested season fetch, immediate placement, About and updated SVG, PNG, 9 ICO sizes and NSIS bitmap. Reviewed vector render. Next D auto fullscreen and overlay.
- D · 1c4c7d1 followed by unified Play/Resume presentation handling, smaller transport and timeline, single Esc back, presentation tests. WGL extra row and retained frame intact. Next E package and verify source builds.
- E · accef67 followed by workspace and both NSIS versions 2.2.0. Existing migration test extended to specials. Next verify Windows build, regression results and all three fresh artifacts.
