# Changelog

## Unreleased

- **At hand**: `apolline hand APP` on a key brings that app's window to where you are, floating in the middle, and the same key puts it away; not running, the app starts and comes. Put-away windows wait on a workspace at the end of the screen that the bar leaves out, so your workspace numbers stay. It works in a mode's own keys too, so notes can be at hand only in Work. Details in [docs/CONFIG.md](docs/CONFIG.md#at-hand).
- **A main screen**: with two monitors, Settings → Displays → Main screen (`main = true` in its `[[display]]`) is where niri puts the focus at login and where games open, whichever screen you were on.
- **The installer takes the prebuilt packages** from Apolline's signed repository: a fresh Arch is set up in a few minutes instead of a long Rust build. It checks the key against the fingerprint written in the script. `APOLLINE_BUILD=1` builds the release as before, and `apolline update` on such an install is `pacman -Syu`.
- **A pacman repository of its own**, signed: the shell's latest release, apolline-desktop, apolline-wall and vif, prebuilt by CI every Monday and on each release, so installing takes seconds instead of a Rust build. How to add it is in the README.
- Every version has a GitHub release now, with its notes from this file.
- `apolline update` leaves Apolline or apolline-wall alone when it's already at the newest commit or release, and skips the tests CI already ran, so an update takes about half the time and no update takes seconds.
- **hypr2niri**, the Hyprland import on its own: a `hyprland.conf` or `hyprland.lua` of any Hyprland since 0.30 becomes a niri `config.kdl`, read the way that version wrote it (v1 rules, `windowrulev2`, 0.53's `match:` rules and rule blocks, old and new shadows, `device:NAME` and `device { }`, `monitorv2`, `gesture`, submaps), with a note for every line. A command (`crates/hypr2niri`) and a page that does it in the browser, [pisosenie.github.io/apolline/hyprland](https://pisosenie.github.io/apolline/hyprland/). `apolline import hyprland` reads 0.53's rules now too.

## 0.5.0 — 2026-11-16

- **The launcher is on `Mod+A` and quick settings on `Mod+S`**: `Mod+Space` is where Linux switches the keyboard layout, so it's left for that. A config still on the old keys as they came moves to the new ones once; keys you chose yourself stay, and Settings → Input changes them.
- **A new icon**: Apollo's lyre over the sunset, in the launcher, the dock and the app menu.
- **A website**, [pisosenie.github.io/apolline](https://pisosenie.github.io/apolline/): what it is, the themes in the catalog, every release with a feed, and the docs, all made from this repository.

## 0.4.1 — 2026-11-13

- A shell started while the old one is still on its way out waits for the control socket instead of leaving it to nobody, so the keys that go through `apolline` (the launcher, quick settings, the switcher) work after a restart or an update.

## 0.4.0 — 2026-11-12

- **`apolline update`**: builds Apolline and apolline-wall again from their repositories and starts the new shell. A newer release shows on the bar's updates button and once as a quiet card; `[general] check_updates = false` stops the daily look.
- **Safe mode**: a crashed shell starts again by itself, and after three crashes in a minute it starts on the defaults and the CPU without touching your files; a card starts it as usual again. Crashes go to `~/.local/state/apolline/crashes.log`.
- **`apolline report`**: one file for an issue with the versions, the GPU and screens, what doctor says, the latest crashes, the shell's log and the config, with links, the home folder and the user name taken out.
- **The overview over a soft wallpaper**: while niri's overview is open the wallpaper blurs and dims behind the workspaces, and comes back sharp as it closes. A live one softens to its poster, in the backdrop over apolline-wall. Nothing to set; performance modes leave it sharp.
- **Settings in eight pages**: Modes, Appearance, Windows, Bar and dock, Displays, Notifications, Lock and sleep, Input, System. Themes sit at the top of Appearance, window shape moved to Windows, the launcher to Bar and dock, keyboard, mouse and shortcuts are one page. The size, corners and glass of each surface, clock formats and card sizes are left to themes and the file, and your own colors open from one line. `settings --page` still takes the old names.
- **Six themes in the box**: Fog, Ember, Night, Mocha, Paper and Glass. Tonal, Latte, Hardline and Minimal moved to the catalog, a click away with Try on.
- The README is a short tour now; everything else is in `docs/CONFIG.md`, and building it in `CONTRIBUTING.md`.
- **Coming from Hyprland**: `apolline import hyprland` brings a `hyprland.lua` or `hyprland.conf` over, binds, screens, window rules, keyboard, touchpad, looks, autostart and the wallpaper, with a note for every line and `--dry-run` and `--undo`.
- **Windows in their places**: a mode remembers where windows stand, screen, workspace, column and width, and puts them back each time it comes on, starting what isn't open.
- **Try a theme on**: Settings → Appearance → More themes wears one for a minute; Keep it, or it goes back by itself, the config as it was and the fetched theme gone, also when Settings closes or the shell goes down.
- **A theme can be a rice**: the bar's pieces, the dock, and a Wallpaper Engine scene by its Workshop id, worn when Steam has it. Save my look keeps the bar and dock too.
- The catalog is checked against its index by the tests, and CI renders the themes a pull request brings, as the session shows them.
- **Keys of your own** in `[keys]`, in every mode: a command, or one of niri's actions like `{ niri = "close-window" }`.
- A Wallpaper Engine scene's own preview keeps standing for it on the lock screen, in the switcher and in the accent once it plays: it's saved as a real PNG now, not a JPEG or GIF under a .png name.
- `Mod+Shift+G` only gives niri's keys back and starts the shell when the shell is gone, not when it's slow, and it keeps your start mode and theme; staying still lets you save a replay and switch the keyboard layout, your own `switch-layout` keys too, and says so when niri didn't take the change.
- The Set up button in Settings does all that `apolline setup` does: layouts from Hyprland, the fastest refresh, autostart; and both check the fragment with niri before writing it.
- A lock screen picture that won't load, a video without its frame yet say, gives way to the desktop's, then Apolline's own.
- A live wallpaper on one screen no longer stops the others from changing their pictures or puts their desktop a layer up.
- The installer builds the new package before it removes the old one, leaves a file manager you chose and a network set up with iwd or systemd-networkd alone, and never writes over an earlier copy of your greetd config.

- The settings button works again after an upgrade replaced the shell's binary under it, Try on brings Keep and Go back into view, and a live wallpaper's poster is never read half written.

## 0.3.0 — 2026-11-07

- **Live wallpapers**: a video, a Shadertoy shader or a Wallpaper Engine scene as the wallpaper, drawn by [apolline-wall](https://github.com/Pisosenie/apolline-wall) as the shell's child. Settings → Appearance lists the scenes and videos from every Steam library, marked ▶; they pause while the screen is locked and in modes with performance on, and their last frame stands in for the accent and the lock screen. The one-line installer brings apolline-wall too.
- **The lock screen's own wallpaper**: Settings → Lock screen → Wallpaper, or `[lock] wallpaper`.
- **Stay in a game**: `Mod+Shift+G` keeps niri's keys and the hot corner from switching workspaces, columns or windows until it's pressed again or the window closes; sound keys and screenshots still work.
- **Glass**: quick settings, the calendar, the launcher and the other cards blur what's under them.
- **The GPU on the bar**: `[bar] stats` takes `gpu`, from amdgpu or NVIDIA's NVML, without waking a sleeping one.
- **Setup**: runs each screen at its fastest refresh unless you chose one, takes the keyboard layouts from Hyprland, keeps nm-applet and blueman out of niri only, and starts from niri's own config on a fresh system.
- Steam's toasts open in the corner without taking the focus; the pointer over the shell is the usual arrow; layers redraw on NVIDIA after a present comes back outdated; the lock tells logind the session is locked.
- The installer survives a rerun and keeps an existing greetd config; the README starts with how to install and the first things to do.

## 0.2.0 — 2026-11-06

- **Dock** (`[dock] show = true`, Settings → Bar → Dock): pinned and open apps along any edge, a dot for each window, a count of unread notifications on each app, magnify on hover, a menu with the app's windows, drag to reorder or unpin, hidden until the pointer reaches the edge.
- **Plugins in any language**: a folder with a `plugin.toml` adds bar pieces, quick-settings tiles, launcher sources, desktop widgets and its own settings (secrets go to the keyring). `apolline plugin install|list|enable|disable|remove`, and Settings → Plugins. An example is in `examples/plugins/ip`.
- **Motion**: the launcher, quick settings, calendar, clipboard, menus and the OSD fade and slide in and out, cards slide in and close the gap they leave, the workspace pill glides, buttons light up and dim on hover; all of it follows `[windows] animations`, and nothing runs at rest.
- **Lock screen**: what PAM asks beyond the password, a one-time code or a touch of a key, is asked right in the field. An expired password no longer keeps you out of your own session, and unlocking refreshes Kerberos tickets and the like instead of deleting them.

## 0.1.2 — 2026-11-05

- A command too long for the control socket gets its answer instead of a reset, which also makes the test suite pass on Linux.

## 0.1.1 — 2026-11-05

- `[desktop] wallpaper = "none"` (Settings → Appearance → Drawn by another program) leaves the wallpaper to apolline-wall, swww or hyprpaper: the shell keeps the clock and widgets a layer above it and lets clicks through to it.

## 0.1.0 — 2026-11-05

The first release: a whole desktop around niri, set up by `apolline setup`.

- **Bar**: workspaces, windows and pinned apps, the clock with the month, the weather and your calendars, what's playing, notifications, the tray, system figures, pending updates, a sign while the microphone listens or the screen is shared, timers and your own modules (Waybar scripts work as they are). Any edge, islands or one pill, its own pieces per screen, hidden until the pointer reaches the edge.
- **Launcher**: apps and games, open windows, modes, sums and units, currencies, files, emoji, commands, web search and timers (`timer 25m tea`).
- **Quick settings**: Wi-Fi, Bluetooth, VPN, volume per app, microphone, brightness, night light, power profiles, do not disturb, the player with the line being sung.
- **Notifications**: a daemon with cards, replies and buttons, a history that outlives a reboot, quiet hours and per-app rules.
- **Lock and login screens**, a polkit agent, a clipboard history with pictures, a system monitor, idle stages that shorten on battery.
- **Looks**: ten themes, palettes from the wallpaper, a big clock and widgets on the desktop, colors carried to GTK, Qt, vif and apps with templates.
- **Modes**: sets of wallpaper, accent, notifications, apps, performance and shortcuts, switched by a key, a game, the battery, the time or a monitor.
- **Settings**: a window for all of it that writes the config and keeps your comments; `apolline check` and `apolline doctor` for the rest.
