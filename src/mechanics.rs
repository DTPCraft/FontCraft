//! Fixed values YA! Font works with: sizes, layout, limits and timings.

/// Preview size in the font list when the person never changed it.
pub const LIST_PREVIEW_SIZE: f32 = 16.0;

/// Preview size of the sample (single font) view when never changed.
pub const SAMPLE_PREVIEW_SIZE: f32 = 24.0;

/// Glyph size on the Glyphs page: 72 points, as the person asked.
pub const GLYPH_SIZE: f32 = 72.0;

/// The Glyphs page's own size buttons: ±2 points, from 56 to 128.
/// The + button adds 2 while the size is ≤ 126; the − button takes 2 while it is ≥ 58.
pub const GLYPH_STEP: f32 = 2.0;
pub const GLYPH_MIN: f32 = 56.0;
pub const GLYPH_MAX: f32 = 128.0;

/// The details panel's Preview tab always shows its samples at 60 points (the person's request).
pub const PANEL_PREVIEW_SIZE: f32 = 60.0;

/// Bigger / smaller font size step (menu or keys): the slider value plus or minus 4,
/// never past the slider's limit.
pub const SIZE_STEP: f32 = 4.0;

/// A font row in the list: the sample is drawn from 23 points below the row's top, 12 points in
/// from each side, and ends 5 points above its bottom (frame = 12, 23, width − 24, height − 28),
/// so a row is the sample's height + 28.
pub const ROW_SAMPLE_TOP: f32 = 23.0;
pub const ROW_SAMPLE_BOTTOM: f32 = 5.0;
pub const ROW_SIDE: f32 = 12.0;
/// The row's icons sit on a line 15 points below its top (activation icon 14 × 14 at y 8).
pub const ROW_ICON_Y: f32 = 15.0;
/// The star button: 16 × 16 at (width − 24, 8), so its centre is 16 points from the right edge.
pub const STAR_FROM_RIGHT: f32 = 16.0;

/// The style bars along a family row's foot (setting style_bars_always, "Always show style bars";
/// ← and → step through the styles): the room they take under the sample, each bar's thickness,
/// the gap between bars and a bar's widest. Estimated.
pub const STYLE_BARS_H: f32 = 8.0;
pub const STYLE_BAR_THICK: f32 = 3.0;
pub const STYLE_BAR_GAP: f32 = 3.0;
pub const STYLE_BAR_MAX_W: f32 = 24.0;
/// In the grid's tiles too (the person's view): centred along the foot of the sample square, at
/// most this far in from its sides, their centre line this far above its bottom edge. Estimated.
pub const GRID_BARS_SIDE: f32 = 14.0;
pub const GRID_BARS_FROM_BOTTOM: f32 = 11.0;

/// The local server AI assistants connect to (aiserver.rs): the first port YA! Font tries on
/// 127.0.0.1, then the next nine. It is YA! Font's own choice, so as not to take a port another
/// app's server uses while both run (6767, for one, is Affinity's MCP server).
pub const AI_PORT: u16 = 47250;

/// The size slider's limits aren't in the code (they come from the window layout file); estimated.
pub const SIZE_MIN: f32 = 10.0;
pub const SIZE_MAX: f32 = 160.0;

/// The first macOS major version YA! Font hasn't been tested on: from this version on, YA! Font
/// says so once per system version and recommends a newer YA! Font.
pub const UNTESTED_MACOS_MAJOR: u32 = 28;

/// Going back to the menu bar from full screen: the longest wait for macOS to say the window has
/// left full screen (windowDidExitFullScreen; its animation takes about half a second) before the
/// window is hidden anyway. Estimated.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const LEAVE_FULLSCREEN_MAX_S: f64 = 3.0;

/// An app that reads the installed fonts only when it opens (TraceDraw: fontdb scans the font
/// folders once, "system fonts read in 144 ms" in its log, no folder watcher, no CoreText
/// notice) shows a font YA! Font turned on while it was open only after it is reopened: the
/// font stays this long after the app closes, so reopening it lists the font; then it goes, as
/// it does when YA! Font quits. Estimated.
pub const REOPEN_GRACE_S: f64 = 60.0;

