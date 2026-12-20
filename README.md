# UnixWrap NextGen

Run Apple-silicon macOS on an x86-64 PC. UnixWrap NextGen is based on
**Stambha (Stela)**.

> [!WARNING]
> Experimental and slow. Expect it to fail on hardware nobody has tried. If it
> does, send your boot log (see [Logs](#logs)).

## What this build is

UnixWrap NextGen is **Stambha 0.6.7 (beta 1)** with UnixWrap's own startup
screens kept on top of it.

| Area | What it does |
|---|---|
| **OpenCanopy boot picker** | The startup menu is drawn in OpenCore's OpenCanopy look when a theme is on the USB (`install-theme.sh`, `canopy.cfg`); without a theme it keeps the plain list. See [Boot picker and verbose screen](#boot-picker-and-verbose-screen). |
| **macOS verbose boot screen** | Once an entry is chosen, the screen is Stela's own steps in white on black, then macOS's own `-v` console full screen. `verbose=0` in `canopy.cfg` turns it off. |
| **Stambha 0.6.7 core** | Everything else is 0.6.7: the memory planner that boots an 8 GB PC with integrated graphics, the larger and re-tuned integrated-GPU pool, macOS's own Wi-Fi, sound and Bluetooth, laptop support and the 0.6.x fixes. |

## Intel GPU support

| Generation | Examples | Driver |
|---|---|---|
| Gen 9 / 9.5 | Skylake HD 530, Kaby Lake HD 630, **Coffee Lake UHD 630**, Comet Lake UHD 630 | i915 |
| Gen 11 | Ice Lake Iris Plus | i915 |
| Gen 12 | Tiger Lake, Rocket Lake, Alder Lake, DG1, Arc A-series (DG2) | i915 |
| Gen 12.7x | Meteor Lake | i915 |
| Newer | Lunar Lake, Battlemage | xe |
| Gen 8 and older | HD 4000, Haswell, Broadwell and older | **not supported** (ANV does not open them) |

**For HD 4000, recommended using hao-runtime.**

**Tested:** Intel UHD Graphics 630 (Coffee Lake, desktop), by the
maintainer. Other Intel GPUs in the table use the same code path but have not
been tested here. The upstream experimental build also reports some Intel
iGPUs stopping at "Starting the GPU"; if yours does, send the log.

Pieces: `crates/stela-driver-gpu/{build/i915.rs, build/i915_tables.rs,
src/i915.rs, src/intel_stolen.rs, src/anv.rs}`, the Linux patch series in
`third_party/patches/linux`, and each driver's firmware part in `crates/stela-boot`. The
generated device tables are read from Linux's own `i915_pci.c` and
`pciids.h`, so they are Linux's, not a copy.

## Hardware requirements

| Part | Requirement |
|---|---|
| CPU | Intel or AMD x86-64-v2 or newer (Intel Nehalem, AMD Bulldozer). AVX2 and AVX-512 are used when present. |
| Memory | 8 GB or more. Built-in graphics borrow part of the RAM, so on an 8 GB PC with an integrated GPU expect to have little to spare (see [Memory](#memory)). |
| Firmware | 64-bit UEFI with Secure Boot off. |
| GPU | NVIDIA GTX 16 / RTX 20 to 50 series, or Intel graphics from Skylake on (experimental, above). AMD is experimental. |
| Disk | NVMe, or SATA in AHCI mode. 60 GB or more of unallocated space for macOS. |
| USB stick | 8 GB or more. |

The Ethernet, USB, Wi-Fi and input lists are Stambha's; see its README.

## Memory

The firmware's memory map, the MMIO hole below 4 GB, the memory reserved for
the integrated GPU (DVMT in the BIOS) and Stela's own files come out of the
installed RAM first. The check counts only what is left.

0.6.7 plans this itself: the guest keeps its 3 GiB floor where the host has it
and goes down to 2.75 GiB (`GUEST_LEAST`) on a host that would otherwise be
refused or would leave an integrated GPU starved; the engine heap beside an
integrated GPU and the GPU's share are one pool, and the share is capped at
6 GiB on large hosts. UnixWrap NextGen's own earlier `GUEST_MINIMUM` change did
the same job for 8 GB PCs and is replaced by it.

macOS pages more on 8 GB. You can also give memory back in the BIOS: set
"DVMT Pre-Allocated" (iGPU memory) to 32M or 64M and turn off unused onboard
devices.

## Boot picker and verbose screen

Both read `\EFI\stela\canopy.cfg` on the USB's EFI partition:

```text
root=\EFI\stela\Resources
theme=Acidanthera\GoldenGate
verbose=1
```

- **Picker.** `sh install-theme.sh <OpenCore Resources folder> [USB EFI mount] [theme]`
  copies an OpenCore theme (and its font) to the stick. Left and Right move
  along the OpenCanopy row; Up and Down, Enter, the entry keys and `W` (Wi-Fi
  page) work as before. With no theme installed the picker is the plain list.
- **Verbose.** `verbose=1` (default): Stela's steps until macOS prints, then
  macOS's console full screen. `verbose=stela`: Stela's steps always, with
  macOS's lines under the running step. `verbose=0`: Stambha's own screen.
  `verbose=all` (diagnostics builds): every log line goes to the screen.

## Build

You need [Rust](https://rustup.rs) (the toolchain pinned in
`rust-toolchain.toml`), git, Python 3.10 or newer, and LLVM 21 to 23 with
Clang, LLD and libclang.

```sh
git clone <this repository>
cd <this repository>
cargo xtask gpu fetch        # Linux, Mesa, LLVM and libdrm sources, with the patch series
cargo xtask boot build       # not --release: only this build includes the Intel and AMD ports
```

The Intel port is left out of `--release` builds by design. The first build
fetches and compiles Linux, Mesa and LLVM and takes a long time.

## Install and update

1. Put the built `BOOTX64.EFI` (x86-64 PCs) on the USB stick's EFI partition:
   `stambha create <disk> --efi <file>`, or `stambha update --efi <file>` on a
   stick that already has the macOS recovery on it.
2. Boot the PC from the stick.

`UnixWrap Automator` (a SwiftUI app for macOS) drives these commands. It
detects a macOS recovery already on the chosen stick or SSD and then replaces
only the EFI instead of erasing it.

## Logs

If it does not work, save the boot log from the stick on any computer:

```sh
sudo ./stambha log --output log.txt
```

The log keeps the start of each of the last eight boots. A useful report has
the log, the PC's CPU, RAM and GPU, and what you saw on screen.

## Legal

This contains no Apple software. You are responsible for following Apple's
software license agreement and terms of use.

Code is GPL-2.0-or-later, as in Stela; see [LICENSE](LICENSE) and
[NOTICE](NOTICE). Linux-derived code, including the Rust ports of Linux
drivers and the i915 driver this builds, is GPL-2.0-only, and a program that
contains it is distributed under GPL-2.0-only.

## Credits

- [Stela](https://github.com/tylertms/Stela) by tylertms: the translator, the
  Apple-silicon model and the boot program.
- [Stambha](https://github.com/garvitsurana271/stambha) by garvitsurana271:
  the 0.6.x line (this build is 0.6.7 beta 1) with the experimental Intel and
  AMD graphics, macOS Wi-Fi, sound and Bluetooth work.
- The boot picker follows OpenCorePkg's OpenCanopy (BSD-3-Clause, Download-Fritz
  and Acidanthera).
- The Linux kernel's i915 and xe drivers and Mesa's ANV, which are unchanged
  here.
