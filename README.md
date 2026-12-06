<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/sunbird-dark.svg">
  <img src=".github/assets/sunbird-light.svg" width="88" alt="">
</picture>

# Sunbird

A client modification and plugin platform for Discord Phoenix.

[sunbird.tools](https://sunbird.tools/) · [Discord](https://discord.gg/HuJbSbZctZ) · [Plugin API](crates/runtime/phoenix.d.ts) · [License](LICENSE)

</div>

Sunbird is a client modification for Discord Phoenix, Discord's native Rust client. If you know Vencord or BetterDiscord, it is the same idea for Phoenix: plugins, quality-of-life changes, custom UI, and themes, managed from settings inside the client. Underneath is a sandboxed TypeScript runtime with its own typed plugin API.

Sunbird runs on Android, iOS, Windows, Linux, and macOS. No root or Xposed is needed, and on desktop Discord's own files stay untouched, so a Discord update does not undo the mod.

Phoenix is still an unreleased alpha, so today's installers also deal with its access gate and fast-changing builds. That is pre-release plumbing around the mod, not the point of Sunbird. Alpha bugs and missing Phoenix features are not Sunbird bugs, and they are not worth reporting to Discord.

## Install

Open [sunbird.tools](https://sunbird.tools/) and pick your platform. The install method differs because Phoenix is packaged differently on each one:

- **Android (9+, arm64 and armv7):** the site builds a ready-to-install Sunbird APK in your browser, either as `com.discord` or side by side as `com.discord.phoenix`, with your catalog selections and an optional Frida gadget. On first launch, Sunbird downloads the selected plugins into app storage. Unfinished downloads retry on the next launch, and removed plugins stay removed across updates. Install custom plugins from a file in Sunbird settings.
- **iOS:** the site prepares a Sunbird IPA from a decrypted Discord IPA in your browser, ready to sideload with a tool such as AltStore or Sideloadly.
- **Windows 10 or newer (x86-64):** run `SunbirdSetup.exe` from the site. It installs the Sunbird launcher to `%LOCALAPPDATA%\Sunbird`, which starts Discord with the mod loaded, updates itself on every launch, and checks that what it downloads is really a Sunbird launcher or loader, so a captive-portal page or a half-finished download is thrown away instead of installed. It also adds a no-plugin fallback shortcut for Discord builds Sunbird has not caught up with yet. Downloads use Windows' own HTTP stack, so the system proxy and certificate store apply; SmartScreen may ask about a new download, where "More info" then "Run anyway" installs it.
- **Linux (x86-64, and arm64 in progress):** run the command below. It installs the Sunbird launcher and app menu entry, plus the same no-plugin fallback, and picks the loader that matches Discord's own architecture.

  ```sh
  curl -fsSL https://assets.sunbird.tools/plugins/sunbird-linux.sh | sh
  ```

- **Linux / CachyOS / Arch-based x86-64 (Recommended — Build latest `linux-patches` from source: integrated with upstream 0.7.0, Unauthorized Access-Gate Bypass, Go Live 1080p/1440p/Source 60FPS unlock, PipeWire Soundshare Error 1001 fix & Fast Boot):**

  > **Prerequisite:** You must provide your own Discord Phoenix Linux x64 AppImage (`discord-desktop-linux-x64.AppImage`) placed at `~/Applications/discord-desktop-linux-x64.AppImage`.

  1. Install build & runtime dependencies (CachyOS / Arch Linux):
     ```bash
     sudo pacman -S --needed base-devel git rustup fuse2 libpulse desktop-file-utils jq
     rustup default stable
     # Optional (hybrid Intel Iris Xe + NVIDIA laptops to prevent NV_ERR_NO_MEMORY camera freeze):
     sudo pacman -S --needed bubblewrap intel-media-driver libva-utils
     ```
  2. Extract the AppImage onto NVMe (recommended on CachyOS/ZRAM to eliminate AppImage FUSE stalls and `fuse_get_req` UI freezes):
     ```bash
     chmod +x ~/Applications/discord-desktop-linux-x64.AppImage
     mkdir -p ~/.local/share/sunbird && cd ~/.local/share/sunbird
     ~/Applications/discord-desktop-linux-x64.AppImage --appimage-extract
     rm -rf app && mv squashfs-root app
     ```
  3. Build `libphoenix.so` from `linux-patches` and install the `stream-unlock` plugin:
     ```bash
     git clone -b linux-patches https://github.com/AtelierMizumi/sunbird.git ~/Projects/sunbird
     cd ~/Projects/sunbird
     cargo build --release --locked -p phoenix-loader

     mkdir -p ~/.local/share/sunbird ~/.local/share/discord-phoenix/sunbird/plugins
     cp -f target/release/libphoenix.so ~/.local/share/sunbird/libphoenix.so
     curl -fsSL -o ~/.local/share/discord-phoenix/sunbird/plugins/stream-unlock.js \
       https://github.com/AtelierMizumi/sunbird/releases/latest/download/stream-unlock.js
     ```
  4. Create the launcher wrapper `~/.local/share/sunbird/sunbird`:
     ```bash
     cat > ~/.local/share/sunbird/sunbird <<'EOF'
     #!/usr/bin/env bash
     set -euo pipefail
     DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
     LIB="$DATA/sunbird/libphoenix.so"
     BIN="$DATA/sunbird/app/usr/bin/discord-phoenix"

     # Restart any uninjected discord-phoenix instance so the access-gate bypass applies
     for p in /proc/[0-9]*; do
       if [ "$(cat "$p/comm" 2>/dev/null || true)" = "discord-phoenix" ] \
          && ! grep -q libphoenix "$p/maps" 2>/dev/null; then
         kill "${p#/proc/}" 2>/dev/null || true
       fi
     done
     sleep 0.3

     # Fast boot (~10s instead of ~19s) while keeping os_redraw, soundshare_fix & stream_override active
     if [ "${SUNBIRD_FAST_BOOT:-1}" = 1 ] && [ -z "${SUNBIRD_SKIP_FEATURES:-}" ]; then
       export SUNBIRD_SKIP_FEATURES="spotify,badges,counts,icons,toolbar,mana_theme,gpui_theme,gpui_font,call_idle_dm,call_idle_afk,double_click,composer_buttons,members,sidebar,context_menu,client_commands"
     fi

     export LD_PRELOAD="$LIB${LD_PRELOAD:+:$LD_PRELOAD}"
     exec "$BIN" "$@"
     EOF
     chmod +x ~/.local/share/sunbird/sunbird
     ```
  5. Create & lock `~/.local/share/applications/com.discord.libdiscord.desktop` (`chmod 444` prevents Discord Phoenix from overwriting `Exec=` and breaking the Unauthorized bypass):
     ```bash
     mkdir -p ~/.local/share/applications
     chmod 644 ~/.local/share/applications/com.discord.libdiscord.desktop 2>/dev/null || true
     cat > ~/.local/share/applications/com.discord.libdiscord.desktop <<EOF
     [Desktop Entry]
     Type=Application
     Name=Discord Phoenix
     GenericName=Internet Messenger
     Comment=Discord Phoenix with Sunbird
     Exec=$HOME/.local/share/sunbird/sunbird %u
     TryExec=$HOME/.local/share/sunbird/sunbird
     Icon=com.discord.libdiscord
     StartupWMClass=com.discord.libdiscord
     Categories=Network;InstantMessaging;
     StartupNotify=true
     Terminal=false
     EOF
     chmod 444 ~/.local/share/applications/com.discord.libdiscord.desktop
     update-desktop-database ~/.local/share/applications
     ```

- **Linux (CachyOS / Arch — `PKGBUILD` prebuilt `v0.2.0-linux.1`):**
  > Make sure `~/Applications/discord-desktop-linux-x64.AppImage` (or extracted `~/.local/share/sunbird/app/usr/bin/discord-phoenix`) already exists before running `sunbird-phoenix`.
  ```bash
  git clone --depth 1 https://github.com/AtelierMizumi/sunbird.git
  cd sunbird/packaging/arch
  makepkg -si
  # Lock the .desktop entry once so Niri/KDE/GNOME don't bypass LD_PRELOAD:
  sunbird-phoenix --lock-desktop
  ```

- **Linux (Generic x86-64 — one-line installer using prebuilt release):**
  1. Place Discord Phoenix AppImage at `~/Applications/discord-desktop-linux-x64.AppImage` and run `chmod +x ~/Applications/discord-desktop-linux-x64.AppImage`.
  2. Run:
     ```bash
     curl -fsSL https://github.com/AtelierMizumi/sunbird/releases/latest/download/install-linux.sh | bash -s -- ~/Applications/discord-desktop-linux-x64.AppImage
     ```
  3. Open **Discord Phoenix** from your application launcher (works with Niri/Noctalia, KDE Plasma, GNOME). Configure toggles under **Discord → Settings → Sunbird → Plugins → `stream-unlock`**.
  4. Optional: install `stream-unlock` manually from **Settings → Sunbird → Plugins → `+ URL`**:
     `https://github.com/AtelierMizumi/sunbird/releases/latest/download/stream-unlock.js`

<details>
<summary>Pack a standalone self-bypassing AppImage (for copying to another Linux/CachyOS PC)</summary>

Repackages your AppImage with `libphoenix.so` and `stream-unlock.js` embedded inside `AppRun` so moving the single `.AppImage` file to another machine keeps `LD_PRELOAD` + Unauthorized bypass active automatically:

```bash
sudo pacman -S --needed squashfs-tools
WORK=$(mktemp -d /tmp/sunbird-appimage.XXXXXX)
SRC="$HOME/Applications/discord-desktop-linux-x64.AppImage"
OFFSET=$("$SRC" --appimage-offset)

head -c "$OFFSET" "$SRC" > "$WORK/runtime"
(cd "$WORK" && "$SRC" --appimage-extract >/dev/null)

install -Dm755 "$HOME/.local/share/sunbird/libphoenix.so" "$WORK/squashfs-root/usr/lib/libphoenix.so"
install -Dm644 "$HOME/.local/share/discord-phoenix/sunbird/plugins/stream-unlock.js" \
  "$WORK/squashfs-root/usr/share/sunbird/plugins/stream-unlock.js"

cat > "$WORK/squashfs-root/AppRun" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
here="$(dirname "$(readlink -f "$0")")"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
PLUGIN_DIR="${LIBDISCORD_DATA_DIR:-$DATA/discord-phoenix}/sunbird/plugins"
if [ ! -f "$PLUGIN_DIR/stream-unlock.js" ] && [ -f "$here/usr/share/sunbird/plugins/stream-unlock.js" ]; then
  mkdir -p "$PLUGIN_DIR"
  cp -f "$here/usr/share/sunbird/plugins/stream-unlock.js" "$PLUGIN_DIR/stream-unlock.js"
fi
if [ "${SUNBIRD_FAST_BOOT:-1}" = 1 ] && [ -z "${SUNBIRD_SKIP_FEATURES:-}" ]; then
  export SUNBIRD_SKIP_FEATURES="spotify,badges,counts,icons,toolbar,mana_theme,gpui_theme,gpui_font,call_idle_dm,call_idle_afk,double_click,composer_buttons,members,sidebar,context_menu,client_commands"
fi
export LD_PRELOAD="$here/usr/lib/libphoenix.so${LD_PRELOAD:+:$LD_PRELOAD}"
exec "$here/usr/bin/discord-phoenix" "$@"
EOF
chmod +x "$WORK/squashfs-root/AppRun"

mkdir -p "$HOME/Applications"
mksquashfs "$WORK/squashfs-root" "$WORK/sunbird.sqfs" -root-owned -noappend -comp zstd
OUT="$HOME/Applications/Discord-Phoenix-Sunbird-x86_64.AppImage"
cat "$WORK/runtime" "$WORK/sunbird.sqfs" > "$OUT"
chmod +x "$OUT"
# Keep the canonical filename symlinked if needed so sunbird / sunbird-phoenix always finds it
ln -sf "$OUT" "$HOME/Applications/discord-phoenix-sunbird.AppImage"
[ -e "$HOME/Applications/discord-desktop-linux-x64.AppImage" ] || ln -sf "$OUT" "$HOME/Applications/discord-desktop-linux-x64.AppImage"
rm -rf "$WORK"
```

</details>

<details>
<summary>Troubleshooting: "This app isn't available for your account" (Unauthorized Bypass) & Desktop Location</summary>

1. **Why it happens**: Launching Discord Phoenix without `LD_PRELOAD=.../libphoenix.so` leaves its internal `access_gate` locked. The AppImage also overwrites `~/.local/share/applications/com.discord.libdiscord.desktop` if writable.
2. **Verify `libphoenix.so` is injected**:
   ```bash
   grep -q libphoenix /proc/$(pgrep -x discord-phoenix | head -1)/maps && echo "Bypass ACTIVE"
   ```
3. **Edit/re-lock the `.desktop` file** (located at `~/.local/share/applications/com.discord.libdiscord.desktop`, locked as `chmod 444`):
   ```bash
   chmod 644 ~/.local/share/applications/com.discord.libdiscord.desktop
   # edit Exec=/home/<user>/.local/share/sunbird/sunbird %u (or /usr/bin/sunbird-phoenix %u)
   chmod 444 ~/.local/share/applications/com.discord.libdiscord.desktop
   update-desktop-database ~/.local/share/applications
   ```
4. **Gate-only fallback** (if a Discord update breaks UI/plugin hooks and you only want to bypass the unauthorized screen):
   ```bash
   pkill -x discord-phoenix || true
   SUNBIRD_GATE_ONLY=1 LD_PRELOAD=~/.local/share/sunbird/libphoenix.so ~/.local/share/sunbird/app/usr/bin/discord-phoenix
   ```

</details>

## Linux Fork Enhancements

This fork adds Linux Desktop patches controllable from the bundled [`plugins/stream-unlock`](plugins/stream-unlock/src/index.ts) plugin (or via environment variables):

- **Go Live Preset Unlock (`stream-unlock`, using the upstream stream hooks)**: Unlocks `1080p`, `1440p`, `Source`, and `60 FPS` presets directly in Discord Phoenix's Go Live UI and `StreamDescriptor` metadata without spoofing global `premium_type`. Disable via `SUNBIRD_UNLOCK_STREAM=0` or the plugin toggle.
- **Linux PipeWire Soundshare Fix (`Error: 1001`)**: Hooks `libpulse`'s `pa_context_get_sink_input_info{,_list}` via GOT to skip paused (`Corked: yes`) browser tabs and idle/dummy TTS sinks (`speech-dispatcher-dummy` / `pulse.idle.timeout`), eliminating the 30-second `pipewire-pulse` timeout loop.
- **i965 hardware ladder workaround**: When `LIBVA_DRIVER_NAME=i965`, skip repeated hardware encoder probes through their original cleanup path. Set `SUNBIRD_DISABLE_HW_LADDER=0` to disable the workaround or `SUNBIRD_DISABLE_HW_LADDER=1` to enable it explicitly.
- **Custom MediaEngine Override (advanced)**: Optional vtable hook on `RustEngineConnection` (`SUNBIRD_STREAM_OVERRIDE=1920x1080@60:8000` or via plugin settings) to override resolution, FPS, and bitrate directly inside `PhoenixMediaEngine`.

- **macOS:** run the command below. It installs a separate Sunbird app that starts a re-signed copy of Discord Phoenix with the mod loaded, keeps the copy and loader up to date, and leaves Discord's own app untouched. The copy may ask you to sign in once. If banners or Dock badges are missing, open **System Settings → Notifications**, select **Discord Phoenix** (or **Sunbird** if listed), and turn on **Allow Notifications** and **Badge application icon**.

  ```sh
  curl -fsSL https://assets.sunbird.tools/plugins/sunbird-macos.sh | sh
  ```

After installing, open Discord through Sunbird and go to Settings → Sunbird. There you can toggle plugins, change their settings, install plugins from a URL or a file, edit their code, and open the JavaScript console. On desktop, `Ctrl+Shift+I` opens DevTools (`Cmd+Shift+I` on macOS).

Like other client mods, Sunbird hooks client internals, and Phoenix is moving quickly while it is in alpha. If a new Discord build misbehaves, turn plugins off. On Windows and Linux, the no-plugin fallback starts Phoenix without the runtime until Sunbird catches up. When a Discord update gets ahead of Sunbird, the next start names the patch that failed and offers to download the matching build; if no build for that update exists yet, the fallback shortcut keeps Discord usable in the meantime.

Desktop launchers check for a newer loader before they start Discord, and plugin updates are handled in Settings. To remove Sunbird on Windows, run `%LOCALAPPDATA%\Sunbird\sunbird.exe --uninstall`. On Linux or macOS, run the install command for your platform with `sh -s -- --uninstall` at the end. On mobile, remove the Sunbird app as you would any other app.

## Plugins

Plugins are how Sunbird changes Discord. Each one is a small TypeScript bundle that Sunbird runs in QuickJS with a typed `phoenix` object. A plugin can watch or change events as Discord handles them, add UI inside Discord, keep its own settings and data, and, only with permission, talk to Discord or the web.

Manage plugins in Settings → Sunbird. You can turn a plugin on or off, open its page to change settings and see what it can reach, edit its code, apply updates, or uninstall it. The catalog installs bundled plugins from [assets.sunbird.tools](https://assets.sunbird.tools/). You can also install a plugin from a local `.js` file or an HTTPS link to one, including a GitHub file or a gist. TypeScript sources need to be bundled to JavaScript first.

The bundled plugins live in [`plugins/`](plugins/). CI bundles them with esbuild ([`web/tools/bundle-plugins.ts`](web/tools/bundle-plugins.ts)) and publishes them to the same site, so installed copies can update in place.

<details>
<summary>Bundled plugins</summary>

**Messages and media**

| Plugin | What it does |
|---|---|
| [`clear-urls`](plugins/clear-urls) | Removes tracking parameters from links you send and receive |
| [`dearrow`](plugins/dearrow) | Replaces YouTube titles and thumbnails in embeds using DeArrow |
| [`fakenitro`](plugins/fakenitro) | Sends custom and animated emojis as links, and renders fake emojis, stickers, and GIFs as real ones |
| [`fix-embeds`](plugins/fix-embeds) | Rewrites X/Twitter, Instagram, TikTok, and custom links for working embeds |
| [`keyword-notify`](plugins/keyword-notify) | Notifies you when someone says one of your keywords or regexes in the servers you pick |
| [`message-latency`](plugins/message-latency) | Flags messages with high send latency |
| [`message-logger`](plugins/message-logger) | Keeps deleted messages and edit history |
| [`no-reply-mention`](plugins/no-reply-mention) | Stops your replies from pinging the person you reply to |
| [`quick-delete`](plugins/quick-delete) | Adds a message action that deletes your message without asking to confirm |
| [`silent-message-toggle`](plugins/silent-message-toggle) | Sends messages without notifying anyone, always or when they start with a prefix |
| [`silent-typing`](plugins/silent-typing) | Prevents Discord from sending typing indicators |
| [`spoiler-mode`](plugins/spoiler-mode) | Adds a toggle to automatically spoiler everything you send |
| [`text-replace`](plugins/text-replace) | Rewrites your outgoing messages by find and replace rules |
| [`translate`](plugins/translate) | Translates messages from the message menu, or every message in selected channels, using Kagi or Google |
| [`unsuppress-embeds`](plugins/unsuppress-embeds) | Suppresses or unsuppresses embeds on messages from the message menu |
| [`view-raw`](plugins/view-raw) | Opens a message's raw text and JSON in a viewer |

**People and servers**

| Plugin | What it does |
|---|---|
| [`global-badges`](plugins/global-badges) | Shows user badges from other Discord client mods on profiles |
| [`member-count`](plugins/member-count) | Shows how many members a server has, and how many are online, in its tooltip in the server list (Desktop) |
| [`permissions-viewer`](plugins/permissions-viewer) | Shows someone's roles and permissions on a server and in a channel |
| [`platform-indicators`](plugins/platform-indicators) | Shows which devices people are online from: desktop, mobile, web or console |
| [`read-all`](plugins/read-all) | Adds a button under Home in the server list that marks every server as read (Desktop) |
| [`reviewdb`](plugins/reviewdb) | Adds a ReviewDB tab to user profiles |
| [`server-list-indicators`](plugins/server-list-indicators) | Shows online friend and server counts under Home in the desktop server list |
| [`session-notifier`](plugins/session-notifier) | Notifies you when your account signs in on a new device |
| [`show-timeout-duration`](plugins/show-timeout-duration) | Shows remaining timeout duration beside usernames |
| [`view-icons`](plugins/view-icons) | Lets you copy and save avatars opened in the media viewer (Desktop) |
| [`voice-indicator`](plugins/voice-indicator) | Shows a speaker icon next to the name of anyone in a voice channel you can see |

**Interface**

| Plugin | What it does |
|---|---|
| [`always-expand-roles`](plugins/always-expand-roles) | Always expands the role list in profile popouts (Desktop) |
| [`collapse-channels`](plugins/collapse-channels) | Collapses the channel list to the server rail and brings it back, from a header button or a shortcut |
| [`desktop-themes`](plugins/desktop-themes) | Live `.theme.css` themes on Desktop Phoenix |
| [`hide-composer-buttons`](plugins/hide-composer-buttons) | Hides extra buttons in the message bar (Gift, Voice Message, etc.) |
| [`no-accidental-calls`](plugins/no-accidental-calls) | Hides the call buttons at the top of a DM, so a stray tap can't ring someone |
| [`no-animations`](plugins/no-animations) | Turns off various Discord animations (Desktop) |
| [`no-blocked-messages`](plugins/no-blocked-messages) | Hides messages from blocked (and optionally ignored) users completely |
| [`no-f1`](plugins/no-f1) | Stops F1 from opening Discord's help page (Desktop) |
| [`no-haptics`](plugins/no-haptics) | Disables haptic feedback and vibration across the app |
| [`no-pending-count`](plugins/no-pending-count) | Hides the badge counts of incoming friend requests and message requests (Desktop) |
| [`no-telemetry`](plugins/no-telemetry) | Blocks Discord's analytics events and client metrics |
| [`no-profile-themes`](plugins/no-profile-themes) | Strips profile themes, effects, avatar decorations, and name styles |
| [`notification-volume`](plugins/notification-volume) | Plays notification, call and other app sounds quieter (Desktop) |
| [`scroll-speed-fix`](plugins/scroll-speed-fix) | Fixes slow mouse wheel scrolling in messages and DMs when Discord is zoomed in (Linux desktop) |
| [`taptap`](plugins/taptap) | Double-tap a message to reply, or your own to edit |

</details>

## Writing a plugin

Start from [`plugins/example`](plugins/example/src/index.ts) for a tour of the API, or write one small bundle of your own. The plugin below adds a word count under long messages. It has two settings, and it changes the message only in this client; nothing extra is sent to Discord.

```ts
// @description Adds a word count below long messages
// @version 1.0.0
// @author you
// @permissions gateway

const settings = phoenix.settings.define({
  minWords: {
    type: "number",
    title: "Minimum words",
    description: "Only mark messages with at least this many words",
    default: 80,
  },
  includeBots: {
    type: "switch",
    title: "Include bots",
    default: false,
  },
});

phoenix.hook(phoenix.gateway.messageCreate, {
  before(message) {
    if (!settings.includeBots && message.author.bot) return;

    const words = message.content.trim().split(/\s+/).filter(Boolean).length;
    const minimum = Math.max(1, Math.round(settings.minWords));
    if (words < minimum) return;

    message.content += `\n-# ${words} words`;
  },
});
```

The settings appear on the plugin's page in Sunbird Settings. Read them where you use them, as above, because each property returns the user's current choice. Use `phoenix.on(...)` when a plugin only needs to observe an event after Phoenix handles it; use `phoenix.hook(...)` when it needs to change the payload in `before`, drop it by returning `false`, or run in `after` with the result Phoenix saw.

### Plugin files

An installed plugin is one JavaScript file. Sunbird takes its name from the file name, or from the folder for entry files such as `index.js`. The `// @` lines at the top give its description, version, author, and permissions. The example above has no TypeScript-only syntax, so it can be saved as `word-count.js` and installed from a file as written. Other header lines can start a plugin turned off (`// @enabled false`) or name the oldest Sunbird it needs (`// @min-sunbird ...`).

