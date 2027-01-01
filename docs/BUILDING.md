# Building SoulFu

Clone the repository; the data tools (`ssc`, `sdp`, `slc`) are part of it, so no submodules are needed for the desktop build:
```sh
git clone <repolink> soulfu
```
In a clone from before the tools were merged in, where `ssc`, `sdp` and `slc` were submodules, run `git submodule deinit -f ssc sdp slc` before pulling.

You need a C compiler, CMake 3.25 or newer, Ninja, pkg-config, and the development files of SDL2, libogg, libvorbis, libjpeg and OpenGL. Then:
```sh
cmake --preset release
cmake --build --preset release
./build/release/soulfu
```
This builds the data tools (`ssc`, `sdp`, `slc`), compiles the scripts, packs `build/release/datafile.sdf` and builds the game. The game looks for `datafile.sdf` in the current directory, next to the executable, in `../share/soulfu` relative to it, and at its install path.

| Preset | What it builds |
| --- | --- |
| `release` | optimised build with the system libraries |
| `dev` | debug build with the in-game development tools (hold C in game) and the extra tools `s3mc` and `sbca` |
| `asan` | debug build with AddressSanitizer and UndefinedBehaviorSanitizer |
| `linux-i386` | 32-bit x86 Linux on a 64-bit machine (needs the i386 libraries) |
| `windows-x64`, `windows-x86` | Windows cross build with MinGW-w64; downloads and builds SDL2, libogg, libvorbis and libjpeg-turbo itself |

`cmake --list-presets` lists them. Without presets, the usual `cmake -B build && cmake --build build` works too. The options are `SOULFU_DEVTOOL`, `SOULFU_SANITIZE`, `SOULFU_EXTRA_TOOLS`, `SOULFU_DEPS` (`SYSTEM` or `BUNDLED`), `SOULFU_VERSION` and `SOULFU_BUILD_GAME` (`OFF` builds only the data tools and `datafile.sdf`; the Android build uses it).

The game keeps its settings and saves in `~/.soulfu` (`%USERPROFILE%\.soulfu` on Windows). Set `SOULFU_HOME` to keep them somewhere else, for example next to a portable copy of the game.

## Packages
```sh
cd build/release && cpack                  # Linux: .deb and .tar.gz in packages/
cd build/windows-x64 && cpack              # Windows: NSIS installer (needs makensis) and .zip
```
For a Debian package that installs the game in `/usr/games`, configure with `-DCMAKE_INSTALL_BINDIR=games`. `cmake --install build/release --prefix /usr` installs the game directly.

## Examples

<details>
<summary>Debian / Ubuntu</summary>

```sh
sudo apt install build-essential cmake ninja-build pkg-config \
    libsdl2-dev libogg-dev libvorbis-dev libjpeg-dev libgl-dev
cmake --preset release
cmake --build --preset release
```
</details>

<details>
<summary>Arch Linux</summary>

There is a package in AUR: [soulfu-git](https://aur.archlinux.org/packages/soulfu-git). To build by hand:
```sh
sudo pacman -S base-devel cmake ninja sdl2-compat libogg libvorbis libjpeg-turbo libglvnd
cmake --preset release
cmake --build --preset release
```
</details>

<details>
<summary>Fedora</summary>

```sh
sudo dnf install gcc cmake ninja-build pkgconf-pkg-config \
    SDL2-devel libogg-devel libvorbis-devel libjpeg-turbo-devel mesa-libGL-devel
cmake --preset release
cmake --build --preset release
```
</details>

<details>
<summary>Windows (cross-compiling from Linux)</summary>

Install MinGW-w64 (Debian/Ubuntu: `mingw-w64`) and, for the installer, NSIS (`nsis`). The first configure downloads pinned, checksum-verified releases of SDL2, libogg, libvorbis and libjpeg-turbo and builds them, which takes a few minutes.
```sh
cmake --preset windows-x64
cmake --build --preset windows-x64
cd build/windows-x64 && cpack
```
The game needs only `SDL2.dll` next to `soulfu.exe`; the other libraries are linked in.
</details>

<details>
<summary>Windows with MSYS2</summary>

In a MinGW 64-bit shell:
```sh
pacman -S git mingw-w64-x86_64-gcc mingw-w64-x86_64-cmake mingw-w64-x86_64-ninja \
    mingw-w64-x86_64-pkgconf mingw-w64-x86_64-SDL2 mingw-w64-x86_64-libogg \
    mingw-w64-x86_64-libvorbis mingw-w64-x86_64-libjpeg-turbo
cmake --preset release
cmake --build --preset release
```
Clone the repository inside MSYS2, so script files keep Unix line endings. Copy `SDL2.dll` from `/mingw64/bin` next to the game to run it outside MSYS2.
</details>

<details>
<summary>Android</summary>

Check out the SDL2 submodule (`git submodule update --init android/app/src/main/cpp/SDL2`) and build with Gradle; it builds `datafile.sdf` with CMake first, so `cmake` and a host C compiler are needed too:
```sh
cd android
./gradlew assembleDebug
```
Set `ANDROID_NDK_HOME` to build with a particular NDK; otherwise the Gradle plugin's default NDK is used. The version name (like `2026.12.28+258.gb873bf8`) has the date, the number and the ID of the last commit; the version code is the number of commits.

The app copies `datafile.sdf` out of the APK on the first start and after every update. The config and saves are in the app's internal storage (`files/.soulfu`), which Android backs up.
</details>

<details>
<summary>Nix / NixOS</summary>

The flake provides a development shell with everything needed (`experimental-features = nix-command flakes` in `nix.conf`):
```sh
nix develop
cmake --preset release
cmake --build --preset release
./build/release/soulfu
```
</details>

## Development tools
Build with the `dev` preset (or `-DSOULFU_DEVTOOL=ON`) to enable development tools inside the game. Hold down the C key to make a relevant button appear.

## Running the tests
After building, run `ctest --preset release`. The script compiler, data tool and headless game smoke tests are described in [tests/README.md](../tests/README.md). The smoke tests need `xvfb-run` (package `xvfb` on Debian/Ubuntu).

## Automatic builds
Every push to `master` and every pull request targeting `master` is built and tested by the [Checks workflow](../.github/workflows/check.yml): Linux release and sanitizer builds with the tests. Their smoke test logs and screenshots can be downloaded from the run's page for 14 days.

The [Release workflow](../.github/workflows/release.yml) is started manually from the Actions tab. It builds the Linux packages for amd64, arm64 and i386, the Windows installers and zips for x64 and x86, and the Android debug APK without running tests, then replaces the [latest](https://github.com/soulfu-dev/soulfu/releases/tag/latest) release with them.
