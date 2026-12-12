# UI Playground: evidence

Screenshots of `crates/ui-playground`, taken from the running application with simulated data.

| File | What it shows |
| --- | --- |
| 01-desktop-normal-combat.png | 1440x900, Knight in combat, Elin supporting, Corin offline |
| 02-desktop-item-inspector.png | Item selected on the map, inspector with its action |
| 03-desktop-critical-hp.png | Critical HP scenario with the HP critical badge |
| 04-desktop-map-change-stale.png | After the scripted map change; the old selection reports it is no longer on the map |
| 05-desktop-sessions-hidden.png | Session list collapsed |
| 06-laptop-1280x800.png | 13-inch laptop size |
| 07-small-window-900x600.png | Reduced window size, header wraps |

Limitations of these captures: software rendering (llvmpipe) under Xvfb on Linux, not macOS
hardware. The layout is the same code path, but fonts and rendering may differ on macOS.