An optional `platform` limits which clients can enable a plugin. Use `mobile` (Android and iOS), `desktop` (Windows, Linux and macOS), or an OS name such as `android`, `ios`, `windows`, `linux` or `macos`. An OS can include a CPU family (`linux-x86` or `linux-arm`) or a specific architecture (`linux-x86_64`, `linux-arm64`, `android-armv7` or `android-i686`). `aarch64` is an alias for `arm64`. The architecture is the one the client process runs on.

Both TypeScript manifests and Rust plugin attributes accept a single target (`platform: "mobile"`) or alternatives (`platform: ["android", "linux-x86_64"]`). For a JavaScript bundle, write `// @platform android,linux-x86_64`. Omitting the field keeps the plugin available on every platform. Clients outside the declared targets show **Unsupported**.

Plugins in this repository are written in TypeScript instead:

```text
plugins/my-plugin/
  manifest.ts
  src/index.ts
```

`manifest.ts` carries the same information in typed form, and the bundler turns it into the header lines:

```ts
export default {
  description: "Adds a word count below long messages",
  version: "1.0.0",
  author: "you",
  permissions: ["gateway"],
} satisfies Phoenix.Manifest;
```

Run `node web/tools/bundle-plugins.ts --out <dir> my-plugin` to bundle one plugin for testing. On Windows, with the local debug shell enabled for the target client, `.\scripts\dev.ps1 -HotReload my-plugin` bundles it and reloads it through that shell. Leave that shell off outside development, because it can run code with your Discord session. For ordinary debugging, `phoenix.log` writes to the Console in Sunbird Settings.

