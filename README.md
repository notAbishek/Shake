# Shake

Shake is a Windows x64 compatibility layer that runs an Xbox Series title from a copy you supply. It is built from three related GPL projects:

- **[VODKA](https://github.com/skuza-oss/vodka)** is the base: its renderer, memory handling, launcher and speed.
- **[MiniXS](https://github.com/Androtim/MiniXS)** gave its lighting precision, shader fixes and the DLSS model for the Performance modes.
- **[LarpCity (`larp`)](https://github.com/larpcity/larp)** gave its input reliability, forgiving settings files, crash fixes and the faster paths for Intel CPUs.

**This repository contains no game files, game code, game assets, saves, caches or proprietary SDK binaries.** Supply your own copy of the title. The project is independent of the game's developer and publisher.

What changed in each version is in [CHANGELOG.md](CHANGELOG.md).

## What Shake changes

Against VODKA 0.7.0, its base (Shake 0.1.0 was built on VODKA 0.6.3):

| Area | Change | Checked how |
| --- | --- | --- |
| Lighting, shadows, reflections, fog | 80 replacement shaders compute exactly again (95,922 `precise` marks VODKA had stripped for speed). **Lighting precision** switches between `exact` and `fast` | Compiled output: no driver-relaxed arithmetic left in the exact set; 72 of the 80 fast shaders are byte for byte VODKA's, the other 8 carry the fixes below |
| Ground decals | No more black squares at render widths that are not a multiple of 128 (ultrawide) | Ported from MiniXS; not yet compared in game |
| Water and volumetric fog | One bad pixel no longer spoils its whole tile | As above |
| Water edges | No more red or bright lines where a wall, a post or a fence stands in front of water (cards with less than 10 GB) | The game's memory reuse rebuilt in a GPU test: 518,400 wrong pixels before, 0 after. Gone in play on an RTX 4060 Laptop (8 GB) |
| Sun shadows | The three programs that shade sunlight are written anew: 2.6, 3.0 and 5.8 times as fast with the same picture | A test scene at 1080p on an RTX 4060 Laptop: 3.9 to 1.5 ms, 5.7 to 1.9 ms and 8.0 to 1.4 ms. In 40 random scenes together 0.002 % of the pixels or fewer differ from the game's own program. In play at native 1080p two of them went from 2.7 to 0.8 ms and 2.0 to 0.6 ms a frame |
| Far shadows | Far leaves and ground in sunlight are no longer taken for shadow at medium and low shadow quality (the Series S profile uses medium) on NVIDIA cards | The game's program for the coarse shadow levels, run on an RTX 4060 Laptop: 98 % of the texels of level 4 wrong at medium quality, 0 with the new program at all four qualities. In play on that laptop the dark far leaves are gone; once they came back for a while in daytime |
| Shader constants | A shader that reads constants at a fixed place in a table gets them as a root view instead of a lookup through lists (LarpCity #3458) | All 25,692 programs of the game's list translate and pass the validator as before. Three heavy programs as the translator makes them (the sun shadow ones, before Shake replaced them) ran 5 to 7 % faster with the same picture on an RTX 4060 Laptop; not yet timed in play. A GPU test checks what the views read |
| DLSS | Model K for Native, Quality and Balanced, as NVIDIA recommends; M for the Performance modes on RTX 40 and 50 | Unit test; timed on an RTX 4060 Laptop |
| Textures | BC7 blocks unpack 1.8 times as fast, other formats up to 1.25 times | Measured on an i7-13650HX, same output |
| Intel CPUs | `insertq` runs natively after its first use: 1.3 ns against about 1,150 ns. `monitorx`/`mwaitx` loops are patched the same way | First measured on an i7-13650HX; second from LarpCity's tests |
| Keyboard and mouse | Taps and clicks shorter than a frame always register | Unit tests |
| Controller | View + Menu (or LB + RB + View) opens F10; a drifting stick can no longer block input after it closes | Unit tests |
| Settings files | One typo costs that one setting, not the keyboard and mouse. UTF-16 files, comments and quoted values are kept | Unit tests |
| Crashes and hangs | Fixes for an audio use-after-free, streaming workers lost to an error, oversized file reads, stale async work and a frame generation race in NVIDIA's driver. From LarpCity 58 more merged fixes (freed memory, races, overflows, thread shutdown) and a canceled request's worker that wrote freed memory | Unit tests, except the driver race |
| Laptops with two GPUs | With frame generation, frames no longer tear on a screen wired to the other GPU. (VODKA 0.7.0 picks the fast GPU itself now.) | Tested on a laptop whose Intel GPU is listed first; the tearing change not yet seen in game |
| Frame generation | Through Streamline it goes on with a neutral camera when the title gives none, instead of pausing, and starts anew when the render size changes (LarpCity) | Unit tests; not yet seen in game |
| Texture memory | Cards with less than 10 GB keep VODKA 0.6.3's texture blocks: 128 MiB on an 8 GB laptop card, where VODKA 0.7.0 takes 32 | Unit tests; the size the last Shake 0.1.0 play session used |
| Shader cache | Entries are checksummed, and a failed write no longer loses a shader | 19,054 shaders of a real cache: the same output as VODKA |
| Uploads (0.2.1) | **Direct Uploads (Experimental)**, in the launcher's Advanced settings and off by default, writes the title's descriptor heap and CPU-written buffers straight into card memory instead of waiting for the copy queue, with VODKA's pending fix for it (VODKA #1209) | GPU layer tests; the RTX 4060 Laptop has the GPU upload heaps it needs; not yet timed in play |
| Shader math (0.2.2) | **Faster Shader Math (Experimental)**, in the launcher's Advanced settings and off by default: the console's legacy multiply becomes a plain multiply also in the programs that test for NaN, except where a factor comes from a division, reciprocal square root, exponential or logarithm | The ten heaviest translated programs on an RTX 4060 Laptop: 14 % fewer instructions, all pass the DXIL validator; not yet timed in play |
| Look (0.2.3) | The **Lagoon** theme (deep navy and mint) by default in the launcher and the in-game overlays; system fonts instead of a bundled web font; no drop shadows | Launcher page and unit tests; the launcher seen in a preview, the overlays not yet seen in game |

Frame rates have **not** been measured against the three projects yet. On an RTX 4060 Laptop at native 1080p the graphics card sets the frame rate: about 45 to 50 ms of its work a frame, spread over more than 1,600 jobs, against 10 to 14 ms of the processor's. Most of VODKA's measured gains over the CNF build are on the processor's side, so they show little there. `exact` costs GPU time in the ray tracing passes; set it to `fast` for VODKA's speed. Some players report VODKA 0.7.0 as slower than 0.6.3 on NVIDIA laptops (VODKA #1223, #1184), with no confirmed cause yet.

## Requirements

- **NVIDIA GeForce RTX** is the tested Windows configuration. **AMD Radeon RDNA 2 and newer** support is experimental. Start with FSR and leave NVIDIA features off. GPUs without mesh shaders may show missing objects. Intel graphics remain unverified.
- Shake has been played and measured on an RTX 4060 Laptop only. VODKA 0.7.0's Radeon and Linux support came with the merge and has not been tried with Shake.
- On supported Radeon RX 6000 and 7000 cards, the launcher and game enable the car glass shader by default. If the driver crashes while preparing this shader, set `LARP_AMD_GLASS_PREPASS=0` before starting the launcher. The shader stays off by default on RX 9000 and unrecognized Radeon devices.
- Windows 10 or 11 x64 and an x86-64-v3 CPU with AVX2. For experimental Linux support, see the [Linux guide](linux/README.md).
- A Direct3D 12 GPU and driver with enhanced barriers, Shader Model 6.6, Resource Binding Tier 3 for direct descriptor indexing, and support for 32-lane waves. Hardware ray tracing requires DXR. The benchmark below used an RTX 3070 and the Series S preset. Other GPUs, drivers, and the Series X preset may behave differently. [Direct3D 12 descriptor indexing requirements](https://microsoft.github.io/DirectX-Specs/d3d/HLSL_SM_6_6_DynamicResources.html#device-capability).
- On Windows, Microsoft Direct3D 12 Agility SDK 1.620.2 beside the executable. The downloader also offers DLSS, FidelityFX, Streamline, and SDL3 for the features you use.

## Quick start

Build it as described below, or extract `shake-win64.zip` to a writable folder outside your game directory. Started from the launcher, Shake keeps its saves and caches in `%APPDATA%\app.shake.launcher`, apart from those of VODKA and LarpCity; **PC Setup** in the launcher imports their saves. The first start translates every shader again, which takes some minutes.

To keep launcher settings beside the executable, create an empty file named `shake-portable.txt` next to `shake-launcher.exe` before first launch. Existing saves and settings stay where they are.

New installations follow the Windows display language. Choose **Settings → Game & Paths → Launcher Language** to switch languages or return to **System Default**. This setting only changes the launcher. The game has its own text and subtitle setting.

With multiple controllers connected, Auto checks for duplicate input from remapping software. This can delay PlayStation buttons and triggers by about 16 ms. Two simultaneous button presses on different controllers can look like a duplicate.

If a PlayStation controller does not respond, install **SDL3** under **Runtimes** and choose **SDL** under **Settings → Controls → DualSense Controller → PlayStation input**. Restart the game. **Native** gives the controller priority and pauses other controllers while it reports input. **Auto** respects your existing environment overrides. Switching input modes keeps your saved trigger and vibration preferences.

If the mouse pointer stays visible while you use a controller, try setting `LARP_HIDE_PAD_CURSOR=1`. You can also edit `bindings.ini` during play. The game reloads saved changes automatically.

### GUI launcher

Keep `shake-launcher.exe` beside `shake.exe`. Start on **Play**, choose your game folder and install the recommended files under **Runtimes**. Use **Repair** for files that fail verification. Set graphics options on **Play** and remap keys in **Settings → Controls**. Changes save automatically. If the launcher reports a missing Microsoft Edge WebView2 Runtime, install or repair the Evergreen Runtime and reopen the launcher. The `shake.exe` command line works without WebView2.

To watch the opening videos, turn off **Settings → Game & Paths → Skip Intro Movies** before starting the game.

### First-person camera

First-person FOV requires the supported 1.0.2.1 game executable. Open **Settings → Graphics → First-person FOV** or use **F10 → Picture** in the game. Select **Default** to keep the original camera, or choose 70° to 120°. The number is the base horizontal angle on a 16:9 screen. Zoom and camera effects can change the visible angle. **F7** switches camera mode on supported builds.

### Linux preview

Use a portable ZIP that includes the `linux` directory. Follow the [Linux guide](linux/README.md) to set up Proton with umu or a configured Wine prefix with vkd3d-proton. If you need the verified compiler, run `bash linux/setup.sh --install-compiler`. Then run `bash linux/setup.sh --check` and `bash linux/run.sh --config`. This launches the command-line runtime. Full gameplay testing is still needed.

### Command line

Open PowerShell in the extracted folder. This example downloads the Direct3D runtime, DLSS, Streamline, MFG-Unlocker (for RTX 20/30/40 DLSS Frame Generation), FidelityFX, and SDL3. Use `-Components D3D12` for the Direct3D runtime alone. The downloader verifies pinned SHA-256 digests and saves upstream license terms beside them.

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12,DLSS,Streamline,MFG,FSR,SDL3
$env:LARP_DLSS_PATH = Join-Path $PWD.Path 'dlss'
$env:LARP_STREAMLINE_DIR = Join-Path $PWD.Path 'streamline'
$env:LARP_MFG_UNLOCKER = Join-Path $PWD.Path 'mfg\MFGUnlocker.dll'
$env:LARP_FSR_PATH = Join-Path $PWD.Path 'fsr'
$env:LARP_RESOLUTION = '1920x1080'
$env:LARP_FRAME_RATE = '60'
.\shake.exe run 'F:\Games\Xbox Series Title\game_scarlett_master.exe' --execute --console series-s
```

Run `.\shake.exe config` to see the active data and cache paths. On Windows they default to `%LOCALAPPDATA%\Shake\data` and `%LOCALAPPDATA%\Shake\cache` when `shake.exe` is run by itself; the launcher uses `data` and `cache` in `%APPDATA%\app.shake.launcher`. If a `data` or `cache` folder exists beside `shake.exe`, a portable install uses it. Set `LARP_DATA_DIR` and `LARP_CACHE_DIR` to use other locations outside the source checkout.

### Native DLSS Frame Generation on RTX 20/30/40/50 (Built-in MFG-Unlocker)

On NVIDIA RTX GPUs (including RTX 20/30/40 series), the launcher integrates [Universal MFG-Unlocker v1.7.3](https://github.com/dashdogy/MFG-Unlocker) directly alongside NVIDIA Streamline so you get **native DLSS Frame Generation (2×–4×) + NVIDIA Reflex** with much higher visual quality than FSR Frame Generation:

```ini
upscaler = dlss
upscaler_mode = quality
frame_generator = dlss
frame_generation = 2x
reflex = on
```

Game Default (TAAU) uses the game’s own upscaler. At 1920×1080 it renders at 1280×720. Existing `upscaler = off` settings keep this behavior.

`upscaler_mode` takes `native` (DLAA with DLSS), `ultra quality`, `quality`, `balanced`, `performance` or `ultra performance`.

For Series S DLAA, select an output resolution up to 2560×1440, then choose DLSS and Native / DLAA. Auto works if it selects DLSS. Native mode is experimental on Series S and falls back to Quality if the memory checks fail.

On either profile, DLSS at 1920×1080 uses 1920×1080 for DLAA, 1280×720 for Quality and 960×544 for Performance. Scaled modes round to whole 16-pixel tiles to keep reflection buffers aligned. The launcher shows the expected input size beside each mode. Press F9 to see the game’s actual render and output sizes. The separate DLSS model preset changes how DLSS processes the image.

Choose **Performance overlay size** in **Graphics** or **F10 → Picture** to resize the F9 panel from 75% to 200%. The panel shrinks to fit smaller windows. The default is 100%. An explicit `LARP_PANEL_SCALE` value such as `125%` overrides the saved size.

**XeSS frame generation** — Install **Intel XeSS** under **Runtimes**, set **Frame generation** to **2x**, then select **XeSS** as the **Frame generator** on NVIDIA or AMD. Restart the game. You can keep DLSS as your upscaler. This selects Intel’s swap chain and skips MFG Unlocker. It does not load a separate XeSS engine from an external SM86 pack.

FSR is also available for both upscaler and frame generator (`frame_generator = fsr`, `frame_generation = 2x`). The benchmark figures below count native rendered frames with frame generation disabled.

### Lighting precision

**Settings → Graphics → Lighting precision**, the same option in F10, `shader_precision` in `settings.ini` or `LARP_SHADER_PRECISION`:

- `exact` (default): lighting, shadows, reflections and fog are computed as on the console.
- `fast`: the graphics driver may fuse and reorder that arithmetic. Faster, with possible noise and light leaks.

It takes effect at the next start.

### PC Setup

The launcher's **PC Setup** page checks the usual causes of crashes and low frame rates: pagefile, NVIDIA shader cache profile, which GPU runs `shake.exe` on PCs with two GPUs, hardware-accelerated GPU scheduling, driver version, game files, controller remappers, overlays, RAM and disk space, plus settings for your card's VRAM. **Apply all recommended** fixes them in one go (pagefile and GPU scheduling ask for administrator approval and a restart). Coming from LarpCity? The same page finds your LarpCity saves and imports them, backing up Shake's own saves first.

### Mods

Open **Mods** in the launcher and select **Open folder**. Copy trusted `.dll` or `.asi` files directly into the `mods` folder beside `shake.exe`. Return to the launcher to refresh the list. Mods can access your files and run code on your PC.

Close the game before switching mods on or off. The next launch uses the enabled files. Check **Console** for load errors. The optional extra folder is searched first. Duplicate names can be skipped, and ViceHook manages nearby ASI files.

**Native mods** and **VISE** are separate. Disabling native mods leaves VISE active. If VISE is installed, manage its loader, plugins and scripts in its own section. Luau scripts need `vise-luau.asi`. The launcher leaves conflicting files alone.

For command-line use, `LARP_MODS_DIR` adds a search folder and `LARP_NO_MODS=1` disables native mods. Native loading is based on LarpCity.

### Ultrawide (built-in VI-Ultrawide)

Turn on **Ultrawide** in the launcher's Graphics page (or set `LARP_ULTRAWIDE=1`) to play at your monitor's own resolution: 21:9, 32:9 or any other shape, with the HUD and menus laid out for it and the loading art fitted. It is [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide) by **outcome**, built into `shake.exe` (no `dxgi.dll` needed). Its options (a fixed `res_x`/`res_y` instead of the monitor's, `fov_scale`, `hud_scale`, `disable_upscaling`, ...) are in `ultrawide\uw-options.ini` beside `shake.exe`, created on the first start with it on. Off by default; 16:9 players need nothing.

**Ultrawide and 16:10 monitors** — Choose **3440×1440** or a 16:10 size under **Resolution**, or set `LARP_RESOLUTION` to a preset such as `3440x1440`. These presets use VI-Ultrawide’s resolution, aspect ratio and UI fixes automatically, even with the Ultrawide toggle off. They ignore `uw-options.ini`. To return to a standard mode, turn off Ultrawide and choose Default or a 16:9 resolution.

### Native PC Keyboard & Mouse Controls

Shake ships with native 1:1 raw mouse aiming, context-aware per-seat driving/boat/aircraft controls, surgical native RAGE actions (`H` headlights, `G` quick throw/detonate, `X` swap camera shoulder, `Ctrl` underwater dive, `RMB` drive-by aim without braking, scroll-wheel weapon switching, 0 ms minigame right-stick detection), PC keyboard key-cap / PlayStation button prompts, and a live in-game **`F10 → Controls`** editor (ported from `CNF-Mouse-Keyboard`, `Night6767/NativeKeyboardandMouse`, `Darner`, and `larpcity/larp`, GPL-3.0-or-later).

Keep your current controller scheme. With the default keyboard bindings, use **Shift** to run, **Space** to jump or use the handbrake, **Ctrl** to crouch or lean, **N** for the horn, and **Enter** to confirm menus. For automatic repeated taps, assign **Shift** to **Auto-Sprint Key** and choose **Tap A** under **Sprint Mode**. To mute controller feedback, set **Vibration & Haptics Strength** to **0** in the game's controller settings.

**Partial trigger pressure** — For a minigame that needs a steady trigger, hold **U** for LT or **O** for RT. Each starts at 50%. For a single-trigger prompt, a vehicle interaction, or a minigame that doesn't detect these keys, hold **Alt** as well (the default **RightStickMouse** modifier).

| Hold | Decrease | Increase |
| --- | --- | --- |
| **U** for LT | **7** | **8** |
| **O** for RT | **9** | **0** |

Use the top row of number keys. Release the number to keep that pressure, then release **U** or **O** to let go of the trigger. You can hold both triggers at different levels. For example, to steady engine RPM, hold **Alt + O**, tap **9** or **0** until the gauge is in range, then keep holding **Alt + O**. Existing key assignments take priority. In detected two-trigger minigames, the mouse buttons also raise pressure gradually while held and lower it on release.

**Aircraft** — With keyboard driving enabled, pilots use **W/S** for throttle, **Shift/Ctrl** for pitch, **Q/E** for yaw and **G** for landing gear. Throttle follows the forward and back bindings. Choose two non-conflicting pitch keys under **Vehicles & Aircraft** to keep those keys on throttle. If either direction has no usable key, forward and back control pitch instead.

- **Live hotkeys:** `F5` Force On-Foot toggle · `F6` cursor lock/unlock · `F7` First-Person View · `F8` cycle vehicle camera auto-center (`auto` 1.5 s / `off` / `on`) · `[` / `]` live AimSensitivity · `F9` performance HUD · `F10` settings & live Controls · `Alt+Enter` borderless fullscreen toggle.

### Post-Processing & Screen Effects

In **Settings → Graphics → Post-Processing & Screen Effects** (also in `settings.ini` and the in-game `F10` menu), you can toggle:

- **Motion Blur** (`motion_blur`) — camera and object motion blur.
- **Depth of Field** (`depth_of_field` / `LARP_DEPTH_OF_FIELD=0`) — *experimental*; disables depth-of-field blur so everything stays in focus.
- **Vignette** (`vignette` / `LARP_VIGNETTE=0`) — *experimental*; disables final-pass corner darkening (re-translates only the ~13 composite shaders on next launch).
- **Aim & Speed Vignette** (`aim_vignette` / `LARP_AIM_VIGNETTE=0`) — *experimental, build 1.0.2.1*; disables the extra dark vignette and exposure shift while aiming or driving fast.
- **Dark Screen Edges** (`dark_edges` / `LARP_DARK_EDGES=0`) — *experimental, partial*; disables the dark top/bottom/side screen gradients in both the composite and local-exposure grid.
- **Heat Haze** (`heat_haze` / `LARP_HEAT_HAZE=0`) — *experimental*; takes the built-in zero-heat-haze skip path in `PS_EarlyComposite_HeatHaze_*` and `CS_*ApplyDiffusionInScattering_HeatHaze`, removing heat shimmer distortion while keeping sky and atmospheric scattering intact.

All five shader/hook toggles default to **On** (leaving the title's look and full shader cache untouched until toggled off).

## Offline shader prewarming

To pre-translate shaders into the active `LARP_CACHE_DIR\shaders` cache before launching (also integrated into the GUI launcher):

```powershell
.\shake.exe prepare-shaders 'F:\Games\Xbox Series Title' --pipelines
```

Choose **Settings → Advanced → Shader preparation**. **Full** is the launcher default. **Balanced** prepares compute shaders and graphics shaders used in previous draws. **Fast** translates shaders without preparing pipelines. On the command line, use `--prepare-mode full`, `--prepare-mode balanced` or `--prepare-mode fast`. The CLI defaults to Fast. The existing `--pipelines` flag selects Full and cannot be combined with `--prepare-mode`.

## Diagnosing long frames

For a repeatable GPU crash, enable **Settings → Advanced → GPU crash details** before launching again. This adds diagnostic overhead. Turn it off after collecting the log. Command-line users can set `LARP_D3D12_DRED=hw` for hardware breadcrumbs on supported devices.

Keep the shader cache when updating. The first launch can take longer while Shake refreshes the pipeline manifest. It loads previously used pipelines and shadow casters while there is enough free RAM and Windows commit space.

The log reports frame intervals of 65 ms or more after startup. Search for `hitch: frame interval` and `DLSS frame generation: paused`. Times are in milliseconds. The preparation, wait and presentation counters can overlap, so adding them can overstate the delay.

Each hitch report shows the time and volume of data copied from the game's memory during preparation (`copies_ms`, `copies_mb`). `copyback_ms` measures time spent comparing and copying results back, and `copyback_mb` counts the data that changed. Both pairs measure activity between consecutive presents. Worker activity can cross frame boundaries, so compare several reports from the same view before attributing a slowdown to copying or streaming.

Optional environment variables for troubleshooting are listed below. Restart the game after changing one.

| Variable | Effect |
| --- | --- |
| `LARP_HITCH_MS=100` | Log frames of 100 ms or longer. Set to `0` to disable these reports. |
| `LARP_HOST_RAM_FLOOR_MB=768` | Skip new optional GPU copies when free system memory drops below 768 MiB. Off by default. Host copies may take more memory and run slower. |
| `LARP_THIN_PRIORITY=normal` | Restore the previous translator thread priority and Windows power policy. |
| `LARP_BG_ECORES=0` | Disable background efficiency-core placement on hybrid CPUs. |
| `LARP_IN_WORLD_PIPELINE_WORKERS=2` | Limit pipeline workers after startup to two, capped by the startup worker count. |
| `LARP_LAZY_PIPELINES=1` | Skip replay of the full pipeline list. Compute, bake, cull and previously used graphics pipelines still load at startup. Leave Lazy Pipeline Compilation off for the smoothest first visit to a scene. |
| `LARP_PIPELINE_BANNER=startup` | Show compilation progress only during startup. The launcher's hide option still takes precedence. |
| `LARP_KEEP_GRAPHICS_PIPELINES=base` | Keep extra base pipelines in RAM. `all` adds quad variants. Both can increase startup time and memory use. Extra retention stops below 4 GiB of physical or commit headroom. Leave unset for selective preloading. |
| `LARP_RR_PREWARM_SR=0` | Skip early creation of the fallback upscaler on high-memory GPUs. |
| `LARP_DLSS_KEEP_SR=0` | Release Super Resolution while Ray Reconstruction is active to conserve VRAM. A transition can take longer. |
| `LARP_ROOT_VIEWS=0` | Read every table's constants through its list, as VODKA does. Every shader is translated again at the next start. |
| `LARP_NO_TEARING=0` | Allow tearing with frame generation even when the screen is wired to another GPU than the one drawing. |
| `LARP_SL_CAMERA=0` | Give Streamline's frame generation the neutral camera always: fewer trails along foliage and car edges, but a driven car can flicker. |
| `LARP_TEX_BLOCK_MB=32` | Texture memory blocks of this size (8 to 256 MiB) instead of the size Shake picks for the card. |
| `LARP_HEAP_DIRECT=1`, `LARP_OBJECT_DIRECT=1` | Experimental (the launcher's Advanced switch **Direct Uploads** sets both): write the descriptor heap and CPU-written buffers straight into card memory where the card has GPU upload heaps, instead of waiting for the copy queue. |
| `LARP_FAST_LEGACY_ALL=1` | Experimental (the launcher's Advanced switch **Faster Shader Math**): the legacy multiply shortcut in every program, those that classify NaN too. A change translates every shader again once. |
| `LARP_GPU_DETILE=0`, `LARP_CARD_TIMES=1` | Test switches (the launcher's Advanced **CPU Texture Unpacking** and **GPU Timing Log**): CPU detiling of streamed textures, and per-part GPU times in the log. `LARP_ALIAS_TILED=0` (placed alias heaps) costs about 1 GB of video memory on an 8 GB card and is not offered there. |
| `LARP_DUALSENSE=0` | Turn PlayStation controller support off, including its scan for controllers every two seconds. |
| `LARP_ALIAS_WIPE=0` | Do not clear the water's light targets where the game discards them. On cards with less than 10 GB this brings back red lines at water edges. |

Scheduling, pipeline retention and long-frame diagnostics incorporate work from [recompdev/Tequila v0.1.0](https://github.com/recompdev/tequila/tree/b1bafc74a939a183e36f98b175cb277c15a50b1f) under the GNU GPL.

## Build from source

Install Rust via rustup, Visual Studio Build Tools with the C++ x64 workload and Windows SDK, and an x64 DirectX Shader Compiler. This checkout specifies its Rust toolchain in `rust-toolchain.toml`. Set `DXC` to select a specific compiler. The launcher also needs Node.js 24, pnpm 11 and WebView2. Install NSIS for the Windows installer.

Run checks from the repository root in PowerShell. The launcher check installs the locked dependencies and builds the web UI before compiling the Tauri tests. These checks do not require game files.

```powershell
.\scripts\check.ps1                   # Runtime and launcher
.\scripts\check.ps1 -Scope Runtime    # Runtime only
.\scripts\check.ps1 -Scope Launcher   # Launcher only
.\scripts\tests\build-release.ps1     # Temporary packaging fixtures
```

Keep `shader-replace` beside `shake.exe` when moving a build. If you use a custom Cargo target directory, build with that directory selected to stage the matching shaders. You can also point `LARP_SHADER_REPLACE` to an existing compiled shader folder.

Keep Cargo build outputs separate for each checkout. Sharing a target directory between checkouts can reuse stale binaries. Cargo's registry cache can still be shared. Replacement shaders compile with up to four DXC workers. Use `cargo build -j 1` to compile them serially.

To package a clean checkout, run the release script. For a local test build with uncommitted changes, pass `-AllowDirty`.

```powershell
.\scripts\build-release.ps1
```

The script builds `shake.exe` with `-C target-cpu=x86-64-v3` and bundles it with `shake-launcher.exe` and the replacement shaders. It writes the portable folder, ZIP, installer and checksums under `dist\`. Use `-SkipInstaller` for a portable build. This also removes any previous installer from `dist\`. Use `-TargetDir` for a dedicated Cargo output directory or `-SkipBuild` to repackage an existing compatible release build. Extract the resulting ZIP outside the checkout and follow the quick start.

## License and credits

Shake is licensed under **GPL-3.0-or-later**, as are the projects it is built from. Third-party source retains its upstream notices. Publish each binary release alongside equivalent access to the complete corresponding source for that exact build at no additional charge, including its build scripts, shader sources, and launcher sources when applicable. See [LICENSE](LICENSE) and [GPLv3 section 6](https://www.gnu.org/licenses/gpl-3.0.html#section6). Shake comes with no warranty, as the license says. The package's `licenses` folder holds the notices of the third-party code it ships (D3D12 Memory Allocator, VI-Ultrawide); the runtimes the launcher downloads keep their own licenses.

- **[VODKA](https://github.com/skuza-oss/vodka)**, by skuza and contributors, is the base of Shake: this repository carries its history.
- **[MiniXS](https://github.com/Androtim/MiniXS)**, by Androtim and contributors, provided the exact shader arithmetic, the decal, volumetric and ray guards, and the DLSS defaults.
- **[LarpCity](https://github.com/larpcity/larp)** contributors provided the changes listed in the [changelog](CHANGELOG.md) with their numbers.

The projects VODKA credits, as it credits them:

- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing shader/hook strips (`depth_of_field`, `vignette`, `aim_vignette`, `dark_edges`, originally by way of VIda and ZiZc3's VI-Patch) ported from `v2026.12.04.01`. Darner also provided the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- **larp (CNF build)** and its contributors provided the direct source base for this fork. [CNF-larp-GTA-6](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification by the launcher and `scripts/get-runtimes.ps1`, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).
