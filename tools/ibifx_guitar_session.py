#!/usr/bin/env python3
"""Render an IbiFX preset from a guitar DI and import both into SoundCraft."""

import argparse
import json
from pathlib import Path
import subprocess
import sys


def run(*args: str) -> str:
    return subprocess.run(args, check=True, text=True, capture_output=True).stdout


def audio_info(soundcraft: str, path: Path) -> dict:
    return json.loads(run(soundcraft, "info", str(path)))


def command(command_id: str, params: dict) -> str:
    return command_id + "=" + json.dumps(params, ensure_ascii=False, separators=(",", ":"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("di", type=Path, help="mono guitar DI audio file")
    parser.add_argument("preset", type=Path, help="IbiFX .ibifxpreset with NAM and cabinet")
    parser.add_argument("out", type=Path, help="new directory for the SoundCraft session")
    parser.add_argument("--ibifx", default="ibifx", help="IbiFX CLI executable")
    parser.add_argument("--soundcraft", default="soundcraft-cli", help="forked SoundCraft CLI executable")
    parser.add_argument("--name", default="guitar", help="session name and .scraft file stem")
    parser.add_argument("--reference", type=Path, help="optional reference track, initially muted")
    args = parser.parse_args()

    di = args.di.expanduser().resolve(strict=True)
    preset = args.preset.expanduser().resolve(strict=True)
    reference = args.reference.expanduser().resolve(strict=True) if args.reference else None
    out = args.out.expanduser().resolve()
    if out.exists():
        parser.error(f"output directory already exists: {out}")
    if preset.suffix.lower() != ".ibifxpreset":
        parser.error("preset must be an .ibifxpreset file")
    if not args.name.strip() or args.name in (".", "..") or Path(args.name).name != args.name or "\\" in args.name:
        parser.error("name must be a file name without path separators")

    info = audio_info(args.soundcraft, di)
    if info["channels"] != 1 or info["frames"] == 0:
        parser.error("DI must have one channel and contain audio")

    out.mkdir(parents=True)
    session = out / f"{args.name}.scraft"
    rendered = out / "guitar-amp.wav"
    render_di = di
    if info["sample_rate"] != 48_000:
        render_di = out / "guitar-di-48k.wav"
        run(args.soundcraft, "convert", str(di), str(render_di), "--rate", "48000", "--bit-depth", "24")

    run(args.ibifx, str(render_di), str(rendered), "--preset", str(preset))
    wet = audio_info(args.soundcraft, rendered)
    dry = audio_info(args.soundcraft, render_di)
    if wet["sample_rate"] != 48_000 or wet["channels"] not in (1, 2) or wet["frames"] != dry["frames"]:
        raise RuntimeError("IbiFX render has an unexpected rate, channel count or length")

    steps = [
        command("session.new", {"name": args.name, "sample_rate": 48_000, "template": "guitar"}),
        command("file.import_audio", {"path": str(render_di), "track": "Guitar DI", "new_tracks": False}),
        command("file.import_audio", {"path": str(rendered), "track": "Guitar Amp", "new_tracks": False}),
    ]
    if wet["channels"] == 2:
        steps.extend(
            [
                command("track.split_into_mono", {"track": "Guitar Amp"}),
                command("mix.mute", {"tracks": ["Guitar Amp"], "value": True}),
                command("track.output", {"tracks": ["Guitar Amp.L", "Guitar Amp.R"], "output": "Guitars"}),
                command("track.rename", {"track": "Guitar Amp.L", "name": "Amp L"}),
                command("track.rename", {"track": "Guitar Amp.R", "name": "Amp R"}),
                command("track.move", {"track": "Amp L", "to": 2}),
                command("track.move", {"track": "Amp R", "to": 3}),
            ]
        )
    if reference:
        steps.append(command("file.import_audio", {"path": str(reference), "track": "Reference", "new_tracks": False}))
    invocation = [args.soundcraft, "run"]
    for step in steps:
        invocation.extend(("--cmd", step))
    invocation.extend(("--save", str(session)))
    run(*invocation)

    print(f"SoundCraft session: {session}")
    print(f"IbiFX amp print: {rendered}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, RuntimeError) as error:
        if isinstance(error, subprocess.CalledProcessError) and error.stderr:
            print(error.stderr.strip(), file=sys.stderr)
        else:
            print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from error
