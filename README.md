# PipeWire Effects

A PipeWire audio effects processor for the Linux desktop: Rust, native
GTK4/libadwaita, and PipeWire as the only audio backend.

It presents a virtual sink that applications can play into, runs the audio
through a chain of effects you build, and plays the result on the output device
you choose. Any application - a browser, a game, a call - can be processed
without knowing about it.

It can also do the same in the other direction: it captures your microphone,
runs a second chain, and publishes the result as a virtual source that
applications can record from.

```text
  applications ──► PipeWire Effects Sink ──► chain ──► your output device
                   (a virtual PipeWire sink)  16 stages

  your microphone ──► chain ──► PipeWire Effects Source ──► applications
                      16 stages  (a virtual PipeWire source)
```

## Effects

Thirty-two effects, each with real processing and a generated control surface:

| Effect | What it does |
|---|---|
| **Equalizer** | Thirty third-octave bands (20 Hz – 16 kHz) in three groups, with an analytic response curve, shared bandwidth and output gain |
| **Filter** | Low pass, high pass, band pass, notch, all pass, peak and shelves, order 1–4 |
| **Mid/side equalizer** | The thirty bands applied to the middle and the side separately, with mid and side trims |
| **Compressor** | Feed-forward, peak or RMS detection, soft knee, attack/release, makeup, dry/wet, and a sidechain high/low-pass that keeps rumble and hiss out of the detector |
| **Limiter** | Lookahead peak limiter: the gain ramps down over the lookahead so a transient arrives already attenuated, with a hard ceiling, release and a stereo link |
| **Maximizer** | Peak maximiser that lifts quiet material towards a ceiling, then clamps it |
| **Gate** | Noise gate with range, a curve zone, hysteresis, attack, hold and release |
| **Multiband compressor** | Up to eight Linkwitz-Riley bands (four by default), each with its own threshold, ratio, knee, attack, release and makeup |
| **Multiband gate** | Up to eight bands (four by default), each gated on its own threshold, range, attack, hold and release |
| **Expander** | Downward expander with a soft knee, attack, release, makeup and the same filtered sidechain |
| **De-esser** | Split or wideband sibilance reduction |
| **Auto gain** | EBU R128 loudness normalisation towards a target loudness |
| **Loudness** | Equal-loudness contour compensator with five standards, an output volume and hard clipping |
| **Bass enhancer** | Low-band harmonic generation so small speakers reproduce bass |
| **Bass loudness** | Equal-loudness contour compensation, so quiet listening keeps its bass and treble |
| **Crystalizer** | Thirteen-band transient emphasis |
| **Crusher** | Bit-depth and sample-rate reduction with a modulated hold |
| **Exciter** | Harmonic generation in a band above the scope frequency |
| **Stereo tools** | Seven routing modes, middle/side levels and panoramas, per-channel balance, phase and mute, soft clip, width and a Haas delay |
| **Crossfeed** | Leaks each channel into the other so headphones sound like speakers |
| **Crosstalk canceller** | Delayed reciprocal mix with a head-transfer correction and a phantom-centre mode |
| **Voice suppressor** | Attenuates centred voice by comparing the two channels in the frequency domain, with an inverted mode, an instantaneous-frequency gate and a local-kurtosis gate |
| **Pitch shift** | Phase-vocoder pitch shifting in semitones and cents, with a dry/wet mix |
| **Autotune** | Pulls a monophonic pitch to the nearest semitone, with a strength and a reference pitch |
| **Harmonizer** | Two shifted voices with their own interval and level, mixed with the dry signal |
| **Noise reduction** | Removes steady background noise with a recurrent network, with a voice-activity gate and a dry/wet mix |
| **Speech processor** | Voice activity detection, automatic gain and noise reduction for a microphone in one stage |
| **Gain** | A gain stage with mute |
| **Delay** | Independent left/right delay with feedback, ping-pong and a tempo division |
| **Reverberation** | Freeverb-style room with six room characters, pre-delay, diffusion, damping, a high/low-pass tone stage and width |
| **Convolver** | Partitioned FFT convolution with five built-in room responses, wet/dry, width and auto gain |
| **Echo canceller** | An adaptive filter that subtracts the playback leaking into the microphone, using the output pipeline as its far-end reference |