### The API at a glance

[`crates/runtime/phoenix.d.ts`](crates/runtime/phoenix.d.ts) is the full reference. Most plugins only need a small part of it:

| API | Use it for |
|---|---|
| `phoenix.gateway`, `phoenix.on`, `phoenix.hook` | Watching or changing gateway events as Phoenix handles them. |
| `phoenix.ui` | Buttons, message accessories and actions, decorations, server tooltips, profile content, dialogs, pages, notifications, clipboard, and toasts. |
| `phoenix.commands` | Slash commands in the message box. |
| `phoenix.messages` | Local-only messages and interceptors for text you send. |
| `phoenix.settings`, `phoenix.storage`, `phoenix.log` | Settings controls, per-plugin JSON storage, and log lines. |
| `phoenix.stores` | Read-only SQL over Phoenix's local cache. |
| `phoenix.discord` | Discord API calls in your session, plus request and response interceptors. |
| `phoenix.fetch` | HTTP requests to other hosts. |
| `phoenix.bridge` | Android host modules by number, for low-level work. |
| `phoenix.themes` | `.theme.css` themes on Desktop Phoenix, when the current build supports them. |

Good bundled plugins to read next are [`silent-typing`](plugins/silent-typing/src/index.ts) for a four-line request interceptor, [`message-latency`](plugins/message-latency/src/index.ts) for settings with a gateway hook, [`hide-composer-buttons`](plugins/hide-composer-buttons/src/index.ts) for settings that add and remove UI as they change, and [`view-raw`](plugins/view-raw/src/index.ts) for a message action that opens a page.

