# Roadmap and open work

What comes next, what is left to try by hand, and what waits on others.
The reasons behind the design are in `docs/decisions/`; the limits of the
code in `docs/protocol.md` ("Known limits") and `docs/gui-spec.md`.

## 0.3.3 (Android first)

- [x] **A phone tells its sender when it is done:** its receive ends once
      the files are in, and the last report went with it, so the sender saw
      "is downloading: 0%" for good.
- [x] **"A phone" in the sender's line** (ADR 0027, decision 10, amended).
- [x] **The start-at-login notice shows once**, read or not (ADR 0024,
      Amendment 4).
- [ ] **Play:** the .aab (versionCode 3003) on closed testing.
- [ ] **Computers:** installers and `version.json`, when Giorgos says.

## 0.3.2 (Windows only)

- [x] **Signed for Windows:** the installer, its uninstaller and the app,
      with a HARICA code-signing certificate on a hardware token at the
      host (`docs/windows-dev.md`, "A signed installer").
- [x] **Libraries with security fixes:** SQLite 3.54.1 through rusqlite
      0.41.1 (RUSTSEC-2026-0459), url 2.5.9 (RUSTSEC-2026-0592), cookie
      0.18.3 (RUSTSEC-2026-0594); iroh-blobs 0.104.1 and redb 4.4.0.
- [x] **A short try in the Windows VM** (2026-11-27): the published 0.3.1,
      then 0.3.2 over it, every table's rows and the sticks' keys the same,
      a folder sent from Linux and received whole (direct); then Giorgos
      installed it on the laptop (the signature shown, his name as the
      publisher) and sent to it.
- [x] **The release** (2026-11-28): tag v0.3.2 = c5b975c; GitHub Release
      v0.3.2 with the signed installer and `SHA256SUMS-0.3.2.txt(.minisig)`;
      the site with Windows 0.3.2 and macOS, Linux 0.3.1, its sums signed;
      `version.json` serial 3 (0.3.2 newest for Windows, not a security
      fix); the live files checked against the signed sums.

## 0.3.1

- [x] **Fixes from two more security reviews** (2026-11-06): where a stick
      is received, received folders in quarantine on macOS, the link and
      its concealed mark in one write, Windows opens through held folders,
      room for a download on a nearly full disk, a file shared alone seen
      after every save.
- [x] **Review by Fable and Sonnet** of everything since 0.3.0
      (2026-11-06; 8 reviewers, each medium finding tried by a third): an
      older notice that could not be kept (schema 30), a held folder on
      Windows that another program's handle let go, a received folder
      named like a document package, one disk counted as two (phones),
      claims that counted bytes but not files; all fixed, with tests that
      fail without the fixes.
- [x] Giorgos's own transfers between the three systems. Found (all
      fixed): the new-version words; About too short on Linux (Close cut
      off), its checks not aligned, and its licence links broken on Ubuntu
      (the Firefox snap cannot read `/usr/lib`: the licences are now pages
      of the app, ADR 0024 amendment 3); "Each computer says this about
      itself" unclear; Quit slow on Linux. A stick with folders on a slow
      disk (FOTIS, 8 folders on an exFAT USB disk) took minutes to be
      watched at each start: notify walks the whole tree, a watch for each
      folder, and returns only then. That ran inside the share's task, so
      Quit and Stop sending waited for the walk to end (since 0.2.0). The
      watch is now set up on a blocking thread and awaited, and Quit stops
      the sticks all at once.
- [x] **A sweep for the same kinds of fault** (2026-11-06, four finders,
      each medium finding tried by a fifth). Fixed: "Show it in the file
      manager" did nothing on Linux (zbus's blocking call panicked inside
      the async command); "Choose what to get…" pushed Cancel and Save
      under the status box (since 0.2.0); Send's name and "Get the link"
      went out of the window from about five things chosen; Stop sending
      with a long name; windows taller than the screen, now made to fit
      and centred; "Report a problem" shows its address; the FAQ's "about
      1 GB" for a download; a 404 link in `release-keys/README.md`; "QR
      code" in the package descriptions and the releases in the metainfo;
      "Change…", the tree's rows, Receive's bottom links, the back links
      and the found-link green in dark mode. Left for later, below
      ("After the sweep").
