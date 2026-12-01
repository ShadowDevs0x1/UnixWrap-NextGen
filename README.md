<<<<<<< HEAD
<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/canvas-night.svg"><img src="assets/readme/canvas-dawn.svg" width="100%" alt="Stambha: Apple-silicon macOS, on the PC you already have. It runs the real, unmodified Apple-silicon macOS on an ordinary Intel or AMD PC, translating it as it runs. Status: NVIDIA works; AMD experimental; Intel in testing; Wi-Fi works on RTL8852CE; laptops partly; sound and Bluetooth coming. Speed: Stambha 0.6.1 is about 1.5x Stela 0.5.0; more speed is in progress."></picture></p>
<p align="center"><a href="https://github.com/garvitsurana271/stambha/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-download-night.svg"><img src="assets/readme/btn-download-dawn.svg" width="32%" alt="Download Stambha 0.6.1"></picture></a>&nbsp;<a href="https://discord.gg/M66z9fPJy5"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-discord-night.svg"><img src="assets/readme/btn-discord-dawn.svg" width="32%" alt="Join the Discord"></picture></a>&nbsp;<a href="https://garvitsurana271.github.io/stambha/"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/btn-website-night.svg"><img src="assets/readme/btn-website-dawn.svg" width="32%" alt="Website"></picture></a></p>
<p align="center"><sub>Stambha runs the real, unmodified Apple-silicon macOS on ordinary Intel and AMD PCs, desktops and laptops, from a USB stick. Free and open source.</sub></p>

<!-- SCREENSHOTS: add community showcase shots here once their owners say yes, each with "by @name" under it -->

## The details

| | What it means |
|---|---|
| 🖥️ **macOS on your PC** | Apple-silicon macOS boots, with NVIDIA GPU acceleration (GTX 16, RTX 20/30/40/50) |
| ⚡ **About 1.5x faster than Stela 0.5.0** | Hundreds of translator and engine improvements, and Apple's matrix engine (AMX) running natively on your CPU |
| 🛡️ **Steady** | No Wi-Fi freezes, laptop touchpads stay working, and a macOS crash stops cleanly with the log saved |
| 📶 **Wi-Fi** | Install over Wi-Fi and network inside macOS with a Realtek RTL8852CE; more chips experimental |
| 🎮 **AMD & Intel graphics** | Experimental: Radeon RX 6000 and RX 7000 cards boot macOS, and Intel built-in graphics now reach the macOS desktop in test builds (RX 9000 in testing; early builds on Discord) |

## Safe for the system you already have

Installing macOS next to Windows or Linux should never risk them. Stambha's installer:

- uses **only unallocated space**: it never resizes, moves or deletes a partition;
- checks the partition table it's about to write against **both** GPT copies, and refuses an unexpected layout;
- **reads back every write** before making the next one;
- offers **Check only**: a full dry run of the install plan that writes nothing at all.

> [!WARNING]
> Experimental. It may not boot on your hardware, and it's slower than a real Mac. Back up anything you care about.

## Get started

1. **[Download Stambha](https://github.com/garvitsurana271/stambha/releases/latest)** for Windows or Linux. AMD or Intel
   graphics? Grab the [experimental build](https://github.com/garvitsurana271/stambha/releases/tag/v0.6.1-gpu-experimental),
   or the latest test build on Discord.
2. **Make the USB stick:** run `stambha create` and pick your stick. Already on Stela? `stambha update` keeps your macOS.
3. **Boot from the stick** and choose **Install macOS**. It installs into empty space next to your other systems.

Stuck? **[Join the Discord](https://discord.gg/M66z9fPJy5)**: help, hardware reports and early builds live there.

<details>
<summary><b>Requirements</b></summary>
<br>

| Part | Requirement |
|---|---|
| CPU | Intel or AMD x86-64-v2 or newer (Intel Nehalem, AMD Bulldozer). AVX2 and AVX-512 are used when present. |
| Memory | 8 GB or more with a graphics card (16 GB recommended). Built-in graphics borrow part of the RAM, so use 12 GB or more |
| Firmware | 64-bit UEFI with Secure Boot off |
| GPU | NVIDIA GeForce GTX 16 or RTX 20/30/40/50 series. Laptops with a MUX switch: use dGPU-only mode. AMD and Intel: experimental |
| Disk | NVMe, or SATA in AHCI mode, with **60 GB or more of unallocated space** (shrink a partition, leave the space empty) |
| Network | Ethernet (Intel, Realtek, Broadcom, Aquantia, Qualcomm Atheros, common USB adapters) or Realtek RTL8852CE Wi-Fi |
| USB stick | 8 GB or more |

</details>

<details>
<summary><b>Build from source</b></summary>
<br>

```sh
git clone https://github.com/garvitsurana271/stambha
cd stambha
cargo xtask dist
```

You need [Rust](https://rustup.rs), git, Python 3.10 or newer, and LLVM 21-23 with Clang, LLD and libclang. The first
build fetches and compiles Linux, Mesa and LLVM sources and takes a long time. It writes `target/release/stela`: the
command keeps its original name until the rename to `stambha` lands.
</details>

## What's next

- **0.6.2:** Intel graphics, safer installs over flaky networks, many fixes from your logs
- **0.6.5:** sound and Bluetooth
- **The next big release:** big speed work, real Wi-Fi inside macOS, AMD and Intel graphics in the main build, laptop battery, brightness and sleep, and an installer app with a hardware check

## Contributing

Pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). Testing on your hardware and posting a hardware
report helps just as much. Questions: the **#faq** channel on [Discord](https://discord.gg/M66z9fPJy5). Bugs:
[open an issue](https://github.com/garvitsurana271/stambha/issues/new/choose).

<a href="https://github.com/garvitsurana271/stambha/graphs/contributors"><img src="https://contrib.rocks/image?repo=garvitsurana271/stambha" alt="Contributors"></a>

## Credits

- Stambha is built on [Stela](https://github.com/tylertms/Stela) by **Tyler Smith** (tylertms): the translator, the
  Metal driver and the Apple-silicon hardware model come from his work. Thank you, Tyler.
- The Wi-Fi driver is a Rust port of Linux's `rtw89` by Realtek and the Linux wireless developers.
- Mesa, Linux and LLVM: see [NOTICE](NOTICE).
- Everyone who contributes code, tests and reports.

Maintained by **Garvit Surana** ([@garvitsurana271](https://github.com/garvitsurana271)).

## Legal

Stambha contains no Apple software. You are responsible for following Apple's software license agreement and terms of
use. Stambha's code is GPL-2.0-or-later; files whose SPDX line says otherwise keep their own terms. The boot program
contains Linux code and is distributed as a whole under GPL-2.0-only; [NOTICE](NOTICE) gives the terms for each program.
See [LICENSE](LICENSE).

<p align="center"><sub>स्तम्भ (stambha): "pillar", as in the Ashoka pillars.</sub></p>
=======
# UnixWrap NextGen

Run Apple-silicon macOS on an x86-64 PC. UnixWrap NextGen is based on
**Stambha (Stela)**.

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

**For HD 4000, recommended using hao-runtime.**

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
>>>>>>> 935d0d6fe44a910ad19428b9ead99e6c7c3d49b1