### Permissions

Declare only what a plugin uses. Settings, storage, logging, commands, and high-level UI need no permission. Everything else is left out of the plugin's `phoenix` object or refused until it is declared in `// @permissions` (or `permissions` in `manifest.ts`):

- `gateway`: gateway events, and the message cache through `stores`
- `discord`: Discord API requests made as you, and request and response interceptors
- `http`: `fetch` to any host, and images and links from any host
- `messages`: reading and rewriting message and composer text through `messages`
- `hooks`: host modules through `bridge`, the raw view tree, and outgoing gateway frames through `gateway.onSend`. It includes everything above.

Each plugin page in Settings lists what the plugin can reach. An update that asks for more than the copy you have is refused until you remove the plugin and install it again.

A few notes from the type file are worth knowing before you start:

- Some members are optional or only exist on one kind of client. They are marked with `?` in `phoenix.d.ts`, so check for them before calling them.
- Use a setting with `type: "secret"` for API keys and tokens. It is shown masked and kept out of the plugin's log lines.
- A replacement gateway payload is turned back into JSON, so numbers above 2^53 lose precision. Discord IDs in the typed payloads are strings.
- Hooks and settings are removed when a plugin is turned off, reloaded, or uninstalled. If a plugin starts anything else, undo it in `phoenix.onUnload(...)` or with the remover a registration returned.
- QuickJS is not a browser. Do not assume DOM or web globals such as `URLSearchParams` exist.