- [x] **The release** (2026-11-06): the installers built from 042bad9
      (tag v0.3.1), the Mac's notarized by Apple; `SHA256SUMS` signed;
      `version.json` serial 2 (0.3.1 newest, and it fixes security
      problems of 0.3.0); GitHub Release v0.3.1 and the site, the live
      installers checked against the signed sums.

## 0.3.0

- [x] **A new version, told (ADR 0033):** the signed `version.json`, the
      line on Home and in the tray, About's setting. Tried with a test
      notice in the Windows VM, on Linux (the tray's line too) and on macOS
      (2026-11-05): a look, a changed notice refused, no connection, the
      setting off and on.
- [ ] Still to try: a start at login with no window. A proxy (HTTP and
      HTTPS, `tests/version_proxy.rs`) and a captive portal's page or
      redirect (`new_version` tests) are covered by tests.
- [x] **Keys wiped from memory when dropped** (`zeroize`); what is not
      wiped yet is in `docs/protocol.md` ("Known limits").
- [x] **Hardening from the security reviews:** bounds on what a peer may
      send or hold (ADR 0031), received files marked as from the internet
      (ADR 0032), shared files opened without following links, and the
      SHA-256 sums signed with minisign.
- [x] **The release** (2026-11-05): the three installers with their
      signed SHA-256 sums on the site and in GitHub Release v0.3.0, and the
      first `version.json` (serial 1, newest and security 0.3.0). Live sums
      and signatures checked from outside; the Windows installer tried over
      0.2.1 in the VM.

## 0.2.1

- [x] **From the link page to the app (ADR 0030):** "Open in OurStick" on
      the link page, and a link copied seen when the window comes back.
      Tried by hand on Linux and Windows (Firefox and Chrome).
- [x] **Quit within reach:** `Quit OurStick…` on Home, and on Linux a tray
      icon that comes when the panel does.
- [x] **The release:** the three installers with their SHA256 sums on the
      site, with the link page, the new texts and the new demo video
      (2026-11-04); GitHub Release v0.2.1.

## 0.2.0

- [x] **A simpler window (ADR 0028):** Send and Receive, nothing copied;
      one folder sent is the stick itself; what is received goes to
      Downloads, and "Move to another folder…" moves it. Tried by hand on
      Linux, Windows (VM) and macOS (2026-10-20), both ways.
- [x] **The release:** the three installers with their SHA256 sums on the
      site, a new demo video (2026-10-21); GitHub Release v0.2.0.

## 0.1.3

- [x] **The window opened after a start at login, on Linux:** it was blank
      (white) in 0.1.1 and 0.1.2. The start at login itself works on all
      three systems (Linux tried on 2026-10-15: started hidden, the sticks
      shared again).
- [x] **The release:** the three installers with their SHA256 sums on the
      site (2026-10-17); GitHub Releases once the repository is public.

The Linux package is `ourstick` from 0.1.1 (it was `our-stick`): it
replaces 0.1.0 when installed. Opened as a downloaded file, Ubuntu's App
Center shows a `.deb` by its package name, with no icon, publisher or
licence; nothing in the package changes that (only the Snap Store does).

## Next

- [ ] **Updates on Windows and macOS:** today an installed app never updates
      itself. Tauri's updater: the app checks a small file on the site,
      downloads the new version signed and installs it. Needs an update
      signing key, kept like the others (if it is lost, no installed app can
      be updated again). An ADR first.
- [ ] **A Snap for Ubuntu:** found by search in the App Center, with an icon,
      a verified publisher and updates of its own. The hard part is
      confinement (the system keyring, `~/OurStick`, the file manager's
      bookmarks). The `.deb` stays for other distributions. An ADR first.
- [x] **Sign the Windows installers** (0.3.2, 2026-11-28): the NSIS
      installer, its uninstaller and the app, with a HARICA certificate on
      a hardware token (`docs/windows-dev.md`). The MSI is not built.
- [x] **Room for a download** (ADR 0008, amendment 1, 2026-11-06): the
      system keeps a twentieth of the disk, at most 2 GiB (was a tenth, at
      most 20 GiB), and a download's scratch room is never more than what
      it fetches and a little more (was 2 GiB however small).
- [ ] **Windows opens by path (to decide):** a shared file is opened
      through folders held open, but by path, so someone who can write in
      the shared folder could turn a held folder (emptied first) into a
      junction in place between its check and the open. Since 2026-11-06
      the folders are looked at again once the file is open (std only), so
      that junction is refused unless it is put in and taken out again
      within the open itself. Closing it fully takes opens relative to the
      held folders (`NtCreateFile` with a root directory), which is unsafe
      code (Giorgos's approval), or a crate that does it.
- [x] **macOS: received folders marked too** (ADR 0032, amendment 1,
      2026-11-06): every folder a download makes gets the quarantine, so a
      `.app` inside a stick is in quarantine itself; a move to another
      disk keeps the marks.
- [x] **macOS: the concealed mark in the same write** (2026-11-06): "Copy
      link" writes the link and `org.nspasteboard.ConcealedType` as one
      pasteboard item, at once, through the system's `osascript`
      (JavaScript for Automation, about 0.15 s), the link on its input; no
      unsafe code, no new crate. arboard's two writes remain only if that
      fails.

## Keys and computers (ADR 0021, rule 7)

- **"Move to another computer":** a stick's keys never move by themselves;
  an explicit action sends them to the new computer and stops the stick on
  the old one, so there is never a second owner. A later ADR.
- **Linux: notice a copied home folder** (the Secret Service's keyring file
  comes along): another machine id than the one the device recorded, so
  ask before sharing its sticks.

## To try by hand

- [ ] **A stick on a full disk:** drop more than fits; the app must refuse
      the copy and say how much is free.
- [ ] **Linux without the usual desktop:** an X11 session, and GNOME without
      the AppIndicator extension. Without a tray the app must say why and
      keep its window reachable.
- [ ] **The relay-only message, for real:** a reader that cannot connect
      directly (both sides behind strict NATs), downloading for over 30 s;
      the app must show how to let OurStick through the firewall. The core
      is tried over the public relays (`tests/relay_only.rs`, ignored by
      default: a reader with no direct path gets the stick, and the owner
      says so after 30 s); still to see the app's line on each system.
- [ ] **A big folder:** about 900 GB in 146 000 files, 10 levels deep: the
      link at once, partial versions every 3 minutes, a restart halfway,
      flat memory, two readers at different places, and paths over Windows'
      260 characters.

## After the sweep (2026-11-06)

Small faults the sweep found and 0.3.1 leaves as they are:

- Linux: "Open folder" goes through `xdg-open`, so an app that took
  `inode/directory` (VS Code, VLC) opens instead of the file manager, and
  a failure is never said; ask `org.freedesktop.FileManager1.ShowFolders`
  first (off the async runtime).
- Linux: "To open OurStick again" shows Ubuntu's places on KDE, Cinnamon,
  Xfce too; choose by `XDG_CURRENT_DESKTOP`.
- macOS 11–12: the firewall advice names Ventura's path; the first-start
  Local Network step says macOS will ask, but only 15 and later ask.
- Linux: the relay advice "allow incoming UDP (ufw or firewalld)" names
  no port that can be allowed.
- Linux: `WEBKIT_DISABLE_COMPOSITING_MODE=1` reaches every program the app
  starts (a browser, a mail app); set it on our webviews' settings
  instead.
- The site's download section shows no version or link to what is new.
- The main window (700 × 600) is not made to fit a small screen
  (`preventOverflow`).
- A sent stick with many computers listed: "+ Add more" opens below the
  view.
- Receive: many renamed names and "still counting" can push Download
  below the view.
- The Local Network note is red and unboxed where its siblings are amber
  and boxed; paused and stopped look different on Send and Receive; the
  dialogs put the safe blue button on different sides; Receive's steps
  put their buttons mid-window; "Clear this list" changes sides; the tray
  still says "Waiting for the sender" after Home says the sender did not
  answer.

## Performance and polish

- **One folder by two paths (Linux, rare):** inotify keeps one watch per
  folder, and notify one path per watch. Two files sent alone from one
  folder reached by two paths (one through a link) share that watch, and
  one file's changes can then arrive under the other path and be taken as
  a neighbour's. Watching the folder as the disk names it, keyed by device
  and inode, would close it.
- **Small files:** a stick of 100 000 small files (464 MB) took 18 minutes
  the first time, Linux to Linux, before ADRs 0014 and 0016 (placing and
  fetching in batches), the sender using 1.24 GB of memory. Measured again
  on 2026-11-06 with 0.3.0's CLI (`tools/measure/reader-memory.sh`), both
  sides on one Linux computer and both folders in RAM: the first catalogue
  about 10 s, the download 13.9 s (34 MB/s), the reader's memory at most
  75 MB and 17 threads, the sender's 87 MB. From a spinning disk the same
  day (084d9e5's CLI; 100 000 files of random bytes, 465 MB, on a 6 TB
  SATA disk, dropped from the page cache first; the reader writing to
  RAM): the first catalogue about 46 s, the download right after it 11.6 s
  (40.7 MB/s, the files still cached by the catalogue); with the catalogue
  kept and the cache dropped again, the download from the cold disk
  15.6 s (30.1 MB/s). The reader at most 86 MB and 17 threads, the
  sender 124–146 MB. To a Mac the same day (0.3.0's CLI on a MacBook on
  Wi-Fi, writing to its SSD; the owner on Linux, its files in RAM): 8 min
  33 s (913 KB/s), the reader at most 98 MB and 24 threads, the sender
  96 MB. The time is the Mac's disk: each file is synced with
  `F_FULLFSYNC` (std's `sync_all` there), 4.5 ms a file on that Mac
  against 0.1 ms for a plain `fsync`, so 7.5 of the 8.5 minutes. Still to
  measure: to Windows (`FlushFileBuffers` flushes the disk's cache too),
  from a real PC, not the VM (its network chokes under QUIC).
- **Small files on macOS (to decide):** `sync_all` is a full flush of the
  disk's cache on macOS (`F_FULLFSYNC`), 4.5 ms a file. A plain `fsync`
  for each file and one full flush before the files' records are written
  would keep the order a power cut needs, for about a fortieth of the
  time on 100 000 small files.
- **The receive window's "it fits" (review of 2026-11-06):** the window
  compares a stick's bytes with what is left, while the download's claim
  adds the largest file's copy, the scratch room and a block and a record
  per file; on a nearly full disk the window can say "it fits" and the
  download then waits for room. One core function for what a selection
  claims, used by both.
- **The tao log cap (review of 2026-11-06):** `tao=debug` is added to any
  `RUST_LOG`, so a quieter one (`off`, `error`) gets tao's debug lines;
  give tao the lower of debug and what the user asked, and test the filter
  with recorded events.
- **The manifest is sent whole** at every new version (about 100 bytes a
  file: 100 MB for a million files). If it matters: send only what changed
  (a protocol change, its own ADR).
- **One read per file (ADR 0011, to write):** today a file is read twice
  before its blob exists, since the nonce prefix comes from the hash of the
  whole file (ADR 0003). A nonce per 64 KiB chunk, derived from that
  chunk's plaintext and index, would encrypt as it reads. Costs: blob
  format version 2, a security review, 24 bytes more per chunk.
- **A parallel catalogue:** one file at a time today; measure two on an SSD
  and on a spinning disk first.
- **Giving way after a restart** (ADR 0017, amendment 1): a new process can
  take the disk for slower than it is and send slowly for a few minutes.
- **Watching very many folders:** past Linux's watch limit the sender checks
  every 60 s instead, walking the whole folder; measure what that costs on
  a spinning disk, and whether to say how to raise the limit.
- **Reading progress:** show "reading 40 %" for a big linked folder, and for
  a big drop before its first partial version.
- **Linking the same folder again** reads it all again; keep a removed
  entry's records for a while and reuse them.
- **Old caches:** remove the folders of ADR 0005 (`cache/<stick>/blobs/`,
  `staging/`), which nothing reads any more.
- **The relay diagnosis on one network:** after a direct path was seen and
  lost, say so, not "a firewall".
- **macOS asks for the Downloads folder** at start, for sticks received
  there; ask only when a stick is first received there.
- **Windows: the drive marker `.ourstick-drive` shows in Explorer;** mark it
  hidden and system.
- **Error words:** a database failure inside some errors (download, space,
  locks, places, linked) shows its own text rather than the plain words.
- **A USB drive icon for the Linux bookmark,** if file managers allow one.
- **The receiver's code:** one lock for every received stick's changes
  (stopping one makes the others wait), and no unit tests yet for its
  pause/resume order; a seam for the app side would allow them.

## Upstream

- **iroh-blobs: an `FsStore` shut down leaves threads behind** (ADR 0018):
  fixed upstream the same way in 0.104.0 (iroh-blobs#293) before our draft
  was sent. OurStick uses 0.104.1 since 2026-11-07, without
  `third_party/iroh-blobs`.
- **iroh-blobs: a store on a runtime it is given:** not to be sent;
  iroh-blobs keeps a store's own runtime on purpose (iroh-blobs#249).
- **iroh-blobs: GC stops for good after any error.** OurStick no longer
  runs its GC; someone else reported it as iroh-blobs#291 (open).
- **glib 0.18 (RUSTSEC-2024-0429, Dependabot alert 1):** its
  `VariantStrIter` is unsound, but no crate in our Linux build calls
  `Variant::array_iter_str()`, the only way to get one (checked
  2026-11-07). glib 0.18 comes with Tauri 2's gtk 0.18, on Linux only.
  When a Tauri 2.x release moves to gtk 0.19 (tauri#16170), move our own
  `gtk` to 0.19 in the same change; that needs rust-version 1.92 (ask
  first).
- **iroh: a direct path lost and not found again** on one LAN after a pause
  of about 20 s; worked around by connecting again (`docs/protocol.md`,
  "Relay policy"). Worth a report with a small reproduction.
- **ksni: `ProvideXdgActivationToken`,**
  https://github.com/iovxw/ksni/pull/43. Once a ksni release has it, drop
  `third_party/ksni` and its `[patch.crates-io]` entry.

## Later

- **Our own relay** (ADR 0006), only if n0's public relays are not enough.
- **Receiving in a browser (to decide, after the iPhone app):** not in v1
  (CLAUDE.md). An ADR first. Notes from 2026-12-02, nothing built:
  - *How:* iroh 1.2 builds for browsers (WebAssembly) and speaks the same
    ALPNs, so a page at `ourstick.com/s/` could fetch the record and blobs
    from a 0.3.x sender unchanged. iroh-blobs has only its memory store
    there. Reusable as they are (no disk, no SQLite): ticket, cipher,
    record, report, stick_id, untrusted (~1 600 lines); the download and
    transport code (~10 400 lines) is tied to the disk store, so a small
    new receiver.
  - *Relay:* a browser has no direct path in iroh ("all connections from
    browsers … via a relay server"), and n0 says its public relays are
    for "development and hobby use only", rate-limited. Relay-only means
    our own relay (Hetzner) or a paid one: our own infrastructure, which
    CLAUDE.md rules out today.
  - *Direct (P2P) instead:* WebRTC is the one way a browser opens a direct
    path, Safari included. The "hello" (offer, answer, candidates) goes
    over the existing iroh connection through the relay (a few KB), then
    the files go direct; the relay only for the cases where no direct path
    opens (often quoted 15–25%, vendor figures). Needs a STUN server (a
    public one sees the receiver's address; our own is near zero load).
    Costs: WebRTC in the sender's app (desktop and Android; crates
    `webrtc` or `str0m`, a large network-facing dependency to approve);
    iroh's custom transports are `unstable-custom-transports` in 1.2; the
    one bridge crate, `iroh-webrtc-transport`, is a third party's
    0.1.0-alpha ("experimental", for iroh 0.98), so we would write our
    own. About twice the work of relay-only. Senders on 0.3.x would serve
    browsers only through the relay.
  - *Browsers:* Chrome/Edge on a computer can write into a chosen folder
    (File System Access: folders, big files, resume); Firefox and Safari
    a file or a zip at a time, no resume; the iPhone the weakest. The tab
    must stay open; no following the stick.
  - *Trust:* the link page already runs our script with the whole link in
    its address, but today it is tiny and its CSP forbids any connection.
    A receiving page needs `connect-src` to the relay and a large Wasm
    module: a looser net, said plainly.
  - *Ruled out:* Android Instant Apps (ended December 2025); a server that
    holds files. Later perhaps an iPhone App Clip.
  - *Suggested path:* stage 1 relay-only with a size cap (a few photos),
    stage 2 the direct WebRTC path that lifts the cap. First a spike:
    1–2 days for the list and one file through the relay, 2–3 days for a
    WebRTC path between a browser and a test sender (home and phone
    hotspot), then the ADR with real numbers. Needs
    `rustup target add wasm32-unknown-unknown`.
- [x] **Android:** Play's app signing key is in
  `apps/website/site/.well-known/assetlinks.json` beside the upload key's
  (2026-11-28). The upload key (`ourstick-upload.jks`, made 2026-11-06) is
  not in the repo.
