# Game Mode Test Plan

## Desktop tests

- The Game Center opens with no ROM directory.
- Unsupported file extensions are ignored.
- ROM filenames become stable display titles.
- Paths containing spaces are passed correctly.
- A configured emulator command is launched with one ROM argument.
- A failed launch produces an error message and leaves the Shell usable.
- Escape returns from the game process or opens the game menu.
- The page renders in portrait and landscape screenshot builds.

## Hardware smoke test

For a device with a supported port:

1. The device boots to Cheip OS.
2. The GPU render node exists.
3. Mesa creates an OpenGL ES context.
4. The emulator starts a known test ROM.
5. Controls work for D-pad, A, B, Start, and Select.
6. Audio and video remain synchronized for five minutes.
7. The exit action returns to Cheip Shell.
8. The device does not overheat or lose the display during the test.

## Reporting

Every hardware result must name the device codename, Cheip OS version,
emulator version, renderer, ROM used for testing, and any known limitations.
