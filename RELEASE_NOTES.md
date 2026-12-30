# Mystify 0.9.11

## What's new

- **Native Spotify Jam:**
  - Start or host a Spotify Jam directly from the **Devices** panel (Spotify Premium), copy a shareable `spotify.link` invite URL, see live participants with avatars, toggle **Let others control playback** (queue-only mode), remove guests, or end the Jam.
  - Join any friend's Jam by pasting a `spotify.link`, `open.spotify.com/socialsession/...`, or `spotify:socialsession:...` link in the **Devices** panel or right into the main search bar. Preview the host and listener count, pick **This device** (Premium) or **Host's speaker** (Free and Premium), and switch automatically to host-speaker control on Free accounts.
  - Receives live real-time Jam updates over Spotify's Dealer WebSocket as friends join, leave, or change playback permissions.
- **Pitch & Key Shifter upgrades:**
  - Added a quick-access **Pitch shifter** button directly in the playback bar (with an active indicator dot when shifted) that opens a floating 12-key piano popup with Camelot/key readout, `-1`/`+1` steppers, Reset, Major/Minor toggle, and **All tracks** scope switch.
  - Replaced the basic dual-grain linear pitch shifter with a stereo-linked WSOLA phase-aligned shifter using 4-point cubic Hermite interpolation, cutting comb-filtering artifacts and distortion while staying bit-transparent at `0` semitones.
- **Dedicated Local Music view & lag/duplicate fixes:**
  - Upgraded **Local files** into a dedicated local music view with **Overview**, **Songs**, **Albums**, and **Artists** tabs, album and circular artist grids, drill-down views with one-click play, and a collapsible **Folders** manager.
  - Fixed local files lagging on scroll by removing a per-row O(N) scan of Liked Songs, stopping missing local cover art from falling through to failed HTTP retries, and throttling concurrent embedded cover probes.
  - Fixed duplicate local tracks caused by Windows path casing, slash differences, or overlapping folders, and automatically deduplicates existing entries on load and rescan.
- **Listening stats & offline indicators:**
  - Added weekly navigation, spotlight cards, listening insights, and past-week recaps to **Listening stats**.
  - Added offline playlist indicators, incremental playlist sync, playlist saves count, and a **Downloaded** filter in the Library sidebar.
- **UI, language & display polish:**
  - Added full **Arabic** (`العربية`) UI translation across the app.
  - Collaborative playlists now display circular "Added by" user avatars next to tracks (with hover name and clickable profile link).
  - Fixed `F11` full screen on Windows 11 leaving rounded corner gaps or thin DWM window borders by disabling DWM corner rounding and borders and snapping the window to full monitor bounds.
  - Added a one-click **Grid / List view** toggle button right next to **Sort and view** in the Library header for both Glass and Spotify layouts.

## Downloads

| File | Use it to |
| --- | --- |
| `Mystify-0.9.9-Setup.exe` | Install Mystify on Windows 10 or 11 |
| `Mystify-0.9.9-Portable.exe` | Run Mystify without installing |
| `SHA256SUMS.txt` | Check the SHA-256 hash of each download |

The Windows builds are unsigned. Compare the SHA-256 hash of your download with its entry in `SHA256SUMS.txt` before running it.
