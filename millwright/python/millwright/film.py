"""Turn a finished game into a video to watch, with what the player was thinking at each moment.

    python -m millwright.film OUT [--fps 15]

Writes OUT/film.mp4 and OUT/film.json. Every turn gets one and a half to five seconds, or less in a very long game, so walking and building
run at a few times real speed and long waits are squeezed. film.json holds one entry for each turn: the second of the film
at which it begins, the game time, the score so far, what the player said or thought, and any notes it wrote. Needs ffmpeg.
"""
import argparse
import json
import math
import subprocess
from pathlib import Path

from .diagnose import pieces
from .run import start


def film(out, fps=15, crf=34):
    out = Path(out)
    cfg = json.loads((out / "config.json").read_text())
    lines = [json.loads(x) for x in open(out / "log.jsonl")]
    enc = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1280x720", "-r", str(fps), "-i", "-",
                            "-c:v", "libx264", "-preset", "medium", "-crf", str(crf), "-g", str(fps * 5), "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out / "film.mp4")], stdin=subprocess.PIPE)
    turns, shown, tick, usd = [], 0, 0, 0
    least = min(1.5, 540 / len(lines))
    with start(out, cfg) as g:
        for x in lines:
            usd += x.get("usd", 0)
            if "wrote_notes" in x:
                turns.append({"at": round(shown / fps, 2), "tick": tick, "usd": round(usd, 2), "notes": x["wrote_notes"]})
                continue
            said = "\n\n".join(t.strip() for t in (x.get("thinking") or "", x.get("text") or "") if t.strip())
            turns.append({"at": round(shown / fps, 2), "tick": tick, "usd": round(usd, 2), "said": said})
            ticks = sum(e.get("ticks", 0) for e in x["events"])
            if not x["events"]:
                continue
            frames = round(fps * min(least * 10 / 3, max(least, ticks / 240)))
            every = max(1, math.ceil(ticks / frames))
            for part in pieces(x["events"], tick, every):
                if part:
                    tick = g.events(part)
                    enc.stdin.write(g.frame().tobytes())
                    shown += 1
            # A short turn holds its last picture, so that there is time to see what it did.
            last = g.frame().tobytes()
            for _ in range(shown, round(turns[-1]["at"] * fps) + round(fps * least)):
                enc.stdin.write(last)
                shown += 1
            turns[-1]["score"] = round(g.report()["score"], 1)
    enc.stdin.close()
    if enc.wait():
        raise RuntimeError("ffmpeg could not write the film")
    r = {"model": cfg["model"], "minutes": cfg["minutes"], "plan": cfg.get("plan"), "rules": cfg.get("rules"), "speed": cfg.get("speed"), "end": tick, "seconds": round(shown / fps, 1), "turns": turns}
    (out / "film.json").write_text(json.dumps(r))
    return r


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("out", nargs="+")
    p.add_argument("--fps", type=int, default=15)
    a = p.parse_args()
    for o in a.out:
        r = film(o, a.fps)
        print(o, len(r["turns"]), "turns,", r["seconds"], "seconds of film")


if __name__ == "__main__":
    main()