Around them:

- Two pipelines: an **Output** chain and an **Input** (microphone) chain. Each
  has its own sidebar, device, meters and enable switch, and the header switcher
  moves between them.
- The chain, its presets and the on/off **Effects** switch live in the left
  sidebar. A header toggle hides or shows it, and below 860 px it becomes a
  drawer, so the layout also works at phone width.
- A chain you can reorder, enable per stage, or bypass as a whole, with a level
  bar on every stage.
- Presets stored as readable JSON with `output` and `input` sections, six built
  in (*Default*, *Podcast voice*, *Music, speakers*, *Headphones*, *Bass boost*
  and *Clean microphone*), with save, delete, import and export. EasyEffects
  presets load too, both sections, converted on the way in.
- Live input and output meters (peak with an RMS marker) for the pipeline you are
  editing, an EBU R128 short-term loudness readout on the output card, and a live
  spectrum of the same signal, both above the effect editor. The spectrum's
  shape, resolution, height, frequency range, transform size, window and automatic
  range are chosen in Preferences.
- Honest counters: captured and processed frames, underruns, overruns, drift
  trims and the chain's own latency, plus a diagnostics list.
- Remembered settings: the device of each pipeline, the loaded preset and the
  bypass survive a restart.
- Processed audio follows the system default output device, and follows it when
  it changes; you can also pin a specific device. The microphone side follows the
  system default source the same way.
- A command line, and a *Start on login* switch that processes audio from
  sign-in.
- *Devices* and *Preferences* in the main menu, and a *Developer mode* switch in
  Preferences that reveals the engine counters and diagnostic messages.
- Preset autoload: remember the loaded preset for the current device in
  Preferences, and it loads again when that device is the destination.

## Requirements

- PipeWire 0.3.49 or newer, running.
- GTK 4.10+ and libadwaita 1.5+.
- Rust 1.92+ (edition 2024).

Arch:

```sh
sudo pacman -S pipewire gtk4 libadwaita rust
```

Debian or Ubuntu needs the development packages:

```sh
sudo apt install libpipewire-0.3-dev libgtk-4-dev libadwaita-1-dev rustc cargo
```

## Building and running

```sh
cargo build --release
./target/release/pipewire-effects
```

To install it into `$(PREFIX)` (default `/usr/local`), which also installs the
desktop entry, both icon sets and the built-in preset:

```sh
sudo make install
```

`packaging/` carries a `PKGBUILD` for Arch and a Flatpak manifest. The
manifest vendors the crates from `Cargo.lock` through
`packaging/cargo-sources.json`; after a dependency change, regenerate that
file with the
[flatpak-cargo-generator](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo)
from the updated lockfile. The Flatpak build itself has not been run in this
environment.

## Command line

```text
pipewire-effects [options]

  -h, --help           Show the help and exit
  -V, --version        Show the version and exit
      --preset NAME    Load a preset on start
      --device NAME    Send the processed audio to this node
      --no-window      Start without a window; the interface opens on the next launch
      --list-presets   Print the available presets and exit
      --list-devices   Print the PipeWire devices and exit
```

`--no-window` is what the autostart entry uses: the processing starts at sign-in
and launching the application later opens the interface of the instance that is
already running.

## Making applications use it

Route an application to `pipewire-effects-sink`. The quickest way is to make it
the default output:

```sh
pactl set-default-sink pipewire-effects-sink
```

Or move a single stream:

```sh
pactl list short sink-inputs          # find the stream index
pactl move-sink-input <index> pipewire-effects-sink
```

Desktop environments also let you choose the output device per application, and
`PipeWire Effects Sink` appears there. To undo it, set the default back to a real
device:

```sh
pactl list short sinks
pactl set-default-sink <real sink name>
```

The devices tab shows the exact node name and has a button to copy it.

For the microphone side, turn on *Process microphone input* in the devices tab
and then pick `PipeWire Effects Source` as the input in the application that
records, or make it the default source:

```sh
pactl set-default-source pipewire-effects-source
```

## Settings

