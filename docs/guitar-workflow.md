# Guitar recording workflow

From this fork's root, run `cargo run -p soundcraft`, then choose
**File → New → Guitar recording**. The same template is available headlessly
through `soundcraft-cli run --cmd 'session.new={"template":"guitar"}'`.

The **Guitar recording** template keeps the amp print editable without losing
the dry take:

| Track | Purpose | Initial state |
| --- | --- | --- |
| Guitar DI | Unprocessed recording for reamping | Mono, muted, input 1 |
| Guitar Amp | NAM and cabinet print | Stereo, routed to Guitar Bus; muted when a stereo print is split |
| Amp L / Amp R | Two sides of a stereo amp print | Added by the bridge for stereo presets; separate polarity and level |
| Double L / Double R | Separate performances for width | Mono, panned left / right, routed to Guitar Bus |
| Reference | Compare against another mix | Stereo, muted, routed to Main |
| Guitar Bus | Shared guitar level and later mix processing | Stereo aux to Main |
| Master 1 | Final output | Stereo |

The template opens at 48 kHz by default because the local NAM captures use
that rate. It adds no EQ or compression: those choices depend on the take and
the mix. SoundCraft provides trim, pan, bus routing, automation and
plugin delay compensation. The Mix window now exposes each track's polarity
switch as **Ø** below Solo and Mute.

## Curated starting points from IbiFX

The adjacent IbiFX repository has three guitar recipes in `examples/guitar/`
using the two local NAM amp captures with the same cabinet IR. Choose by
arrangement, then listen
in the mix. The bridge reads the presets and assets in IbiFX; this fork does
not redistribute the capture or IR files.

Download the two NAMs from
[John Frusciante Amps on TONE3000](https://www.tone3000.com/tones/john-frusciante-amps-38981)
and the cabinet IR from
[Tone Factor's JCM800 G12-65 4x12A pack](https://www.tonefactor.co/product-page/83-marsh-800-g12-65-4x12a-xr-ir-pack).

| IbiFX preset file | Use in this workflow |
| --- | --- |
| `Marshall Major + JCM800 421.ibifxpreset` | One mono amp print, centered on Guitar Amp |
| `Silver Jubilee + JCM800 421.ibifxpreset` | Alternative mono amp print for comparison or another take |
| `Marshall Dual L-R + JCM800 421.ibifxpreset` | One stereo print with the two amp captures separated into Amp L and Amp R |

## Play through IbiFX inside SoundCraft

Build the CLAP plugin in the adjacent IbiFX repository, then add its build
directory to `CLAP_PATH` when starting SoundCraft:

```sh
cmake -S .. -B ../build-nam -DIBIFX_BUILD_DESKTOP=OFF
cmake --build ../build-nam --target ibifx_guitar_clap
CLAP_PATH="$(cd ../build-nam && pwd)" cargo run -p soundcraft
```

On **Guitar Amp**, choose an **Insert** and select **IbiFX Major + 421**,
**IbiFX Jubilee + 421**, or **IbiFX Dual L/R + 421**. Set the track input to
your guitar interface and turn on input monitoring. The plugin takes one DI
channel and returns stereo; the Dual version keeps the two amp paths on their
own left/right outputs. You can arm **Guitar DI** at the same time to keep a
dry recording. The plugin loads the NAM and cabinet files from the IbiFX
presets at startup and processes audio in the SoundCraft mixer. It requires a
48 kHz session. If presets live elsewhere, set `IBIFX_PRESET_DIR` to their
directory before launching SoundCraft.

For separate live amp levels, pan and polarity, make two mono tracks fed by
the same guitar input. Insert **IbiFX Major + 421** on one and
**IbiFX Jubilee + 421** on the other; route both to Guitar Bus and use each track's fader,
pan and **Ø** switch. The Dual plugin places both amps on one stereo track,
so that track's **Ø** changes both sides together.

The three plugin choices use the preset files listed above. To change the
modules or their settings, put a copy in IbiFX `presets/`, edit it and reinsert
the plugin; the current build does not yet expose individual IbiFX knobs or a file
picker in SoundCraft. The model and IR remain local files.

For the stereo preset, the bridge keeps the original Guitar Amp print muted
and creates independently routed, hard-panned **Amp L** and **Amp R** tracks.
Adjust their levels and pan in the mixer. If the combined sound gets thin,
compare one amp at a time, then try **Ø** on one side and keep the setting
that works in stereo and mono. The **Double L** and **Double R** tracks are
for separately played takes; a two-amp print from one DI is not a double take.

## Render an IbiFX tone into a session

Record or export a mono DI, then run the bridge with this fork's CLI and the
IbiFX CLI. The bridge converts other sample rates to 48 kHz in the new output
directory, renders the chosen IbiFX preset, and imports both files at sample
zero. It keeps the DI muted so it does not double the amp print. The output
directory must be new; the source DI and preset are never modified.

```sh
python3 tools/ibifx_guitar_session.py path/to/di.wav path/to/tone.ibifxpreset path/to/new-session \
  --ibifx path/to/ibifx --soundcraft path/to/soundcraft-cli
```

Open `new-session/guitar.scraft` in SoundCraft. Use `--name 'My Take'` to name
the session file `My Take.scraft`. A mono IbiFX preset is centered on Guitar
Amp; a stereo preset is split into the two amp tracks. This bridge still
provides a committed audio print when you do not want to depend on a live
plugin instance during editing or sharing.
