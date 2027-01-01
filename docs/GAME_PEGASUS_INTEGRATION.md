# Pegasus-style Game Center integration

## Decision

Cheip OS will use Pegasus as a compatible catalog and asset convention. The
visible frontend will remain a native Rust and Slint application inside the
Cheip Shell.

Pegasus provides a useful product model for this project. Its collection and
game metadata describe platforms, launchers, artwork and game details. Its
theme system is implemented with Qt/QML and owns the whole screen. Cheip
already owns the KMS renderer, Wayland compositor, input routing and Slint
window, so adding a second Qt/QML runtime would create another rendering and
event-loop stack without helping the handheld image.

The integration boundary is therefore:

```text
Pegasus metadata and asset conventions
                 |
                 v
        Cheip Rust catalog adapter
                 |
                 v
        Cheip Slint Game Center
                 |
                 v
  Cheip Wayland-aware safe launcher
                 |
                 v
       User-installed emulator
```

References:

- [Pegasus Frontend](https://github.com/mmatyas/pegasus-frontend)
- [Pegasus metadata files](https://pegasus-frontend.org/docs/user-guide/meta-files/)
- [Pegasus metadata assets](https://pegasus-frontend.org/docs/user-guide/meta-assets/)
- [Pegasus theme overview](https://pegasus-frontend.org/docs/themes/overview/)

## Mapping to Cheip

| Pegasus concept | Cheip implementation | Status |
| --- | --- | --- |
| Collection | `CollectionEntry` with a platform short name, title, ROM roots, extensions, launcher and artwork | Planned |
| Game record | `GameEntry` with title, ROM path, platform, description and optional local assets | Current record has title, path and platform |
| `metadata.pegasus.txt` | Strict read-only import for collection, game, extension, directory, description and asset fields | Planned |
| Collection and game assets | Rust resolves local image paths and exposes Slint `image` properties | Image loading exists elsewhere in the Shell, Game Center assets are planned |
| Theme | Native Slint components for platform carousel, library, details and options | Platform carousel exists, library is still basic |
| Launch command | Controlled launcher registry with executable and static arguments, followed by the ROM path | Current GBA launch is argument-safe, but is not yet attached to the Wayland app lifecycle |
| Controls | Cheip key and gamepad routing using D-pad, A, B and Start semantics | Keyboard navigation exists, hardware gamepad mapping remains to be validated |

## Metadata compatibility

The first adapter should read these user-owned files beside a ROM library:

```text
~/Games/roms/gba/metadata.pegasus.txt
~/Games/roms/gba/media/<game-id>/boxFront.png
~/Games/roms/gba/media/<game-id>/logo.png
~/Games/roms/gba/media/<game-id>/screenshot.png
```

The adapter can also accept `metadata.txt` when it is placed beside the ROM
library. A missing metadata file keeps the current filename-based GBA scan as
the fallback, so the first boot remains useful with an empty library setup.

The compatible subset should cover collection and game records, platform
short names, ROM extensions, ROM directories, sort keys, descriptions and
local asset declarations. A Cheip-specific `x-cheip-launcher` field can bind a
collection to a known launcher entry. The Pegasus `launch` or `command` text
can remain informational and must not become an executable command. Unknown
fields can be ignored. The parser should keep the original metadata file
outside Cheip's state directory because the library remains owned by the user.

Asset lookup should follow this order:

1. An explicit local asset in the game record.
2. A collection-level default asset.
3. `media/<game-id>/` below the configured ROM root.
4. A text-only card when no image exists.

Paths must stay inside the configured ROM or asset root after canonicalization.
Metadata may describe several roots or files, but Cheip should only accept
roots explicitly registered for the collection. Absolute paths, URL sources,
regular-expression scrapers and third-party asset providers are ignored in
the first adapter. Cheip reads local files and does not scrape, download or
install artwork.
Video metadata may be stored early. Video playback should wait for a hardware
test because decoding adds memory and GPU load on the target phones.

## Safe launching

Pegasus metadata has a flexible launch string with placeholders. Cheip should
read the platform and launcher identity from metadata while keeping executable
selection in the Cheip launcher registry. The process must be constructed as
structured arguments:

```text
Command::new(configured_executable)
    .args(static_arguments)
    .arg(canonical_rom_path)
```

The adapter must reject shell operators, `sh -c`, command substitution and
free-form command lines. Existing `CHEIP_GBA_EMULATOR` and
`~/.config/cheip/game-center.conf` remain valid during the migration.

The current Game Center spawns an emulator directly. The next launcher step is
to add a small `ctl_wl` API that accepts an executable and argument vector,
sets the compositor's `WAYLAND_DISPLAY`, creates a process group, records the
process in the existing PID table and returns to Game Center after the process
exits. This keeps emulator windows in the same display path as other external
apps and gives Cheip a place to pause or close the emulator during standby.

## Screen flow

The handheld image keeps this startup contract:

```text
Cheip session
  -> CHEIP_HANDHELD=1
  -> Game Center platform carousel
  -> platform library
  -> game details
  -> emulator launch
  -> Game Center after exit
```

The focused platform should show its short name, full title, launcher state,
ROM count and local artwork. The library should use a cover-first carousel or
grid, with a details panel for description, developer, genre, rating and last
played data when the user has supplied those fields. Start opens options for
rescan, launcher settings and return to the phone shell.

The current GBA chooser is the first platform card in this flow. It already
boots directly on handheld images, discovers user-configured emulators and
uses a safe one-argument ROM launch.

## Implementation order

1. Add catalog domain types and parser tests using synthetic ROM names and
   synthetic image files.
2. Import the GBA metadata subset while preserving the filename scan fallback.
3. Add local cover, logo and screenshot loading to the Slint game card.
4. Move the emulator picker into a platform launcher state and add platform
   configuration for NES, SNES, GB, GBC, PS1 and other tested systems.
5. Add the Wayland-aware external launch API, process tracking and return
   behavior.
6. Add favorites, recent games and play counts in Cheip's data directory.
7. Evaluate video previews after a real-device memory and frame-rate test.

## Acceptance rules for AI changes

- Do not add Pegasus, Qt, QML, ROMs, BIOS files, emulator binaries or theme
  artwork to the repository or system image.
- Keep metadata and media read-only from Cheip's point of view.
- Keep launcher execution free from shell interpolation.
- Keep handheld boot behind `CHEIP_HANDHELD=1` or
  `CHEIP_BOOT_APP=game-center`.
- Preserve a visible empty or error state for missing metadata, artwork,
  launcher or Wayland support.
- Add parser tests and a headless screenshot for changes to catalog or UI
  behavior.

