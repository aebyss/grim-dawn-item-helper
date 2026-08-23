# Grim Dawn Item Assistant

A Linux-native companion for **Grim Dawn running through Steam/Proton**. It observes items added to the inventory, resolves their local game records, and explains whether they fit the selected character and build.

## Quick start (Linux + Steam/Proton)

### 1. Requirements

Install or have available:

- Grim Dawn through Steam, configured to run with Proton.
- Wine (`wine` and `winepath`) for the one-time extraction of Grim Dawn's local database.
- About 1.1 GB of free space for the extracted database records.

You do **not** need Rust, GD Stash, OCR software, or a Windows installation when using a downloaded release.

### 2. Download and extract the release

Download the latest `grim-dawn-item-helper-*-linux-x86_64.tar.gz` from the [Releases page](https://github.com/aebyss/grim-dawn-item-helper/releases), then extract it:

```bash
tar -xzf grim-dawn-item-helper-*-linux-x86_64.tar.gz
cd grim-dawn-item-helper-*-linux-x86_64
```

All commands below must be run from this extracted directory.

### 3. Prepare the local game database

Run this first:

```bash
./setup-data.sh
```

This uses Grim Dawn's own `ArchiveTool.exe` through Wine and stores the extracted records in:

```text
~/.local/share/grim-dawn-item-assistant/gd-data
```

It does not download or modify game data. If the script cannot find Grim Dawn, provide the location explicitly:

```bash
GRIM_DAWN_DIR="/path/to/steamapps/common/Grim Dawn" ./setup-data.sh
```

### 4. Install the read-only pickup hook

Close Grim Dawn before running:

```bash
./install-hook.sh
```

The script copies the included `winmm.dll` to:

```text
<Grim Dawn installation>/x64/winmm.dll
```

If automatic discovery fails:

```bash
GRIM_DAWN_DIR="/path/to/steamapps/common/Grim Dawn" ./install-hook.sh
```

You normally do not need to copy anything manually. If you choose to install manually, copy the release's `winmm.dll` into Grim Dawn's `x64` directory—not the top-level game directory.

### 5. Set the Steam launch options

In Steam, open **Grim Dawn → Properties → General → Launch Options** and enter:

```bash
DXVK_CONFIG="dxgi.maxFrameRate = 120; d3d9.maxFrameRate = 120" WINEDLLOVERRIDES="winmm=n,b" %command%
```

Use exactly one `%command%` token.

### 6. Start the assistant, then the game

```bash
./run.sh
```

Leave the assistant running, start **Grim Dawn x64**, and enter a character. A working connection displays:

```text
Connected  Pickup observer active
```

Select the character and build profile, then pick up an item. The assistant will evaluate it and compare it with equipped gear. Equipping supported items also updates the live comparison without writing to the save.

The assistant is local and read-only:

- It never writes to `player.gdc`.
- It does not edit items or inventory contents.
- It does not use OCR or screen capture.
- It does not require GD Stash at runtime.
- It sends no character or item data over the internet.

## Features

- Live pickup observation through a native x64 Proton hook.
- Item names and properties from locally extracted Grim Dawn records.
- Read-only Steam Cloud character discovery and equipped-item loading.
- Automatic read-only equipment refresh when the selected `player.gdc` changes.
- Live equipped-item updates from the native observer.
- Manual **Reload equipment** control when an immediate refresh is needed.
- Per-character build profiles saved across assistant restarts.
- Physical Warder, Physical Retaliation Warder, and Bleed4me Reaver presets.
- Explainable build relevance, estimated upgrade, and roll-quality values.
- `KEEP`, `MAYBE`, or `SELL` verdicts with reasons and downsides.
- Automatic comparison against equipped gear in the same slot.
- Seed-aware rolls using Grim Dawn's deterministic MINSTD sequence.
- An always-on-top egui window.

## Screenshots

### Item Assistant

![Item Assistant connected and waiting for a pickup](docs/screenshots/item-assistant.png)

### Equipped-item comparison

![Equipped item and picked-up item stat comparison](docs/screenshots/comparison.png)

### Comparison beside the Grim Dawn tooltips

![Assistant comparison shown beside equipped and inventory tooltips](docs/screenshots/tooltip-comparison.png)

### Per-character build profile

![Build profile editor with damage, mechanic, and skill priorities](docs/screenshots/build-profile.png)

## How it works

```text
Grim Dawn inventory addition
        │
        ▼
Native winmm.dll proxy hook
        │  item records + seed
        │  UDP 127.0.0.1:39741
        ▼
Linux Item Assistant
        ├── Resolves base, prefix, suffix, component and augment records
        ├── Replays seeded stat rolls
        ├── Loads equipped gear from player.gdc read-only
        └── Evaluates and displays the comparison
```

Save parsing, hook communication, scoring, and the GUI are separate. The analyzer receives already parsed model objects and has no egui dependency.

## Detailed running notes

### Downloaded release

The complete installation order is covered in [Quick start](#quick-start-linux--steamproton). In short, extract the release and run:

```bash
./setup-data.sh
./install-hook.sh
```

`setup-data.sh` finds the Steam installation and uses Grim Dawn's own `ArchiveTool.exe` through Wine to prepare local records under:

```text
~/.local/share/grim-dawn-item-assistant/gd-data
```

The extraction can use roughly 1.1 GB. No game data is downloaded or included in the release. If automatic discovery fails, provide the installation explicitly:

```bash
GRIM_DAWN_DIR="/path/to/steamapps/common/Grim Dawn" ./setup-data.sh
GRIM_DAWN_DIR="/path/to/steamapps/common/Grim Dawn" ./install-hook.sh
```

Start the assistant with:

```bash
./run.sh
```

Wine is required only for the one-time data preparation. Grim Dawn itself continues to run through Proton.

### Development workspace

Close any older assistant instance, then start the current release:

```bash
./target/release/grim-dawn-item-assistant
```

Keep it running and launch **Grim Dawn (x64)**. A successful connection displays:

```text
Connected  Pickup observer active
```

When equipment enters the inventory, the assistant selects it and opens **Comparison** automatically.

## Steam launch options

```bash
DXVK_CONFIG="dxgi.maxFrameRate = 120; d3d9.maxFrameRate = 120" WINEDLLOVERRIDES="winmm=n,b" %command%
```

Use only one `%command%` token. The proxy is expected at:

```text
<Grim Dawn installation>/x64/winmm.dll
```

The hook forwards the WINMM functions used by the game and observes successful inventory additions. It does not suppress or modify inventory operations.

## Typical workflow

1. Start the assistant.
2. Start Grim Dawn x64 and enter the game.
3. Select the active character.
4. Open **Build Profile** and choose or customize the correct build.
5. Pick up a gear item.
6. Check **Item Assistant** for the verdict and explanation.
7. Check **Comparison** for equipped-versus-picked-up differences.

The native observer updates equipped items live. The save watcher remains a read-only fallback: when Grim Dawn writes the selected character save, the assistant waits for the write to stabilize and reloads it automatically. **Reload equipment** rereads the latest save on demand, but cannot force Grim Dawn to save.

Profiles are remembered separately per character. Ignus defaults to Bleed4me Reaver and Burovarni to Physical Retaliation Warder unless another profile has already been saved for them.

## Comparison

The table hides unchanged values and displays changed supported properties, including:

- Weapon and added Physical damage ranges
- Physical, Fire, Cold, Lightning, Acid, Vitality, Chaos, Aether, and Bleeding damage
- Internal Trauma damage and duration
- Retaliation damage
- Elemental-to-Physical conversion
- Offensive and Defensive Ability
- Attack Speed and Physique
- Flat and percentage Health and Energy
- Armor, armor absorption, and resistances
- Shield block chance and blocked damage
- Skill-bonus gains and losses

Green and red differences affect the active build profile. Grey properties are decoded but are not prioritized by that profile.

### Seed-aware values

Grim Dawn stores a seed on each item and uses it to vary individual properties around their database values. The assistant preserves seeds from live pickups and equipped save items, then replays the same roll stream.

For one regression-test weapon, the nominal database values are `44% Physical Damage`, `24% Aether Damage`, and `30 Offensive Ability`. Its actual seed produces the following in both Grim Dawn and the assistant:

```text
48% Physical Damage
21% Aether Damage
27 Offensive Ability
```

If an item has no usable seed, the UI reports that it is using nominal values. Components and augments are resolved separately because they have their own records and seeds.

## Build profiles and scoring

Profiles contain explicit rules for:

- Preferred damage types
- Important skills
- Retaliation, shield/block, critical-damage, and player-scaled-pet focus
- Damage, defenses, health, attributes, speed, conversion, and skill weights

The recommendation recalculates immediately when the profile changes.

Default verdict thresholds are:

```text
KEEP   build relevance >= 75 OR roll quality >= 90
MAYBE  build relevance >= 45 OR roll quality >= 65
SELL   everything below those thresholds
```

Upgrade estimation compares weighted candidate utility with equipped gear in the same slot. It is not a complete Grim Dawn DPS simulation.

## Building from source

Requirements:

- A recent Rust toolchain
- Extracted local game records under `work/gd-data`
- The toolchain expected by `hook/build-hook.sh` when rebuilding the hook

```bash
cargo build
cargo test
cargo build --release
```

Rebuild the native hook only when its source changes:

```bash
./hook/build-hook.sh
```

Outputs:

```text
target/release/grim-dawn-item-assistant
hook/build/winmm.dll
```

The companion searches for data in this order:

1. `GD_ITEM_ASSISTANT_DATA_DIR`
2. `data/gd-data` or `gd-data` beside the executable
3. `$XDG_DATA_HOME/grim-dawn-item-assistant/gd-data`
4. `~/.local/share/grim-dawn-item-assistant/gd-data`
5. The development workspace's `work/gd-data`

Create a distributable archive with:

```bash
./scripts/package-release.sh 0.1.0
```

The archive and SHA-256 checksum are written to `dist/`.

Pushing a version tag runs `.github/workflows/release.yml`, builds both binaries, runs the tests, and publishes the archive automatically:

```bash
git tag v0.1.0
git push origin v0.1.0
```

## Project structure

```text
src/
├── analyzer/       Relevance, upgrade, roll-quality, and explanation rules
├── controller/     Save reader, game database, seed roller, and hook listener
├── model/          Character, build, item, stats, and evaluation models
└── view/           egui application only

hook/
├── observer.cpp    Read-only pickup observer and WINMM proxy
├── winmm.def       Forwarded WINMM exports
└── build-hook.sh   Windows x64 hook build
```

## Troubleshooting

### The assistant stays on `Waiting`

- Confirm Grim Dawn x64 is running.
- Confirm `WINEDLLOVERRIDES="winmm=n,b"` is in the Steam launch options.
- Confirm `winmm.dll` is in Grim Dawn's `x64` directory.
- Confirm an older assistant is not already using UDP port `39741`.
- Restart the game after replacing the hook DLL.

### Picked-up items do not appear

- Pick up an item that enters the active character's inventory.
- Items already present are not emitted merely by opening the inventory.
- Consumables and materials can be detected but are not scored as equipment.
- Confirm the UI still reports `Pickup observer active`.

### Equipped gear is missing or outdated

- Select the correct character.
- Confirm the UI reports `Pickup observer active` so live equipment events can arrive.
- Restart Grim Dawn after replacing `winmm.dll`; DLL changes cannot affect an already-running game.
- Use **Reload equipment** to reread the most recent saved state.
- The assistant also watches the selected `player.gdc` and reloads it after stable changes.
- Reloading cannot see changes that Grim Dawn has not written to the save yet; the native observer handles those live changes.
- Cloud saves are discovered under `userdata/*/219990/remote/save/main`.

### Names look like database paths

The extracted database or localization text is missing or does not match the installed game version. Refresh `work/gd-data` from the current installation.

### Values differ from the tooltip

- Check whether the UI says values are seed-aware or nominal.
- Restart after installing a new assistant build.
- Some advanced mechanics remain incomplete. A useful bug report includes both tooltips plus the base, prefix, suffix, and seed shown by the assistant.

## Current limitations

- No complete DPS or retaliation simulation.
- No resistance-cap and overcap optimizer.
- No complete conversion-chain or set-bonus analysis.
- No skill-breakpoint analysis.
- No Grim Tools build import yet.
- No evaluation against every saved character at once.
- No persistent loot history.
- Game updates may require refreshed records or hook compatibility changes.
- Only properties represented in the current model affect scoring.

## Safety and compatibility

This is an unofficial community tool and is not affiliated with Crate Entertainment. The hook is designed only to observe item additions, but native DLL hooks are version-sensitive. Keep ordinary save backups and do not use unsupported tooling where a server or community ruleset prohibits it.

## Third-party code

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for compatibility-layout and MinHook notices.
