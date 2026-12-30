"""film.py PART PARTS OUT.mp4 [--every N] [--from S --to S]: draw one part of the film with the clock and captions on it."""
import argparse, bisect, json, os, subprocess, sys, tempfile
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0, os.path.dirname(__file__)); import plan
W, H = 1920, 1080
a = argparse.ArgumentParser(); a.add_argument("part", type=int); a.add_argument("parts", type=int); a.add_argument("out"); a.add_argument("--every", type=int, default=1); a.add_argument("--from", dest="lo", type=float, default=0); a.add_argument("--to", dest="hi", type=float, default=999); a.add_argument("--snaps", default="snaps"); a.add_argument("--stills")
A = a.parse_args()
FONT = subprocess.run(["fc-match", "-f", "%{file}", "Inter Display:bold"], capture_output=True, text=True).stdout
def font(size, style):
    r = subprocess.run(["fc-match", "-f", "%{file}|%{index}", f"Inter Display:style={style}"], capture_output=True, text=True).stdout.split("|"); f = ImageFont.truetype(r[0], size, index=int(r[1]) & 0xffff)
    return f
F = {"big": font(76, "Bold"), "sub": font(32, "Medium"), "clock": font(46, "SemiBold"), "small": font(25, "Medium"), "cap": font(44, "Bold"), "note": font(27, "Medium"), "num": font(58, "Bold")}
T, SPEED = plan.ticks(); CAM = plan.key_path(plan.KEYS, len(T))
track = sorted({t: b for d in (A.snaps,) if os.path.exists(d + "/track.jsonl") for t, _, _, b, _ in (json.loads(l) for l in open(d + "/track.jsonl") if l.endswith("]\n"))}.items())
TK, TB = [x[0] for x in track], [x[1] for x in track]
def built(t): return TB[max(bisect.bisect_right(TK, t) - 1, 0)]
def ease(x): x = min(max(x, 0), 1); return x * x * (3 - 2 * x)
def over(img, layer, alpha):
    if alpha <= 0: return img
    if alpha < 1: r, g, b, q = layer.split(); layer = Image.merge("RGBA", (r, g, b, q.point(lambda v: int(v * alpha))))
    img.paste(layer, (0, 0), layer); return img
def shade(where):
    """A soft darkening behind text, so that it reads on any ground."""
    y, x = np.mgrid[0:H, 0:W].astype(np.float32)
    if where == "foot": k = np.clip((y - 760) / 320, 0, 1) ** 1.5 * np.clip(1.25 - x / W, 0, 1) * 200
    elif where == "head": k = np.clip(1 - y / 210, 0, 1) ** 1.3 * np.clip((x - W * .5) / (W * .4), 0, 1) * 200
    else: k = 120 + 60 * np.exp(-((y - 535) / 170) ** 2)
    z = np.zeros((H, W, 4), np.uint8); z[..., :3] = (8, 10, 12); z[..., 3] = k.astype(np.uint8); return Image.fromarray(z)
S = {k: shade(k) for k in ("foot", "head", "all")}
def caption(title, note):
    l = S["foot"].copy(); d = ImageDraw.Draw(l); d.rectangle((72, 936, 78, 1022), fill=(255, 190, 70, 255)); d.text((98, 926), title, font=F["cap"], fill=(255, 255, 255, 255)); d.text((98, 986), note, font=F["note"], fill=(226, 226, 218, 255)); return l
def card(lines):
    l = S["all"].copy(); d = ImageDraw.Draw(l)
    for y, f, s, c in lines: d.text((W / 2, y), s, font=F[f], fill=c, anchor="mm")
    return l
WHITE, SOFT, GOLD = (255, 255, 255, 255), (226, 226, 218, 255), (255, 200, 92, 255)
CAPS = [(plan.second(m) + o, d, caption(t, n)) for m, o, d, t, n in plan.CAPTIONS]
TITLE, LAST = card(plan.TITLE_CARD), card([(y, f, s.format(built=f"{built(10**9):,}"), c) for y, f, s, c in plan.END_CARD])
base = Image.new("RGBA", (W, H), (0, 0, 0, 0))
def hud(img, f):
    t = T[f]; q = min(ease((f / 60 - plan.TITLE) / .8), 1 - ease((f / 60 - plan.CARD) / .8))
    if q <= 0: return img
    l = S["head"].copy(); d = ImageDraw.Draw(l); s = t // 60
    x = W - 64 - d.textlength("0:00:00", font=F["clock"])
    # Digits keep their places while they run.
    cx = x
    for ch in f"{s // 3600}:{s // 60 % 60:02}:{s % 60:02}": w = d.textlength("0" if ch.isdigit() else ch, font=F["clock"]); d.text((cx + w / 2, 72), ch, font=F["clock"], fill=WHITE, anchor="mm"); cx += w
    d.text((W - 64, 118), f"{built(t):,} pieces standing", font=F["small"], fill=WHITE, anchor="rm", stroke_width=2, stroke_fill=(10, 12, 14, 150)); d.text((x - 26, 74), f"{SPEED[f]}×", font=F["small"], fill=GOLD, anchor="rm", stroke_width=2, stroke_fill=(10, 12, 14, 150))
    return over(img, l, q)
def dress(img, f):
    s = f / 60
    for at, dur, l in CAPS:
        if at <= s < at + dur: over(img, l, min(ease((s - at) / .35), ease((at + dur - s) / .45)))
    hud(img, f)
    if s < plan.TITLE + .6: over(img, TITLE, min(ease((s - .5) / .7), ease((plan.TITLE + .5 - s) / .7)))
    if s >= plan.CARD: over(img, LAST, ease((s - plan.CARD) / 1.0))
    k = min(ease(s / .5), ease((len(T) / 60 - s) / 1.2))
    if k < 1: img = Image.eval(img, lambda v: int(v * k))
    return img
frames = [f for f in range(0, len(T), A.every) if A.lo <= f / 60 < A.hi]
frames = frames[len(frames) * A.part // A.parts:len(frames) * (A.part + 1) // A.parts]
shots = tempfile.mktemp(suffix=".json"); json.dump([[T[f], *CAM[f], plan.night(f)] for f in frames], open(shots, "w"))
cam = subprocess.Popen([os.environ.get("TIMELAPSE", "target/release/examples/timelapse"), "shoot", A.snaps, shots, str(W), str(H), "0", "1"], stdout=subprocess.PIPE)
enc = None if A.stills else subprocess.Popen(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(60 / A.every), "-i", "-", "-c:v", "libx264", "-threads", "2", "-preset", "medium", "-crf", str(plan.CRF), "-g", "120", "-pix_fmt", "yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-vf", "scale=out_color_matrix=bt709:out_range=tv", A.out], stdin=subprocess.PIPE)
for f in frames:
    b = cam.stdout.read(W * H * 3)
    if len(b) < W * H * 3: raise SystemExit(f"the camera stopped at frame {f}, tick {T[f]}")
    img = dress(Image.frombytes("RGB", (W, H), b), f)
    if A.stills: img.save(f"{A.stills}/{f:05}.jpg", quality=88)
    else: enc.stdin.write(img.tobytes())
if enc: enc.stdin.close(); sys.exit(enc.wait())