The device of each pipeline, the loaded preset, the bypass, the autostart
switch and the developer mode are remembered in
`$XDG_CONFIG_HOME/pipewire-effects/settings.json`
(usually `~/.config/pipewire-effects/settings.json`). The file is written
atomically, and a damaged file falls back to the defaults with a message rather
than stopping the application.

## Presets

Presets are JSON and meant to be edited by hand. A complete one:

```json
{
  "schema_version": 1,
  "name": "Podcast",
  "output": {
    "bypassed": false,
    "effects": [
      {
        "kind": "filter",
        "params": { "mode": 1, "frequency": 80.0, "q": 0.70710678, "order": 2.0 }
      },
      {
        "kind": "equalizer",
        "params": { "band6_gain": 3.0, "band7_gain": 2.5 }
      },
      {
        "kind": "compressor",
        "params": { "threshold": -22.0, "ratio": 4.0, "makeup": 3.0 }
      },
      { "kind": "limiter", "params": { "limit": -1.0 } }
    ]
  }
}
```

Effects are applied top to bottom. Parameter identifiers are the ones each
effect declares in `crates/dsp` and are listed per effect in
[docs/feature-matrix.md](docs/feature-matrix.md); omitted parameters keep their
defaults. Unknown effects and
unknown parameters are reported when the preset loads rather than causing the
load to fail, and values are coerced to the parameter's type and range.

A preset can also carry an `input` section with the same shape, for the
microphone chain. It is written only when that chain is not empty, so files
without one keep loading.

Presets live in `$XDG_CONFIG_HOME/pipewire-effects/presets` (usually
`~/.config/pipewire-effects/presets`). A user preset shadows a built-in with the
same name, and deleting it brings the built-in back. The built-in preset is
compiled into the binary, so a fresh installation always has a usable chain.

Presets written by EasyEffects are recognised by their `plugins_order` layout
and converted on load: the effects and parameters with a close equivalent here
are mapped, band-based equalisers are folded onto the thirty fixed bands, and
everything that could not be mapped is reported instead of being applied
silently.

Choice-valued parameters use these indices:

- `filter.mode`: `0` low pass, `1` high pass, `2` band pass, `3` notch,
  `4` all pass, `5` peak, `6` low shelf, `7` high shelf.
- `compressor.detector` and `expander.detector`: `0` peak, `1` RMS.
- `deesser.mode`: `0` split, `1` wideband.
- `crusher.mode`: `0` linear, `1` logarithmic.

## How it is put together

```text
pwe-core  ◄── pwe-dsp  ◄── pwe-engine ◄── pwe-ui ◄── pipewire-effects
    ▲                          ▲            ▲
    └────────── pwe-presets ───┴────────────┘
```

| Crate | Responsibility |
|---|---|
| `pwe-core` | Buffers, parameter specifications and atomics, the effect contract, the chain, meters, realtime helpers, the pipeline kinds |
| `pwe-dsp` | Biquad design, the thirty effects, the effect registry |
| `pwe-presets` | Preset schema, validation, storage, built-ins |
| `pwe-services` | The settings document, its store and the autostart entry |
| `pwe-engine` | PipeWire streams, the virtual sink and virtual source, realtime processors, device discovery, statistics |
| `pwe-ui` | GTK4/libadwaita interface |
| `pipewire-effects` | The binary and its command line |

Two properties are worth calling out because later changes should preserve
them.

**The interface does not know what an effect is.** Each effect publishes a list
of parameter specifications - identifier, label, type, range, unit, grouping -
and the interface renders whatever it finds. Adding an effect to `pwe-dsp` makes
it fully controllable with no interface change.

**The audio thread never allocates, locks or frees.** Parameter changes travel
through atomics, structural edits through a lock-free queue with a fixed
capacity, and removed effects are handed to a recycle queue that a non-realtime
thread drains. [docs/architecture.md](docs/architecture.md) explains the rest,
including why two streams are used instead of PipeWire filter nodes, and how
drift between them is corrected.

## Tests

```sh
cargo test --workspace
```

A reproducible CPU baseline, which prints microseconds per block and the realtime
factor for each effect and for the heaviest sixteen-effect chain the application
can build, plus the thirty-two-effect figure for information

