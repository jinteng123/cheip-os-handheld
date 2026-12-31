# Game Input

## Desktop development mapping

The first desktop build uses the keyboard so it can be developed without a
connected phone or handheld controller.

```text
Arrow keys   D-pad
Z            A
X            B
A            X
S            Y
Q            L
W            R
Enter        Start
Space        Select
Escape       Leave game or open the game menu
```

The mapping must be isolated from the Game Center UI so a future evdev or SDL
controller backend can replace it without changing game catalog code.

## Hardware input direction

On Linux handheld hardware, prefer a standard evdev or SDL-compatible input
path. Device-specific button codes belong in the device port or a mapping
profile, not in shared emulator logic.

The system must support a clear exit action. A game must not trap the user in a
full-screen process with no way back to Cheip Shell.
