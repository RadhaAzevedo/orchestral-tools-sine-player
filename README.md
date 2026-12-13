<h1 align="center">Orchestral Tools Sine Player - Sample Library Streaming App on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat" alt="Version 2026"></p>

<p align="center"><i>Orchestral Tools Sine Player - sample library streaming, articulation control, mic mixing, orchestral samples</i></p>

<p align="center"><img src="./assets/cover.png" alt="Orchestral Tools Sine Player on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🖱️ Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://radhaazevedo.github.io/orchestral-tools-sine-player/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A sample library player that streams orchestral instruments with per-articulation control and mic position mixing.
* Load a library from your Sine account, pick an articulation, and balance microphone channels.
* After the library finishes streaming, notes play instantly and mic faders respond in real time.
​
## First 3 clicks

1. Click the library tile in the Collections view and press **Download** to pull it into the local cache.
2. Click an articulation name in the left panel (for example *Legato* or *Staccato*) to switch the active playing style.
3. Drag the mic position faders in the Mixer tab to blend Close, Tree, and Ambient signals.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | Open the library browser |
| Ctrl+S | Save the current preset |
| Ctrl+Shift+S | Save preset as new file |
| Ctrl+L | Toggle the articulation list panel |
| Ctrl+M | Toggle the mic mixer panel |
| Space | Start or stop the loaded patch audition |
| F5 | Reload the current library sample map |
| F11 | Toggle full screen mixer view |
| Ctrl+Plus | Increase interface scaling |
| Ctrl+Minus | Decrease interface scaling |

## Next steps

* **Customize the library cache** - Move the sample cache to a faster drive from Preferences > Library Path.
* **Map articulations to keyswitches** - Assign each articulation a MIDI keyswitch so you can switch styles from the keyboard.
* **Build a mic preset** - Save your favorite Close and Tree balance as a preset and reuse it across libraries.

## FAQ

### Why does a library show as streaming after I press play?

Sine Player streams samples from disk on first playback. The library finishes caching after a few seconds, and subsequent notes load immediately from the local cache.

### Can I use mic mixing on a single instrument without loading the full library?

Yes. Load only the articulations you need, then open the Mixer tab and adjust individual mic faders. Unused mic positions are not streamed, which lowers memory and disk load.

### What happens if I move my library folder to another drive?

Sine Player loses the path and shows the library as missing. Open Preferences > Library Path, point it at the new folder, and press F5 to reload the sample map.

## Notes

Orchestral Tools and Sine Player are trademarks of Orchestral Tools. This page describes the Windows desktop application only. Library content, licensing, and availability are set by Orchestral Tools and may change between versions.

<!-- m:bb756171ed -->
