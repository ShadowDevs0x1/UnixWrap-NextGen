# UnixWrap NextGen

Run Apple-silicon macOS on an x86-64 PC, with Intel integrated graphics. UnixWrap NextGen is based on
**Stambha 0.6.1 "AMD & Intel GPU experimental"**, itself a fork of
[Stela](https://github.com/tylertms/Stela). It keeps the experimental build's
Intel graphics port and adds a lower RAM minimum so 8 GB PCs with an
integrated GPU can boot.

> [!WARNING]
> Experimental and slow. Expect it to fail on hardware nobody has tried. If it
> does, send your boot log (see [Logs](#logs)).

## What UnixWrap NextGen adds

| Area | What it does |
|---|---|
| **Intel graphics (i915)** | Linux's `i915` driver, built unchanged, drives Intel integrated and Arc GPUs from Skylake on (graphics IP 9 to 12.71). `xe` binds what i915 does not hold. |
| **Lower RAM minimum** | An 8 GB PC with an integrated GPU has about 6.5 GiB free after the firmware and the GPU take their share. The guest minimum is now 2.75 GiB (`GUEST_MINIMUM`), used only when the normal 3 GiB floor does not fit. See [Memory](#memory). |

## Intel GPU support

| Generation | Examples | Driver |
|---|---|---|
| Gen 9 / 9.5 | Skylake HD 530, Kaby Lake HD 630, **Coffee Lake UHD 630**, Comet Lake UHD 630 | i915 |
| Gen 11 | Ice Lake Iris Plus | i915 |
| Gen 12 | Tiger Lake, Rocket Lake, Alder Lake, DG1, Arc A-series (DG2) | i915 |
| Gen 12.7x | Meteor Lake | i915 |
| Newer | Lunar Lake, Battlemage | xe |
| Gen 8 and older | HD 4000, Haswell, Broadwell and older | **not supported** (ANV does not open them) |

**Tested:** Intel UHD Graphics 630 (Coffee Lake, desktop), by the
maintainer. Other Intel GPUs in the table use the same code path but have not
been tested here. The upstream experimental build also reports some Intel
iGPUs stopping at "Starting the GPU"; if yours does, send the log.

Pieces: `crates/stela-driver-gpu/{build/i915.rs, build/i915_tables.rs,
src/i915.rs, src/intel_stolen.rs, src/anv.rs}`, the Linux patch series in
`third_party/patches/linux` (237 patches, written against Linux v7.2.11 and
v7.2.12), and each driver's firmware part in `crates/stela-boot`. The
generated device tables are read from Linux's own `i915_pci.c` and
`pciids.h`, so they are Linux's, not a copy.

## Hardware requirements

| Part | Requirement |
|---|---|
| CPU | Intel or AMD x86-64-v2 (Intel Nehalem, AMD Bulldozer or newer). |
| Memory | 8 GB. With an integrated GPU, about 6.25 to 6.7 GiB must be free (depends on core count). |
| Firmware | 64-bit UEFI with Secure Boot off. |
| GPU | NVIDIA GTX 16 / RTX 20 to 50 series, or Intel graphics from Skylake on (experimental, above). |
| Disk | NVMe, or SATA in AHCI mode. 60 GB or more for macOS. |
| USB stick | 8 GB for the Online installer, 32 GB for the Offline installer. |

The Ethernet, USB and input lists are unchanged from Stela; see its README.

## Memory

The firmware's memory map, the MMIO hole below 4 GB, the memory reserved for
the integrated GPU (DVMT in the BIOS) and Stela's own files come out of the
installed RAM first. The check counts only what is left.

On an 8 GB PC with an integrated GPU that is about 6.5 GiB. The least free RAM
that boots, found by running the real sizing code:

| Cores | Least free | Stock Stela | UnixWrap NextGen |
|---|---|---|---|
| 4 | 6.25 GiB | boots | boots |
| 6 | 6.56 GiB | refused | boots |
| 8 | 6.69 GiB | refused | boots |

macOS pages more on 8 GB. You can also give memory back in the BIOS: set
"DVMT Pre-Allocated" (iGPU memory) to 32M or 64M and turn off unused onboard
devices.

## Build

You need [Rust](https://rustup.rs) (the toolchain pinned in
`rust-toolchain.toml`), git, Python 3.10 or newer, and LLVM 21, 22 or 23 with
Clang, LLD and libclang.

```sh
git clone <this repository>
cd <this repository>
cargo xtask gpu fetch        # Linux, Mesa, LLVM and libdrm sources, with the patch series
cargo xtask boot build       # not --release: only this build includes the Intel and AMD ports
```

The Intel port is left out of `--release` builds by design. The first build
fetches and compiles Linux, Mesa and LLVM and takes a long time.

To apply the RAM change to another copy of the source:

```sh
git apply lower-ram-floor.patch
```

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
- Stambha by garvitsurana271: the 0.6.x line and the experimental Intel and
  AMD graphics work UnixWrap NextGen is built from.
- The Linux kernel's i915 and xe drivers and Mesa's ANV, which are unchanged
  here.