```sh
cargo test --release -p pwe-dsp --test benchmark -- --ignored --nocapture
```

687 tests, none of which need an audio device or a display; the two
icon lookups skip themselves when no display is available. They cover biquad
designs against their analytic magnitude response, the effects against measured
signal levels and numerical bounds, the analyser's bands against the level of a
tone, the ring buffer and trimming policy with a real producer and consumer, the
two meters against each other, preset parsing, coercion and path-traversal
rejection, and the gettext lookup.

Nine live tests run the real engine against the running daemon. Seven feed a tone
into a virtual sink with `pw-cat` and check what leaves the chain, and two
exercise the Vulkan backend. The processing test opens its own sink under a
process-specific name, so the level it measures is its own tone rather than
whatever else the session has routed to the shared sink; a fourth test starts the
microphone pipeline and records from the virtual source, which is how the input
chain is verified. Two more put the pitch shifter and the bass loudness contour
in the real chain and measure what they do to a tone, and one runs the noise
reduction stage and measures what it takes off a tone:

```sh
cargo test --release -p pwe-engine --test live_pipewire -- --ignored --test-threads=1 --nocapture
cargo test --release -p pwe-engine --test live_pitch_shift -- --ignored --test-threads=1 --nocapture
cargo test --release -p pwe-engine --test live_bass_loudness -- --ignored --test-threads=1 --nocapture
cargo test --release -p pwe-engine --test live_noise_reduction -- --ignored --test-threads=1 --nocapture
```

```text
tone measured at -20.00 dB with 20.00 dB of reduction; last read: input peak -20.00 dB, output peak -40.00 dB
a 1000 Hz tone reached the chain at -20.00 dB; its loudest band read 1047 Hz and became 2149 Hz
a 60 Hz tone arrived at -20.00 dB and left at -8.15 dB, a lift of 11.85 dB
a 1 kHz tone reached the chain at -20.00 dB and left it 96.14 dB lower
```

Those are one run of the four. The underrun samples (512 in every run) are the
ring's initial fill, and the reduction the network takes off a steady tone varies
with how far into the tone the meters are sampled; the assertions are the stable
part, not the printed figures.

The two Vulkan tests are
`cargo test --release -p pwe-engine --test live_gpu -- --ignored --test-threads=1
--nocapture`. They assert that GPU blocks were counted and that deadline
fallbacks stay at or below a tenth of the blocks, which is a property of the
machine's graph quantum and scheduling rather than of the kernel; section 12 of
[docs/architecture.md](docs/architecture.md) explains the figures.

That is a −20 dB gain stage measured end to end on real PipeWire, with the tone
reaching the chain at its own level.

There is also a window smoke test, which builds the real interface, adds an
effect, loads the built-in *Default* preset and exits with a status:

```sh
PIPEWIRE_EFFECTS_SMOKE_TEST=1 ./target/release/pipewire-effects
```

## Status

Working, and honest about the gaps:

- The virtual sink and the virtual source always pass audio at unity gain. All
  four internal streams opt out of the session manager's remembered stream volume
  and link target, so a value saved for either node name in an earlier session
  cannot attenuate or retarget the chain.
- Microphone processing is opt-in. The input engine, and therefore the capture of
  your microphone, starts only when *Process microphone input* is switched on.
- Changing a device rebuilds that pipeline's two streams; audio stops for a
  fraction of a second.
- Drift between capture and playback is corrected by trimming the buffer, not by
  resampling.
- The limiter's lookahead reports its latency but nothing compensates for it:
  the two streams are joined by a ring buffer, so there is no graph latency to
  adjust. The reference's LSP limiter modes, oversampling, dithering and ALR are
  not implemented.
- Pitch shift is a phase vocoder with a 2048-frame analysis window: it declares
  42.7 ms of latency at 48 kHz, nothing compensates for it, transients are smeared
  and formants are not preserved. The reference shifts with SoundTouch, whose
  modes, transient handling and formant preservation have no equivalent here.
- Bass loudness is an equal-loudness contour built from two shelves rather than
  MDA's own transfer function, which is not verifiable from this checkout. Its
  three controls are the reference's, clamped to a −60 dB floor.