## How it works

- **Loader:** [`crates/loader`](crates/loader) builds the native library that starts Sunbird inside Discord: `libplm.so` in the Android APK through a renamed `DT_NEEDED`, a dylib in the iOS app, `phoenix.dll` loaded into the suspended Discord process by the Windows launcher, `libphoenix.so` through `LD_PRELOAD` on Linux, and `libphoenix.dylib` through `DYLD_INSERT_LIBRARIES` in the signed macOS copy.
- **Runtime:** [`crates/runtime`](crates/runtime) starts QuickJS, gives each plugin its permission-scoped `phoenix` object, and evaluates the bundled and installed plugin files. The mobile and desktop runtime crates provide the platform settings, UI, and transport pieces behind that API.
- **Hooks:** gateway events are hooked by walking Phoenix's event registry by name and swapping handler pointers. On mobile, Sunbird works through Phoenix's UI-op bridge, with [sunhook](https://github.com/sunbird-tools/sunhook) inline hooks on Android and vtable swaps on iOS. On desktop it hooks GPUI builders, `libdiscord/crates/http` vtables, and native settings directly.
- **Pre-release builds:** Phoenix is currently gated and changes often. Sunbird finds the gate and its other targets from strings and code shape rather than fixed offsets, patches the gate in current builds, and ships no-plugin desktop fallbacks for builds it has not caught up with yet.
- **Signing:** Android builds are signed with the key in [`crates/patcher/keys/`](crates/patcher/keys/) using APK Signature Scheme v3, so updates install over each other and you stay signed in.
- **Updates:** CI publishes loaders and plugin bundles to assets.sunbird.tools with their checksums. Desktop launchers fetch the current loader before launch, and Settings applies plugin updates in place.

## Building from source

Most people only need the site above. To build Sunbird itself, start with the layout, then the command for your platform.

<details>
<summary>Repository layout</summary>

| Path | What |
|---|---|
| `crates/loader` | The library Discord loads (`libplm.so`, `phoenix.dll`, `libphoenix.so`, `libphoenix.dylib`). |
| `crates/runtime` | The shared QuickJS plugin runtime and the `phoenix` API. |
| `crates/runtime-mobile` | Android and iOS: the UI-op bridge, Settings pages, and UI patches. |
| `crates/runtime-desktop` | Desktop: GPUI hooks, HTTP transport hooks, Sunbird pages in User Settings, and the tray. |
| `crates/inject` | The Windows launcher (`sunbird-windows-x86_64.exe` and `sunbird-windows-aarch64.exe`). |
| `crates/hook`, `crates/sigs`, `crates/sigscan` | Native hooking, build-independent binary locators, and the `sigscan` CLI. |
| `crates/ui-mobile`, `crates/wire` | Mobile UI-op and bridge frame codecs. |
| `crates/ui-desktop` | Desktop host primitives: clipboard, URLs, notifications, tray, and GPUI surface hooks. |
| `crates/patcher`, `crates/patcher-web` | The APK and IPA patcher CLI, and its wasm build for the site. |
| `crates/stand-in*` | A fake gateway library for testing hooks without Discord. |
| `docs/` | Phoenix schema generated from the documented mobile build. |
| `plugins/` | Bundled TypeScript plugins. |
| `scripts/` | Desktop installers and dev build helpers. |
| `web/` | Assets CI deploys to assets.sunbird.tools. |
| `frida/` | Frida gadget bootstrap. |

</details>

<details>
<summary>Build commands</summary>

On Linux and Apple silicon macOS, `nix build` builds the patcher CLI by default.
Use `nix run .#patcher` or `nix run .#sigscan` to run either CLI.
`nix build .#patcher-web` puts the browser patcher in `result/pkg/`.
`nix build .#plugins` puts the public plugin bundles and their index in `result/plugins/`.

- **Android (Linux with Nix):**

  ```sh
  nix develop
  nu scripts/phoenix.nu base.apk config.arm64_v8a.apk config.xxhdpi.apk config.en.apk
  ```

  Pass `config.armeabi_v7a.apk` instead of the arm64 split for a 32-bit phone. This builds the loader and the patcher, bundles the plugins, patches the splits, and installs them with `adb`.

- **Android (Windows):** `.\scripts\dev.ps1` (needs `cargo-ndk`, the Android SDK and NDK, and a JDK).
- **Windows desktop:** `.\scripts\dev.ps1 -Desktop` for the dev loop, or `cargo build --release -p phoenix-loader -p phoenix-inject` for `phoenix.dll` and the launcher. CI lints and tests the desktop crates on `windows-latest` (x86-64, MSVC) on every pull request, and builds both binaries with `-C target-feature=+crt-static`.
- **Linux desktop:** `cargo build --release -p phoenix-loader` (`target/release/libphoenix.so`).
- **macOS desktop:** `cargo build --release -p phoenix-loader` (`target/release/libphoenix.dylib`).
- **iOS:** built on macOS with Xcode for `aarch64-apple-ios` (see [`.github/workflows/ios.yml`](.github/workflows/ios.yml)).
- **Plugins and site assets:** `node web/tools/bundle-plugins.ts` and `nu scripts/site.nu web`.

The site itself lives in [sunbird-tools/site](https://github.com/sunbird-tools/site).

</details>

## Agentic development & Vibe Coding

## Help and contributing

Questions and bug reports are welcome in [Discord](https://discord.gg/HuJbSbZctZ) and [GitHub Issues](https://github.com/sunbird-tools/sunbird/issues). For a bug report, include your platform, the Sunbird version shown in Settings, the plugin involved if there is one, and what you did before it happened. Logs help, but remove tokens, message content, and anything private first.

If you are changing code, read [CONTRIBUTING.md](CONTRIBUTING.md) for how changes are reviewed, and [AGENTS.md](AGENTS.md) before touching code. AGENTS.md is the detailed map of the crates, build and debug workflows, signing and privacy rules, and code style. For Phoenix internals, start with the generated schema in [`docs/phoenix-356207.md`](docs/phoenix-356207.md) before decompiling anything again.

Want an AI assistant (**Antigravity**, **Claude Code**, **Cursor**, **Codex**) to install, customize plugins, or update binary signatures for you? Copy the prompt from [docs/VIBE-CODE-PROMPT.md](docs/VIBE-CODE-PROMPT.md) (or expand below):

<details>
<summary>Copy-paste Vibe Code Prompt for AI Assistants</summary>

```text
You are helping me set up, customize, or maintain Discord Phoenix with Sunbird on Linux x86_64 using the fork:
https://github.com/AtelierMizumi/sunbird (branch: linux-patches).

Key architecture facts (do NOT assume Electron/BetterDiscord):
1. Discord Phoenix is a native Rust GPUI desktop client (NOT Electron). BetterDiscord JS plugins cannot be loaded directly.
2. Sunbird injects `libphoenix.so` via `LD_PRELOAD` and runs TypeScript/JS plugins inside QuickJS (`crates/runtime` + `crates/runtime-desktop`), exposing `phoenix.*` APIs defined in `crates/runtime/phoenix.d.ts`.
3. This fork includes:
   - `crates/sigs/src/locate/stream_engine.rs`: engine vtable locator (`stream_quality_vtable`), with preset unlock handled by upstream `locate/stream.rs`
   - `crates/runtime-desktop/src/stream_override.rs`: runtime-toggleable Go Live 1080p/1440p/Source 60FPS unlock (`set_preset_unlock`, `set_engine_override`)
   - `crates/runtime-desktop/src/soundshare_fix.rs`: PipeWire `Error: 1001` fix hooking `pa_context_get_sink_input_info{,_list}` to filter corked (`corked != 0`), `speech-dispatcher*`, and `pulse.idle.timeout` sinks
   - `plugins/stream-unlock`: standard Sunbird plugin exposing toggles in Settings → Sunbird → Plugins
   - `packaging/arch/PKGBUILD`: Arch Linux package (`sunbird-phoenix-bin`)
   - `scripts/install-linux.sh`: generic Linux one-line installer
   - `scripts/sunbird-stats.sh`: live Go Live encoder/bitrate/FPS diagnostic HUD

First, inspect my system (distro, display server/launcher like Niri/Hyprland/KDE/GNOME, where my Discord Phoenix AppImage/binary lives, and whether `libphoenix.so` is already installed).
Then ask me or proceed with what I want:
- Option A (Install / Fix Launcher): Install via `packaging/arch/PKGBUILD` (`makepkg -si`) on Arch-based distros or `scripts/install-linux.sh` on other distros, and lock `~/.local/share/applications/com.discord.libdiscord.desktop` (`chmod 444`) so the AppImage never bypasses `LD_PRELOAD`.
- Option B (Vibe-code a new Sunbird plugin): Read `AGENTS.md`, `crates/runtime/phoenix.d.ts`, and `plugins/stream-unlock/src/index.ts`, write a new plugin under `plugins/<name>/`, bundle it with `esbuild` (`node web/tools/bundle-plugins.ts`), and install it to `~/.local/share/discord-phoenix/sunbird/plugins/`.
- Option C (Update after Discord Phoenix updates): Clone `AtelierMizumi/sunbird`, mount/extract the new `discord-phoenix` binary, run `cargo run -p sigscan -- <path-to-discord-phoenix> check`, update any broken locator in `crates/sigs/src/locate/stream_engine.rs`, verify with `cargo clippy -p phoenix-sigs -p phoenix-runtime-desktop -- -D warnings` and `cargo test -p phoenix-runtime -p phoenix-runtime-desktop -p phoenix-ui-desktop`, and rebuild `cargo build --release -p phoenix-loader`.

Safety rules:
- Never expose or log Discord tokens, `.env`, or `~/.ssh/*`.
- Never kill an active Discord voice call without asking first.
- Verify real command outputs before claiming success.
```

</details>

## Contributors

<a href="https://github.com/sunbird-tools/sunbird/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=sunbird-tools/sunbird" alt="Contributors" />
</a>

<sub>Licensed under [EUPL-1.2](LICENSE). Not affiliated with Discord.</sub>
