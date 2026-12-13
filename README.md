<h1 align="center">Etc Eos Family - Lighting Console Control Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3178c6?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Etc Eos Family - lighting console software, cue stacks, moving light palettes, show file management</i></p>

<p align="center"><img src="./assets/cover.png" alt="Etc Eos Family on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Install Now</h2>

<p align="center">
  <a href="https://b4gusw2000.github.io/etc-eos-family/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Etc Eos Family

Etc Eos Family is the Windows desktop software for ETC's Eos line of lighting control consoles. It provides cue stack programming, moving light palette management, and show file handling for theatre and live event lighting programmers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 20 GB free space | 50 GB SSD |
| Network | Wired Ethernet for console sync | Gigabit Ethernet, isolated lighting network |

## Recipes

### Recipe 1: Record a cue stack from live channel levels

Capture the current stage look into a new cue on the main cue list.

1. Set channel levels on the keypad or with the encoders, then press **Record**.
2. Type the cue number (for example `Cue 5`) and press **Enter**.
3. Choose **Record Only** or **Record All** in the dialog if prompted.
4. Press **Go** to verify the cue plays back the captured state.

**Gotcha:** Recording with tracked values carries forward levels from earlier cues; use **Record All** if you want a clean snapshot.

### Recipe 2: Build a moving light palette for a fixture group
​
Store a reusable focus, color, or beam position that applies across cues.

1. Select the fixtures with `Group` and the group number.
2. Set pan, tilt, color, or gobo attributes using the encoders.
3. Press **Record** then select **Palette** and the palette type (Focus, Color, Beam).
4. Enter a palette number and press **Enter** to store it.

**Gotcha:** Palettes store by fixture type, so a palette recorded for one moving light model will not map cleanly onto a different model in the same group.

### Recipe 3: Open and merge a show file from another console

Bring in cue data or palettes from a colleague's show without overwriting your own.

1. From the **File** menu choose **Merge** and select the source show file.
2. In the merge dialog pick the cue list or palette ranges to import.
3. Review the conflict list for duplicate cue numbers and choose keep or replace per item.
4. Confirm the merge and save the combined show under a new name.

**Gotcha:** Merging palettes with the same number overwrites references in your existing cues, so back up the current file before confirming.

### Recipe 4: Create a cue list with follow and wait times

Chain cues automatically using timing so the operator does not press Go.

1. Open the cue list and press **Record** with the next cue number.
2. In the cue attributes, set the **Follow** time to trigger the next cue after the fade.
3. Set **Wait** time where you need a delay before the cue begins.
4. Press **Enter** to store and play the list with **Go** on the first cue only.

**Gotcha:** A follow time of zero chains instantly and can cascade an entire list if the last cue also has zero follow.

### Recipe 5: Patch a new fixture onto the console

Add a moving light or dimmer to the rig and assign it to a channel.

1. Open **Patch** from the main menu and select the target universe.
2. Enter the DMX address, then choose the fixture type from the manufacturer library.
3. Assign the channel number and label for the new fixture.
4. Confirm the patch and verify the fixture responds with a test level.

**Gotcha:** Changing a fixture's address after patching requires updating any groups and palettes that reference the old channel.

### Recipe 6: Export a show file for backup or transfer

Save the current show so it can be restored or loaded on another desk.

1. From the **File** menu choose **Save As** and pick a destination on the local drive or USB.
2. Name the file with a version or date to distinguish it from the working copy.
3. Choose the export format supported by the target console version.
4. Confirm the save and verify the file appears in the file browser.
​
**Gotcha:** Show files saved on a newer software version may not open on an older console, so match versions before transferring.

## FAQ

### How do I sync two consoles running the same show?

Connect both machines to the same isolated network and enable the sync or client mode in the network settings, then track one console as master and the other as backup.
​
### Can I run the software without a physical console attached?

Yes, the software operates in offline or single-console mode, which lets you program cues and palettes on a laptop before connecting to a desk.

### What file format does a saved show use?

Shows are saved with a console-specific show file extension, and the merge and export dialogs list compatible formats for other versions.

### How do I undo a mistake during programming?

Press **Undo** on the command line to reverse the last recorded command, and repeat it to step back through the command history.

## Notes

Etc Eos Family is a product of ETC (Electronic Theatre Controls). Windows, DirectX, and related marks belong to Microsoft. Fixture libraries and console features vary by software version and licensed hardware.

<!-- m:99acd9c9b3 -->

