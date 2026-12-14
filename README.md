# RustRemote

<img src="assets/icons/rustremote.png" width="96" alt="RustRemote app icon">

A native **Rust / GTK4** remote session manager for Linux and macOS with tabbed SSH
terminals, graphical SFTP, saved sessions, and RDP. Linux also supports VNC and
serial connections.

**Preview software. English is the default; French is available in Settings
(restart required).** Developed independently, without proprietary MobaXterm code.

[macOS Apple Silicon preview](https://github.com/aurelson101/rustremote/releases/tag/macos-v0.9.9-preview) ·
[Linux AppImage 0.9.9](https://github.com/aurelson101/rustremote/releases/tag/linux-v0.9.9-preview) ·
[Windows MSI preview](https://github.com/aurelson101/rustremote/releases/tag/windows-v0.9.9-preview) ·
[Validation](docs/VALIDATION-0.9.2.md) · [Roadmap](docs/ROADMAP.md) ·
[Security](docs/SECURITY.md) · [License](LICENSE)

## Screenshots

These are real application windows from an isolated local test lab. No production
server, personal credentials or customer files are shown. Remote terminal output
and user-defined names retain their original language.

### SSH terminal and session folders

![English SSH terminal with nested session folders](docs/screenshots/terminal-ssh.png)

### Graphical SFTP transfers and remote editing

![English SFTP local and remote panes with persistent transfer queue](docs/screenshots/navigateur-sftp.png)

### RDP session settings (Linux client)

![English RDP profile editor](docs/screenshots/rdp-settings.png)

### Application settings and language selection

![English settings with language selector](docs/screenshots/settings.png)

### Desktop and client diagnostics

![English desktop and client information](docs/screenshots/system-information.png)

## Features

- **SSH:** integrated VTE/OpenSSH tabs, keys, SSH Agent or profile passwords,
  strict host key checks, resizing, zoom and controlled copy/paste.
- **SFTP:** local/remote panes, multiple files and recursive folders, upload/download
  buttons, drag local files into the remote pane, double-click navigation, context
  menus, remote UTF-8 editor, conflict detection, rename, permissions and deletion.
  Search both panes, toggle hidden files, folders-first sorting. Changing a filter
  clears selections to avoid transferring hidden rows; a local refresh preserves
  the remote selection. Progress, cancellation and verified file resume;
  HostName and ProxyJump support. Single-click folders to enter; Ctrl/Shift retain
  multiple selection. The context menu and keyboard activation remain available.
- **Organization:** nested folders, drag sessions/folders to another folder or use
  **Move…** in the context menu. Folder moves retain their descendants. Import/export
  uses RustRemote JSON; optional age encryption protects profile metadata.
- **Credentials:** passwords belong to their SSH/RDP profile and may be saved in
  macOS Keychain or Linux Secret Service. Passwords and private keys are never exported.
  Select local SSH key, `known_hosts`, and OpenSSH configuration files after importing a profile.
- **RDP:** system FreeRDP 3 client, domain, protected password input, certificate/NLA
  checks, sizing and monitor options, opt-in clipboard/audio/device redirection.
- **macOS / Apple:** Apple preset and machine icon; TigerVNC DH / Apple ARD
  account authentication (RFB type 30), restricted to SSH through the same Mac,
  with no fallback to VNC password-only or unauthenticated access. The system viewer
  prompts for the macOS account/password; these credentials are not saved by RustRemote.
- **VNC / serial:** TigerVNC with an SSH tunnel option; integrated picocom terminal.
- **Discovery:** opt-in private IPv4 (/24) and IPv6 ULA (/120) TCP discovery, cancellable and
  bounded to 8 workers per process / about 30s. Start with its offline simulation, then right-click
  a device to create an SSH/Linux, Windows/RDP, Apple/ARD or VNC profile. Choose
  an existing folder or create a nested folder, then enter your account and options
  in the regular editor. Service hints are **not confirmed OS identification**.
- **Tools:** SSH local/remote/SOCKS tunnels, reviewed macros and Multi-Exec, Ping /
  Traceroute, public key fingerprints, desktop/client information, profile directory.
- **View:** show/hide panels and bars, expand/collapse folders, session search,
  terminal focus mode, reset layout, fullscreen and zoom.

## Discover devices and save connections

Use **Tools → Discover devices…**. Simulation is enabled initially and sends no
packets. For a real scan, enter a private IPv4 CIDR (maximum /24), an IPv6 ULA range
(maximum /120), or a loopback address,
leave offline mode, and explicitly confirm authorization for that range. Editing
that range clears the authorization. Changing the range or simulation mode also
clears old results and cancels/discards an obsolete job. Public/link-local targets
are refused. IPv6 link-local addresses requiring an interface are refused. Only one real discovery scan runs at a time. The final status
distinguishes completion, cancellation and timeout, with checked/total host counts.
Ports 22/3389/5900/445 are probed; an RFB security advertisement can identify an
Apple ARD service. No credentials, remote commands or operating-system exploits
are used. SSH alone does not distinguish Linux, macOS and Windows.

Optional **Resolve DNS/mDNS names** uses `/usr/bin/getent` and the host NSS
configuration (including mDNS when configured). It can send additional resolver
queries: opt in explicitly. Up to 32 discovered devices are resolved, at most 800 ms
each within the scan budget. Names are untrusted display hints; profiles retain
the scanned IP address. It is not a DNS-SD inventory of all services.

Right-click a result or click **Add as connection…**, choose the connection type,
and fill in the account, domain/key/password options and session folder. The normal
editor can select an existing folder or create a nested one. Nothing connects
when saving. Profiles created from simulated devices remain marked as simulations.
A folder's context menu also offers **New Apple connection in this folder** and VNC.
Blank Apple SSH gateway fields use the Mac host and account entered in that editor.

![Device discovery in English, simulated addresses only](docs/screenshots/network-discovery.png)

## Connect to a Mac

1. On the Mac, enable **Screen Sharing** or the appropriate **Remote Management**
   permissions for your account, and **Remote Login** for SSH. See Apple's
   [Screen Sharing documentation](https://support.apple.com/en-ca/guide/mac-help/mh11848/mac).
2. Click **Apple**, enter the Mac host, account name and port **5900**. Keep the SSH
   tunnel enabled and enter the **same Mac host**, its SSH port and SSH user in the
   gateway fields below. SSH uses your agent/configuration and checks the host key.
3. **From a Mac**, RustRemote opens macOS **Screen Sharing** on a loopback port
   forwarded by the SSH tunnel. The tunnel never prompts: use a key or the SSH
   agent, and approve the Mac's host key first (for example by opening an SSH
   session to it once). Screen Sharing asks for the macOS account itself.
   **From Linux**, install **TigerVNC 1.14+ with DH support**. Enter your macOS account and
   password in its authentication window. RustRemote does not pass them in command
   arguments or export them. Direct Apple ARD is refused because type 30 alone
   does not authenticate the server or encrypt the entire desktop.
4. For files and a terminal, create an **SSH** profile with machine type
   **macOS / Apple**, then open SFTP. macOS Remote Login must allow that account.

![Apple profile preset in English, with a simulated host](docs/screenshots/apple-settings.png)

This is standard-mode Apple ARD account authentication through a system viewer,
not Apple's high-performance/SRP mode or a native ARD management console. The
Linux simulator checks the handshake, account rejection and pixels; **no physical
Mac or macOS VM has been qualified**. The Apple handshake and SSH tunnel are tested
in separate local labs; a complete real-Mac end-to-end test remains pending.

## macOS Apple Silicon preview

The 0.9.9 preview provides SSH/SFTP, RDP via FreeRDP SDL and Apple Screen Sharing
over an SSH tunnel. The released package is built by CI on macOS 15; interactive
tests were run on macOS 27.2.1 with Apple Silicon. Serial is available in simulation.

1. The app embeds GTK, VTE and their libraries. Homebrew is only needed for RDP
   (`brew install freerdp`). The release requires macOS 15.0 or later
   (`LSMinimumSystemVersion`), the version its libraries were built for; a local
   build requires the macOS version of the build machine.
2. Download `RustRemote-0.9.9-preview-macos-arm64.dmg` and its SHA-256 file from
   the [macOS preview release](https://github.com/aurelson101/rustremote/releases/tag/macos-v0.9.9-preview).
   Run `shasum -a 256 -c RustRemote-0.9.9-preview-macos-arm64.dmg.sha256` beside the DMG,
   then open the disk image and drag RustRemote to Applications. The app is not notarized: if macOS
   blocks the first launch, choose **Open Anyway** in System Settings › Privacy &
   Security. Third-party licences are in `RustRemote.app/Contents/Resources/licenses`.
3. The app is ad hoc signed. For a local build, install the build dependencies
   with `brew install rust pkgconf gtk4 vte3 openssl@4`, then run
   `python3 scripts/build-macos-app.py`. Verify the SHA-256 file in `dist`, open the
   DMG and drag RustRemote to Applications. Use `--app-only` for a development bundle.
   `--homebrew-runtime` builds the older bundle that links to Homebrew instead.

Application shortcuts use **Cmd** on macOS (Cmd+B sessions, Cmd+=/−/0 zoom,
Cmd+W close tab, Cmd+F find), so Ctrl keys reach the remote shell, for example
the tmux prefix. In the terminal, Cmd+C, Cmd+V and Cmd+A copy, paste with the
usual confirmation, and select all.

Validation covers graphical SSH and SFTP in loopback, a temporary Apple Keychain
entry, and an RDP session against IronRDP with NLA and a SHA-256 certificate
fingerprint. RDP against Windows and redirection of devices remain to be tested.

## RDP controls

Move the FreeRDP window by its title bar and resize it by an edge. On macOS
and Linux, open the profile's **RDP controls…** menu. On Windows, use
**RDP options…**. Display modes include fixed resolution, dynamic resize,
scaling and full screen. On macOS with SDL3, Right Shift + Enter toggles
full screen and Right Shift + G toggles keyboard and mouse capture.

Clipboard, printers and a local folder are optional. A shared folder is
available on the remote PC under `\\tsclient\RustRemote` when its server
policy allows drive redirection. Use an ordinary dedicated folder, avoid
links and keep sensitive files elsewhere. The remote PC can write to it.
Reconnect to apply new redirection settings. Printer support depends on
the FreeRDP build and the server policy.

For a window that moves or resizes without changing the remote resolution,
choose the local scaling mode. Select a FreeRDP monitor for full screen. Enable
reconnect only if you want FreeRDP to retry a lost connection up to three times.
Transfer feedback reports FreeRDP requests and errors. Verify the resulting file
in the destination. On macOS, drop a .app into RDP transfers to prepare a ZIP.

Use the copy buttons to move one file in either direction between your device
and the selected local RDP share. RustRemote reports bytes copied, supports
cancellation and retry, and publishes completed files without replacing
existing files. Copies started in Explorer or Finder use FreeRDP and the
operating system. RustRemote cannot calculate their byte progress.



## Windows port — experimental preview

Targets: **Windows 11 x64** and **Windows Server 2022 x64 with Desktop Experience**.
The [experimental Windows x64 MSI](https://github.com/aurelson101/rustremote/releases/tag/windows-v0.9.9-preview)
is available. Full desktop feature parity, MSIX, and WinGet remain in progress.
The GUI targets Windows Desktop Experience. An MSI upgrade under the same Windows
account keeps the desktop shortcut and PATH options. Pass `DESKTOPSHORTCUT=0`
or `ADDTOPATH=0` to turn them off during the upgrade.

The isolated [GTK4/ConPTY prototype](experiments/windows-probe/README.md) provides
a live local terminal: ANSI/UTF-8 display, Unicode/IME input routing, terminal keys,
window resizing, selection/copy, confirmed paste (button, right click or Ctrl+Shift+V),
and disconnect. Input queues and screen memory are bounded; a private Windows Job
Object controls the session process tree. It starts only after an explicit click.

Native **Server 2022** CI covers build/unit tests, streaming input/output, resize,
normal exit/cancellation, and IM commit → ConPTY → GTK display → resize → disconnect.
See the [validation evidence](docs/validation/windows-probe.json) and
[manual native workflow](https://github.com/aurelson101/rustremote/actions/workflows/windows-probe.yml).
Real loopback SSH is also qualified on Server 2022 and Windows 11 ARM64 running
an x64 executable under emulation ([SSH evidence](https://github.com/aurelson101/rustremote/actions/runs/43822234477)).
This does not qualify physical Windows 11 x64, hardware IME, AD or peripherals.
The profile manager stores passwords in Windows Credential Manager, supports
optional DPAPI profile encryption and strict known_hosts checking.

The prototype now includes **Open SFTP**: local/remote panes, single-click folder
navigation, files/folders upload and download, UTF-8 remote editing, rename,
folder creation and confirmed recursive deletion. Network and filesystem work
runs outside GTK. Native Server 2022 transport tests pass for passwords, encrypted
keys, Unicode/binary transfers, conflicts and permissions; browser qualification passes on Server 2022 and Windows 11 ARM64 with an x64
executable under emulation ([native run43852937335](https://github.com/aurelson101/rustremote/actions/runs/43852937335)). Existing destinations are refused; editing requires the
server's OpenSSH atomic-rename extension. This remains an experimental browser,
with default transfer budgets and no persistent Windows transfer queue.

### Native Windows Server 2022 captures

These are captures of the prototype's own GTK window on an ephemeral Windows CI
runner, not mockups or screenshots of the complete Windows product.

![Native Server 2022 ANSI preview](docs/screenshots/windows-server2022-preview.png)

![Native Server 2022 live ConPTY terminal](docs/screenshots/windows-server2022-terminal.png)

The Windows MSI uses the bundled FreeRDP client. The
[Windows 11 ARM64 check](https://github.com/aurelson101/rustremote/actions/runs/49231196202)
verified the published x64 MSI's SHA-256, installed it under emulation and
activated a desktop against a local IronRDP server with certificate pinning.
[Windows Server 2022](https://github.com/aurelson101/rustremote/actions/runs/49228042130)
also passed the FreeRDP test with the staged client. These checks cover a local
test peer. Sessions with a real Windows host and clipboard support remain unverified.

If the bundled client is missing, the experimental mstsc fallback may be used.
Its loopback diagnostic fails at the CredSSP public-key exchange on both Windows
runners. The native SSPI check passes separately.

Still required: graphical Apple/VNC integration, remaining application adapters, full UI workflows and
installer/dependency-security tests.
The distribution order remains **functional Windows MVP → tested MSI → WinGet →
MSIX and signing**. See the [ordered roadmap](docs/ROADMAP.md).

## Linux compatibility

The x86_64 AppImage is built in a **pinned Debian 12 userspace**, with an audited
minimum **glibc 2.36**. It bundles GTK 4.8, VTE 0.70, protocol libraries, SVG loaders
and compatible input-method modules. Graphics drivers and their libraries come
from the host. The build does not require sudo or a Docker daemon.

| Environment | Verification |
|---|---|
| Ubuntu 26.04 / GNOME | Local protocol and graphical tests; see the validation report. |
| Debian 12 baseline | Isolated X11 startup on the actual older userspace. |
| KDE Plasma, Xfce, Cinnamon / Mint and other glibc distributions | Standard GTK/X11/Wayland integration; full desktop installations are not certified. |

This asset targets **x86_64 + glibc ≥ 2.36**, not every Linux architecture or libc.
ARM and musl-only systems need separate builds. A graphical desktop, fonts and
system protocol clients are required. The `-ABI.json` release asset records the
libraries used to build this version.

```bash
sha256sum -c RustRemote-0.9.9-preview-x86_64.AppImage.sha256
chmod +x RustRemote-0.9.9-preview-x86_64.AppImage
./RustRemote-0.9.9-preview-x86_64.AppImage
# Without FUSE:
APPIMAGE_EXTRACT_AND_RUN=1 ./RustRemote-0.9.9-preview-x86_64.AppImage
```

Protocol clients: OpenSSH, **FreeRDP 3** (`xfreerdp3` or a verified version-3
`xfreerdp`), TigerVNC and picocom. Ping/Traceroute need their system tools.
Saving passwords requires a Secret Service implementation, such as GNOME Keyring
or a compatible KWallet setup. RustRemote does not install or start system services.

## Build and verify

Source builds require Rust/Cargo 1.93 or later (`rust-version`), GTK ≥ 4.8 and
VTE GTK4 ≥ 0.70 development packages, OpenSSL, libssh2, pkg-config and a C compiler.

```bash
cargo build --locked --workspace --bins
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# Portable AppImage; Python 3.11+, Cargo and unprivileged user namespaces required:
./scripts/build-appimage.sh
# Also test startup inside the older build userspace:
python3 scripts/build-portable-appimage.py --validate
```

The build downloads checksum-pinned base/toolchain inputs, vendors locked Rust
crates, and installs build dependencies only inside `.tools/portable`.

The Linux, macOS and Windows packages share one version, the root `Cargo.toml`
version (source: 0.9.9). `python3 scripts/package-version.py --check` verifies
that the shared core and the Windows preview manifests match it. The **Packages**
workflow (push to `release/**` or manual run) builds and verifies the AppImage in
Debian 12, the macOS bundle and the Windows MSI from the same commit, as CI
artifacts; publishing a release remains a separate, explicit step. Each package
includes the licence text of every Rust crate it links (`rust-crates` folder).
`RUSTREMOTE_NATIVE_BUILD=1 ./scripts/build-appimage.sh` creates a package for the
current build system instead of the portable baseline.

For a temporary demo: `cargo run --locked -- --demo`. `--offline` blocks actual
connections. Leaving demo mode opens personal profiles without importing examples.
Profiles live in `$XDG_CONFIG_HOME/rustremote` when set to an absolute path.
The default is `~/Library/Application Support/rustremote` on macOS and
`~/.config/rustremote` on Linux.
Keep the `rustremote-askpass` helper beside a manually installed executable.

## Current limits

SFTP operations default to **16 MiB, 128 entries, 8 levels and 30 seconds**;
Settings offers bounded per-transfer limits (up to 1024 MiB, 4096 entries, 32 levels,
3600 seconds). Directory listings and the text editor retain their own safety limits.
text editing is UTF-8, up to 1 MiB. File resume verifies the existing prefix;
recursive folder resume is not implemented. The persistent per-profile queue offers
pause, retry, clear completed and explicit restart after reopening. Queue metadata
is private and follows the active profile store encryption; no passwords are stored
in it. Profile renames or encryption changes do not migrate old queue files.
Interrupted uploads may leave a partial remote file. Deletion is permanent and
requires confirmation. Custom ProxyCommand is refused; bastions require a
key/agent and an already approved host key.

RDP/VNC use external clients. Windows/AD, physical printers/audio/multiple monitors,
serial hardware and long-duration memory behaviour are not fully qualified.
GTK diagnostics and tested paths are recorded in the validation report.
RustRemote is not a complete reimplementation of MobaXterm or FileZilla.

## Privacy

**No telemetry, advertising tracking or automatic crash uploads to the maintainer.**
Profiles, credentials and transfers are processed locally or sent to the endpoints
chosen by the user. Read the [Privacy Policy / Politique de confidentialité](PRIVACY.md)
for local storage, network operations, support requests and deletion information.

## Code signing policy

RustRemote is not currently enrolled in SignPath Foundation and does not claim
SignPath-signed releases or sponsorship. The Windows preview MSI is unsigned,
and the macOS preview uses ad hoc signing.
The project maintainer is [@aurelson101](https://github.com/aurelson101), responsible
for original-code changes and reviews and designated to approve any future signing
requests. No signing pipeline is active. A future SignPath workflow must verify
source/build provenance, require MFA for participants and manual release approval,
and must not sign third-party programs as RustRemote's own code. Acceptance remains
subject to SignPath review, including its policy on network discovery features.

## License

Copyright (c) 2026 aurelson101 and the RustRemote contributors.

Original RustRemote material is licensed under the **GNU General Public License,
version 3 only (GPL-3.0-only)**; see [LICENSE](LICENSE). Personal and professional use,
modification and redistribution, including sale, are permitted under that license.
Distribution must preserve recipients' GPL rights and provide the corresponding
source as required by the GPL. There is no warranty.

This replaces the custom no-resale license for the current source revision onward;
already published tags and binaries retain their included licensing terms. No old
release is silently relicensed or rebuilt. Third-party components retain their own
licenses; see [NOTICE](NOTICE) and the notices inside the AppImage. This license
change does not by itself establish eligibility for SignPath.
