# Alcohol-Recovery-Tracker

A desktop app, written in Rust, that estimates how far each part of your body has recovered from alcohol. Log what you drink in units and see what it does to your recovery.

> **If you drink heavily every day, talk to a doctor before you stop.** Stopping suddenly can cause dangerous withdrawal, including seizures. If someone has a seizure, hallucinations or severe confusion, call emergency services.

## What it does

- **Body:** a figure that starts as cold grey glass. Your brain, sleep, mood, heart, liver, stomach and gut, immune system and skin each get their colour back as they recover. There is something new to read about each one every day, with a link to its source.
- **Log a drink:** add shots one unit at a time, or type any number of units. You watch the colour drain from the figure, and see the change for each part, before you save.
- **History:** every entry and what it changed. Delete mistakes and the recovery is worked out again.
- **Units:** UK units (8 g of alcohol) or US standard drinks (14 g). Switching never changes what you logged.

## Download

| Your computer | File |
|---|---|
| Windows 10 or 11 | [Alcohol-Recovery-Tracker-windows-x64.zip](https://github.com/AqeelHyper/Alcohol-Recovery-Tracker/releases/latest/download/Alcohol-Recovery-Tracker-windows-x64.zip) |
| Mac, Apple or Intel | [Alcohol-Recovery-Tracker-macos.zip](https://github.com/AqeelHyper/Alcohol-Recovery-Tracker/releases/latest/download/Alcohol-Recovery-Tracker-macos.zip) |
| Linux, 64-bit | [Alcohol-Recovery-Tracker-linux-x64.tar.gz](https://github.com/AqeelHyper/Alcohol-Recovery-Tracker/releases/latest/download/Alcohol-Recovery-Tracker-linux-x64.tar.gz) |

The app is not signed with a paid developer certificate, so your computer will warn you the first time:

- **Windows:** unzip it and open the app. If a blue "Windows protected your PC" box appears, choose **More info**, then **Run anyway**.
- **Mac:** unzip it and try to open the app. When it is blocked, go to **System Settings > Privacy & Security**, scroll down and choose **Open Anyway**.
- **Linux:** unpack it and run `alcohol-recovery-tracker`. It needs Ubuntu 22.04 or newer, or a similar system, with a working graphics driver. On Ubuntu or Debian you may first need:

```bash
sudo apt install libxkbcommon-x11-0 mesa-vulkan-drivers
```

Only do this for a copy from [this project's release page](https://github.com/AqeelHyper/Alcohol-Recovery-Tracker/releases/latest), which also lists checksums.

## How the estimate works

Each body part has a recovery time `T` in days and a sensitivity `S`. Everything starts at 0% on your start date.

| | Formula | Meaning |
|---|---|---|
| Alcohol-free time | `p = 1 - (1 - p) * exp(-days / T)` | Quick progress at first, then slower |
| Drinking `u` UK units | `p = p * exp(-S * u)` | More units, bigger setback, never below 0% |

For the liver, `T` is 30 and `S` is 0.04. Thirty alcohol-free days gives 63%. One unit then takes it to 61%, or ten units to 42%.

**These are estimates, not medical measurements.** `T` is a rough fit to published recovery timelines. `S` has no published value, so its size is a design choice. The app cannot tell how your own body is doing. All the values are in [`src/body.rs`](src/body.rs).

## Your data

There is no account and the app itself never connects to the internet. Clicking a source opens it in your browser. Everything is in one unencrypted file, `recovery.json`, in your user data folder. Settings shows the exact path. If that file is ever damaged, the app keeps a copy and tells you where it is.

## Development

Install [Rust](https://rustup.rs) 1.95 or newer. To run the app from source:

```bash
cargo run --release
```

To run the tests:

```bash
cargo test
```

Every push is tested and packaged on Windows, macOS and Linux. To publish a release, change `version` in `Cargo.toml` on `main`, open [Build and publish](https://github.com/AqeelHyper/Alcohol-Recovery-Tracker/actions/workflows/build.yml) and press **Run workflow**. It repeats every check before anything goes public.

| File | Contents |
|---|---|
| `src/units.rs` | Unit conversion and input checks |
| `src/recovery.rs` | The recovery formulas |
| `src/body.rs` | Body parts, daily reads and sources |
| `src/storage.rs` | The save file |
| `src/app.rs` | The screens |
| `src/figure.rs` | The figure |
| `assets/figure/source` | Scripts that draw the figure and the icon |
| `src/theme.rs` | Colours, fonts and shared styling |

The bundled fonts are [Hanken Grotesk](https://github.com/marcologous/hanken-grotesk) and [Literata](https://github.com/googlefonts/literata), cut down to the characters the app needs. Both are under the SIL Open Font License in [`assets/fonts`](assets/fonts).
