# broadcast-linux

NVIDIA Broadcast effects on Linux. It adds a virtual mic, speaker and camera that any app can use, and a settings window to control them. The effects run through Wine and start only when an app uses them.

![Settings window: mic and camera effects with the GPU load bar, then the system check](docs/demo.gif)

## Install

You need an [RTX graphics card](#requirements) and a recent Linux distribution. Run this as your normal user:

```sh
curl -fsSL https://github.com/kengzzzz/broadcast-linux/releases/latest/download/install.sh | bash
```

It picks the right package for your distribution, sets up the virtual camera and asks for `sudo` when needed. Run it again to upgrade. Your settings are kept. See what changed in the [changelog](CHANGELOG.md).

To install by hand instead, open your distribution:

<details>
<summary>Arch Linux</summary>

Install the prebuilt [`broadcast-linux-bin`](https://aur.archlinux.org/packages/broadcast-linux-bin) package from the AUR:

```sh
paru -S broadcast-linux-bin
```

For the virtual camera, also install `v4l2loopback-dkms` and your kernel's headers (`linux-headers` for the default kernel), unless your kernel already has the module.

</details>

<details>
<summary>Debian, Ubuntu and Linux Mint</summary>

Download the `.deb` from the [latest release](https://github.com/kengzzzz/broadcast-linux/releases/latest), then:

```sh
sudo apt install ./broadcast-linux_*_amd64.deb
```

Debian doesn't install kernel headers by default, and the camera module needs them to build. Install `linux-headers-amd64` too. Ubuntu usually has them already.

</details>

<details>
<summary>Fedora</summary>

Enable [RPM Fusion](https://rpmfusion.org/Configuration) first, so the virtual camera's module (`akmod-v4l2loopback`) installs with the package. Download the `.rpm` from the [latest release](https://github.com/kengzzzz/broadcast-linux/releases/latest), then:

```sh
sudo dnf install ./broadcast-linux-*.x86_64.rpm
```

</details>

<details>
<summary>Other distributions</summary>

Install what is listed under [Requirements](#requirements), download and unpack the [release tarball](https://github.com/kengzzzz/broadcast-linux/releases/latest), then run `./install.sh` inside it. It installs to `~/.local`.

</details>

## Use it

1. Open **broadcast-linux** from your app menu.
2. On **Settings**, click **Download and install** and accept NVIDIA's licence. The download is about 2.2 to 2.4 GB, depending on your GPU.
3. On the same page, click **Start** under **Service**.
4. Pick your devices and effects, then click **Apply**. If the virtual camera isn't ready, the **Video** page shows what is missing and how to fix it.
5. In your call or recording app, select **NVIDIA Broadcast Mic** and **Broadcast Camera**.

Mic noise removal is on from the start. The other effects and the speaker are off until you turn them on. The [configuration guide](docs/configuration.md) explains every page.

## What it does

- **Microphone**: noise removal, room echo removal, and Studio Voice with mic profiles.
- **Speaker**: noise and room echo removal for the people you listen to. Select **NVIDIA Broadcast Speaker** as the output in your call app.
- **Camera**: blur, replace or remove your background, video noise removal, Studio Light, Eye Contact and Auto Frame.
- **Smoother and sharper video**: RTX Video Super Resolution and Frame Generation.
- **Files**: the same effects on your video and audio files.

## Requirements

- GeForce RTX 2060, Quadro RTX 3000, TITAN RTX or newer
- NVIDIA proprietary driver [575.51.02 or newer](https://github.com/doitsujin/dxvk/wiki/Driver-support)
- Arch Linux, Fedora, Debian 13+, Ubuntu 26.04+ or Linux Mint based on it. Other x86_64 distributions work with the tarball
- 8 GB of RAM, 8 GB of free disk space, and internet access during setup

<details>
<summary>Effects that need a newer card</summary>

| Effect | Needs |
|---|---|
| Studio Voice, Studio Light | GeForce RTX 3060 desktop GPU or higher |
| RTX Video Super Resolution | RTX 30 series or newer |
| RTX Video Frame Generation | RTX 40 series or newer |

These are [NVIDIA's published requirements](https://www.nvidia.com/en-us/geforce/broadcasting/broadcast-app/faq/). NVIDIA also recommends an Intel Core i5-8600, an AMD Ryzen 5 2600 or a newer CPU.

</details>

<details>
<summary>Tested cards</summary>

Tested on an RTX 50 card. NVIDIA's installers for RTX 20 to 50 differ only in their AI model files and DLL signatures, so RTX 20, 30 and 40 cards should work too.

Mic noise removal has also been [confirmed working on a GeForce GTX 1650 laptop](https://github.com/kengzzzz/broadcast-linux/issues/1#issuecomment-6204687420), below NVIDIA's requirements. Its camera effects weren't tried. Reports are welcome in [issue #1](https://github.com/kengzzzz/broadcast-linux/issues/1).

</details>

<details>
<summary>Software it uses</summary>

The install command and the packages take care of most of this. With the tarball, install it yourself.

- systemd and glibc 2.35 or newer
- Wine 10 or newer
- PipeWire with WirePlumber, plus `pipewire-pulse` for apps that use PulseAudio
- Wayland or X11 desktop session with OpenGL
- For the virtual camera: v4l2loopback 0.12.6 or newer and your user in the `video` group
- Optional: `ffmpeg` (`ffmpeg-free` on Fedora) for the Files page
- Optional: `rtkit` avoids short mic and speaker gaps while the CPU is fully busy. Most desktops already have it. If you install it, log out and back in

</details>

## Privacy and downloads

- broadcast-linux itself goes online only when you click **Download and install** or **Update**. It has no telemetry and no auto-updater.
- NVIDIA's files come from NVIDIA and are not part of this project. DXVK comes from GitHub. Every download is checked against a pinned checksum.
- [GitHub Actions](.github/workflows/build.yml) builds every release from tagged source.

<details>
<summary>If something goes wrong</summary>

1. Open **Settings** and look at **System check**. It says what is wrong and how to fix it.
2. Click **Restart** under **Service**.
3. If it still doesn't work, [open an issue](https://github.com/kengzzzz/broadcast-linux/issues/new) and add the text under **Service log** on the same page.

</details>

<details>
<summary>Build from source</summary>

With Docker installed:

```sh
git submodule update --init
docker build --output type=local,dest=dist .
```

The release tarball is then in `dist/`. The [building guide](docs/building.md) also covers local builds and packages.

</details>

## More to read

- [Configuration](docs/configuration.md): devices, effects, files and the config file
- [Architecture](docs/architecture.md): how the service, Wine workers and pipelines fit together
- [Benchmark](docs/benchmark.md): delay, CPU and GPU power, compared with NVIDIA Broadcast on Windows

## Feedback

Bug reports and feature requests are welcome. [Open an issue](https://github.com/kengzzzz/broadcast-linux/issues/new).

## Licence and credits

broadcast-linux is under the [MIT licence](LICENSE). It is not made or endorsed by NVIDIA, and NVIDIA's files stay under NVIDIA's licence.

It includes a patched [nvcuda](https://github.com/SveSop/nvcuda) relay (LGPL-2.1-or-later), libjpeg-turbo ([IJG and BSD-3-Clause](packaging/LICENSE.libjpeg-turbo)) and [fonts under their own licences](packaging/LICENSE.fonts).
