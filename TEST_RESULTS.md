# Lunar 2.2.0 for Windows x64

[Windows workflow 52117589425](https://github.com/praxavvv-eng/Lunar/actions/runs/52117589425) on [cfc2f00](https://github.com/praxavvv-eng/Lunar/commit/cfc2f003263a4a782a1c8d99b93d00f047de9c4d) passed.

- Formatting and locked release build passed. Clippy completed with a rustls provider deprecation and one BTreeMap entry suggestion.
- 41 workspace tests passed. The separate multitrack test passed with a local generated MKV, giving 42 successful tests and zero failures.
- Coverage includes legacy and structured credits, missing portraits, certification priority, physical artwork size, library rescans, generic filenames, persisted Season 0 and ordinary mappings, position and dismissal persistence, navigation settings, presentation commands and keyboard feedback.
- egui rendered and tessellated test pages at six sizes and scaling combinations including 1366 × 768 and 1920 × 1080. These checks verify finite clipping bounds. They do not measure physical display quality.
- Both NSIS installers were built from this revision. The hosted runner verified their extracted payloads, a v1 migration with a preserved data marker, standard reinstall, side-by-side installation and independent removal.
- Verified the downloaded artifact digest and three release checksums, x64 Lunar.exe, libmpv-2.dll and vulkan-1.dll, version 2.2.0 and all nine mark sizes (16 through 256 pixels) embedded in Lunar.exe and each installer.

## Local Windows checks

The downloaded build was not launched on the local laptop. Live cast retrieval, navigation and glass appearance, pointer hover and dismissal, episode dialog interaction, hardware video playback and physical fullscreen transitions remain unverified. The automated playback test uses a generated fixture and does not validate a visible GPU surface.

No controlled startup, memory or frame-rate benchmark was performed. Multiple physical monitors and long offline sessions remain unverified. Binaries are unsigned.