- Auto gain is EBU R128 loudness normalisation over a rolling 30-second window,
  not the whole program.
- The underlying transport is two `pw_stream`s joined by a ring buffer, per
  pipeline, rather than one `pw_filter` node per effect, because `pipewire-rs`
  0.10 exposes no `pw_filter` binding. The cost is the buffer and its drift
  correction.
- A device you pick by hand is remembered, but a *change* of the system default
  is only followed while the application runs.
- The processing backend is selectable in *Preferences*: `CPU`, `GPU` or
  `Both`. `GPU` runs the elementwise gain stage on a Vulkan compute device and
  keeps recursive and spectral effects on the CPU; `Both` also computes a CPU
  reference per block and replaces a disagreeing result. The choice is persisted,
  applies to both pipelines, and restarts the running engines. On the development
  machine a 1024-frame stereo gain block costs 0.17–0.22 µs on the CPU and
  140–330 µs through the persistent GPU stage depending on load, so the GPU
  option is a real backend choice,
  not a throughput claim. The fence wait is capped at half the block duration and
  a miss is applied on the CPU, so a slow or busy device cannot overrun the audio
  deadline. Two live tests exercise `GPU` and `Both` end to end.
- The spectrum is a display of the audio leaving the chain, at the reference
  analyser's own default resolution: an 8192-point transform with a Hann window,
  recomputed every third block, at a cost of 0.55 % of one core per pipeline. It
  reports band power, so it agrees with the meters on a tone. The bands below
  about 60 Hz are narrower than the window's resolution and are normalised to the
  analysis bandwidth rather than resolved, exactly as the reference does. Its
  shape, resolution, height and frequency range are display choices that resample
  the fixed 48-band measurement; the transform size (2048 to 16384 points), the
  window (Hann, Hamming or Blackman) and an automatic decibel range are separate
  choices that change the measurement, the window or the drawn span.
- The convolver is a real partitioned FFT convolution, but it ships five
  synthesised responses instead of loading IRS files or SOFA responses, so it
  cannot reproduce a measured room or cabinet.
- The echo canceller is a native normalised-LMS filter, not WebRTC. It needs the
  Output pipeline's reference, so it only runs on the Input chain; *Automatic
  delay* aligns the reference through a cross-correlation estimator, *Double-talk
  detector* freezes adaptation while you speak, *High-pass* keeps rumble out of
  the filter, *Mode* (Mobile) caps the filter for handset-like devices and
  *Automatic gain* lifts a quiet voice. It has no residual echo suppression.
- Noise reduction is RNNoise, through the `nnnoiseless` crate. It runs the
  standard model at 48 kHz internally and resamples the graph signal to and
  from that rate, so it works at any negotiated graph rate. Custom `.rnn`
  model files are not loaded, and the reference's `release` grace period
  becomes a fixed release on the gate.
- The plugin-based and deep-learning effects of EasyEffects are not
  implemented. `docs/feature-matrix.md` lists every one with its status and the
  exact reason: LV2/LADSPA hosting is excluded by the self-contained Rust scope,
  deep noise removal is blocked by the missing ONNX runtime and model files, and
  the convolver and the echo canceller are implemented natively with the
  reductions recorded above instead of hosting zita-convolver or WebRTC.

## Translations

Every user-facing string is translated through gettext. The catalog template is
`po/pipewire-effects.pot`, `po/POTFILES.in` lists the files it is built from, and
`po/LINGUAS` lists the shipped languages. `scripts/update-po.sh` regenerates the
template and merges the `.po` files; `make install` compiles them into
`$(PREFIX)/share/locale`. See [CONTRIBUTING.md](CONTRIBUTING.md) for the details.
A build with no translation installed simply shows English.

## Contributing

Bug reports and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md)
covers setup, conventions and the rules a change may not break. Participation is
under the [Code of Conduct](CODE_OF_CONDUCT.md). Security problems should go
through [SECURITY.md](SECURITY.md) rather than a public issue.

Changes are recorded in [CHANGELOG.md](CHANGELOG.md).

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE) for the full text and
[CREDITS.md](CREDITS.md) for the projects this builds on.