/// The longest wait for DesignCraft to answer a command script over its control channel
/// (it answered at once in the tests; a stuck app mustn't hold YA! Font's worker). Estimated.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const CHANNEL_WAIT_S: f64 = 5.0;

/// YA! Design's font field, filled through Accessibility (yadesign.rs): the pause after each step
/// (the field taking the keyboard, the family typed in, the style menu opened) for YA! Design to
/// draw a frame; the longest wait for the field to show the family after Return; how many times its
/// interface is asked for (AccessKit sends YA! Design's widgets to macOS only after the first
/// question, a frame later), every 250 ms; and the most elements looked at. Estimated.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_STEP_MS: u64 = 220;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_PICK_WAIT_MS: u64 = 1500;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_TREE_TRIES: u32 = 8;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_TREE_NODES: usize = 6000;

/// YA! Design's font watcher (its builds from 2026-11-25: text.rs `watch_fonts`) looks at the font
/// folders every 1.5 s and then reads them all again: a font YA! Font just turned on is counted in
/// its list this long after it was put in ~/Library/Fonts/YA! Font (1.5 s look plus the reading,
/// estimated), and when its field still doesn't have it, it is asked once more this long later.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_RESCAN_S: f64 = 4.0;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_RETRY_MS: u64 = 2000;
/// A glyph pasted into YA! Design as rich text: how long its rich text stays on the clipboard for
/// YA! Design to read it (it does on its next frame) before the person's clipboard comes back.
/// Estimated.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const YADESIGN_PASTE_MS: u64 = 400;

/// YA! Font opened again (Finder, Dock, Launchpad, Spotlight) while it works in the menu bar
/// shows its window — but not within this long of starting or of a trip to or from the menu bar,
/// when macOS activates the app on its own. Estimated (YA! Font's window library doesn't pass the
/// reopen event on, so the activation is watched).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const REOPEN_SETTLE_MS: u64 = 2500;

/// YA! Font opened again from the Finder while in the menu bar: how long macOS is left to finish
/// bringing it forward before its window comes up and goes full screen (a full-screen move started
/// at once was given up by macOS in the test on this Mac). Estimated.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const REOPEN_DELAY_S: f64 = 0.35;

/// Out of the menu bar, full screen: first look this long after the window comes up, then every
/// twice this long, FULLSCREEN_LOOKS times; asked of macOS at most FULLSCREEN_ASKS times; a move
/// macOS started and never finished counts as given up after FULLSCREEN_MOVE_STALE_MS (the move
/// itself took 0.6 to 0.8 s on this Mac: willEnter 3846 ms, didEnter 4646 ms; once macOS sent
/// willEnter at 11815 ms and never didEnter, and the second ask at 14044 ms finished at 14655 ms).
/// Estimated.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const FULLSCREEN_LOOK_S: f64 = 0.15;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const FULLSCREEN_LOOKS: u32 = 12;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const FULLSCREEN_ASKS: u32 = 2;
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub const FULLSCREEN_MOVE_STALE_MS: u64 = 1500;

/// The running macOS version ("26.7.3"), or None elsewhere.
pub fn macos_version() -> Option<String> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let out = crate::paths::command("sw_vers").arg("-productVersion").output().ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

/// Whether YA! Font has been tested on a macOS version (see UNTESTED_MACOS_MAJOR).
pub fn is_compatible_macos(version: &str) -> bool {
    version.split('.').next().and_then(|m| m.parse::<u32>().ok()).is_none_or(|m| m < UNTESTED_MACOS_MAJOR)
}

#[cfg(test)]
mod tests {
    #[test]
    fn compatible_systems() {
        assert!(super::is_compatible_macos("26.7.3"));
        assert!(super::is_compatible_macos("27.0"));
        assert!(!super::is_compatible_macos("28.1"));
        assert!(super::is_compatible_macos(""));
    }
}
