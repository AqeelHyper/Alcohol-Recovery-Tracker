# Alcohol-Recovery-Tracker

A desktop app, written in Rust, that estimates how far each part of your body has recovered from alcohol. Log what you drink in units and see what it does to your recovery.

> **If you drink heavily every day, talk to a doctor before you stop.** Stopping suddenly can cause dangerous withdrawal, including seizures. If someone has a seizure, hallucinations or severe confusion, call emergency services.

## What it does

- **Body:** recovery for your brain, sleep, mood, heart, liver, stomach and gut, immune system and skin, with something new to read about each one every day. Every read links to its source.
- **Log a drink:** add shots one unit at a time, or type any number of units. You see the effect on each body part before you save.
- **History:** every entry and what it changed. Delete mistakes and the recovery is worked out again.
- **Units:** UK units (8 g of alcohol) or US standard drinks (14 g). Switching never changes what you logged.

## Run it

Install [Rust](https://rustup.rs) 1.95 or newer, then:

```bash
cargo run --release
```

It is tested on Linux. Windows and macOS should work from the same code but have not been tested.

On Linux the app needs a working graphics driver and one library that a minimal system may lack. On Debian or Ubuntu:

```bash
sudo apt install libxkbcommon-x11-0 mesa-vulkan-drivers
```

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

```bash
cargo test
```

| File | Contents |
|---|---|
| `src/units.rs` | Unit conversion and input checks |
| `src/recovery.rs` | The recovery formulas |
| `src/body.rs` | Body parts, daily reads and sources |
| `src/storage.rs` | The save file |
| `src/app.rs` | The screens |
| `src/figure.rs` | The drawn human figure |
| `src/theme.rs` | Colours, fonts and shared styling |

The bundled font is [Atkinson Hyperlegible](https://www.brailleinstitute.org/freefont/), under the SIL Open Font License in [`assets/fonts`](assets/fonts).
