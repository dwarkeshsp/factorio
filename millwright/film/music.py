"""An original soundtrack, made from nothing but sines and noise. music.py OUT.wav TITLE SILO LAUNCH END (seconds)"""
import sys, wave
import numpy as np
R = 48000
out, T1, TS, TL, TE = sys.argv[1], *map(float, sys.argv[2:6])
N = int((TE + .5) * R); rng = np.random.default_rng(7)
BEAT = .5; BAR = 2.0
f = lambda m: 440 * 2 ** ((m - 69) / 12)
bus = {k: np.zeros((N, 2)) for k in ("pad", "arp", "bass", "drum", "fx", "lead")}
def put(b, t, s, g=1., pan=0.):
    i = int(t * R)
    if i >= N or i < 0: return
    s = s[:N - i]
    bus[b][i:i + len(s), 0] += s * g * np.cos((pan + 1) * np.pi / 4) * 1.41; bus[b][i:i + len(s), 1] += s * g * np.sin((pan + 1) * np.pi / 4) * 1.41
def tone(freq, dur, bright, det=0., ph=None):
    t = np.arange(int(dur * R)) / R; s = np.zeros_like(t)
    for h in range(1, 40):
        if h * freq > 14000 or h > bright * 6: break
        s += np.sin(2 * np.pi * h * freq * (1 + det) * t + (rng.random() * 6.28 if ph is None else ph)) / h * np.exp(-h / bright)
    return s
def env(s, a, r):
    n = len(s); e = np.ones(n); k = min(int(a * R), n); e[:k] = np.linspace(0, 1, k) ** 1.5; q = min(int(r * R), n); e[n - q:] *= np.linspace(1, 0, q) ** 1.5; return s * e
def low(x, hz):  # a gentle low pass, whole signal at once
    X = np.fft.rfft(x, axis=0); w = np.fft.rfftfreq(len(x), 1 / R); g = 1 / (1 + (w / hz) ** 4); return np.fft.irfft(X * (g[:, None] if x.ndim > 1 else g), len(x), axis=0)
def high(x, hz): return x - low(x, hz)
# Am  F  C  G, two seconds each; the launch lifts to F  G  Am  C
A = [(57, 60, 64, 45), (53, 57, 60, 41), (55, 60, 64, 48), (55, 59, 62, 43)]
L = [(53, 57, 60, 41), (55, 59, 62, 43), (57, 60, 64, 45), (55, 60, 64, 48)]
def chord(t): return L[int((t - TL + 1e-6) // BAR) % 4] if t >= TL - 1e-6 else A[int((t + 1e-6) // BAR) % 4]
def heat(t):  # how full the arrangement is
    if t < T1: return .12
    if t < TS: return .25 + .75 * (t - T1) / (TS - T1)
    if t < TL: return .35 + .3 * (t - TS) / (TL - TS)
    return 1.1
END = TE - 4   # the last chord rings from here
t = 0.
while t < END - 1e-6:
    c = chord(t); k = heat(t)
    for m in c[:3] + (c[0] + 12,):
        for d, p in ((-.0025, -.7), (.0025, .7), (0, 0)): put("pad", t, env(tone(f(m), BAR + .5, 1.2 + 5 * k, d), .25, .5), .035 * (.7 + k * .5), p)
    t += BAR
c = L[2] if ((END - TL) // BAR) % 4 == 2 else chord(END)
for m in (45, 57, 60, 64, 69, 76):
    for d, p in ((-.002, -.7), (.002, .7)): put("pad", END, env(tone(f(m), 4.3, 5, d), .02, 4.), .06, p)
# Plucked sixteenths
pat = [0, 1, 2, 3, 2, 1, 2, 3, 0, 2, 1, 3, 2, 3, 1, 2]
i = 0; t = 0.
while t < END:
    c = chord(t); k = heat(t); n = [c[0], c[1], c[2], c[0] + 12][pat[i % 16]] + 12 + (12 if k > .7 and i % 4 == 3 else 0)
    if (t >= 2 or i % 2 == 0) and (k > .2 or i % 2 == 0):
        d = .32; s = tone(f(n), d, 1.2 + 6 * k, ph=0) * np.exp(-np.arange(int(d * R)) / R * (13 - 5 * k)); put("arp", t, s, .10 * (.55 + .6 * k) * (1.2 if i % 4 == 0 else .85), .55 * np.sin(i * 1.3))
    i += 1; t = i * BEAT / 4
def kick():
    t = np.arange(int(.32 * R)) / R; return np.sin(2 * np.pi * (46 * t + 26 * (1 - np.exp(-t * 32)) / 8)) * np.exp(-t * 9) + .25 * np.exp(-t * 300) * rng.standard_normal(len(t))
def hat(d): t = np.arange(int(.12 * R)) / R; return high(rng.standard_normal(len(t)) * np.exp(-t * d), 7000)
def clap(): t = np.arange(int(.3 * R)) / R; e = np.exp(-t * 16) + sum(np.exp(-np.abs(t - x) * 500) for x in (.008, .018)); return high(low(rng.standard_normal(len(t)) * e, 6500), 900)
def clank(b): t = np.arange(int(.5 * R)) / R; return sum(np.sin(2 * np.pi * b * r * t) * np.exp(-t * q) * g for r, q, g in ((1, 14, 1), (2.76, 18, .7), (5.4, 26, .5), (8.93, 40, .3)))
K, H, HO, CL, C1, C2 = kick(), hat(70), hat(25), clap(), clank(410), clank(620)
kicks = []
i = 0
while i * BEAT / 4 < END:
    t = i * BEAT / 4; s = i % 16; k = heat(t)
    beat = t >= T1 and not TS <= t < TL
    if (beat and s % 4 == 0) or (TS + 2 <= t < TL - 2 and s == 0) or (TL - 4 <= t < TL - .01 and (s % 4 == 0 if t < TL - 2 else s % 2 == 0 if t < TL - 1 else True)): put("drum", t, K, .62 if beat else .4); kicks.append(t)
    if beat and k > .4 and s % 8 == 4: put("drum", t, CL, .20 * min(1, k + .1))
    if beat and k > .33 and s % 4 == 2: put("drum", t, HO, .13 * k, .2)
    if beat and k > .5 and s % 2 == 1: put("drum", t, H, .10 * k, -.3)
    if t >= T1 and t < TL and s in (3, 6, 11): put("fx", t, C1 if s != 6 else C2, .035 + .02 * k, .6 if s == 6 else -.5)
    if t >= T1 and (beat or t < TL):
        if beat and s % 2 == 0: b = chord(t)[3]; d = .24; put("bass", t, env(tone(f(b) if b > 40 else f(b), d, 1.5 + 2.5 * k, ph=0), .004, .06), .30 * min(1, .5 + k * .6))
        elif TS <= t < TL and s == 0: put("bass", t, env(tone(f(chord(t)[3]), BAR, 1.3, ph=0), .05, .5), .25)
    i += 1
# The tune over the launch
tune = [(0, 69, 1.5), (1.5, 72, .5), (2, 74, 1.5), (3.5, 71, .5), (4, 76, 1.5), (5.5, 72, .5), (6, 79, 2), (8, 77, 1.5), (9.5, 76, .5), (10, 74, 1.5), (11.5, 79, .5), (12, 81, 3)]
for a, m, d in tune:
    if TL + a < END:
        for q, p in ((-.003, -.4), (.003, .4), (0, 0)): put("lead", TL + a, env(tone(f(m), d + .25, 4, q), .02, .25), .055, p)
# Risers into the first beat, the silo and the launch, and a hit on each
def riser(d):
    n = int(d * R); x = rng.standard_normal(n); parts = [low(x, h) for h in (300, 900, 2500, 7000)]; u = np.linspace(0, 1, n) * 3; o = np.zeros(n)
    for j in range(4): o += parts[j] * np.clip(1 - np.abs(u - j), 0, 1)
    return o * np.linspace(0, 1, n) ** 2
def boom(): t = np.arange(int(3 * R)) / R; return np.sin(2 * np.pi * (34 * t + 5 * (1 - np.exp(-t * 6)))) * np.exp(-t * 1.6) + low(rng.standard_normal(len(t)), 500) * np.exp(-t * 3) * .6
for at, d, g in ((T1, 2, .10), (TS, 3, .12), (TL, 6, .24)): put("fx", at - d, riser(d), g)
B = boom()
for at, g in ((T1, .3), (TS, .5), (TL, .8), (END, .6)): put("fx", at, B, g)
# The engines
n = int((TE - TL) * R); x = rng.standard_normal((n, 2)); tt = np.arange(n) / R
rum = low(x, 140) * 5 + low(x, 900) * .8; e = np.clip(tt / .5, 0, 1) * np.exp(-np.clip(tt - 4, 0, None) * .38)
i0 = int(TL * R); bus["fx"][i0:i0 + n] += (rum * e[:, None] * .16)[:N - i0]
# Everything but the drums dips a little under each kick
duck = np.ones(N)
for t in kicks: a = int(t * R); m = min(int(.28 * R), N - a); duck[a:a + m] = np.minimum(duck[a:a + m], 1 - .5 * np.exp(-np.arange(m) / R * 13))
# Echoes on the plucks, a room on the lot
ar = bus["arp"]; D = int(BEAT * .75 * R)
for j in range(1, 4): bus["arp"] = bus["arp"] + np.roll(ar[:, ::-1] if j % 2 else ar, D * j, axis=0) * .42 ** j * (np.arange(N) >= D * j)[:, None]
wet = bus["pad"] * .5 + bus["arp"] * .5 + bus["lead"] * .8 + bus["fx"] * .35 + bus["drum"] * .06
M = int(2.4 * R); ir = rng.standard_normal((M, 2)) * np.exp(-np.arange(M) / R * 2.6)[:, None]; ir = high(low(ir, 6000), 200); ir /= np.sqrt((ir ** 2).sum(0))
size = N + M; rev = np.fft.irfft(np.fft.rfft(wet, size, axis=0) * np.fft.rfft(ir, size, axis=0), size, axis=0)[:N]
mix = (bus["pad"] + bus["arp"] + bus["bass"] * 1.0 + bus["lead"] + rev * .5) * duck[:, None] + bus["drum"] + bus["fx"]
mix = high(mix, 28); mix /= np.percentile(np.abs(mix), 99.7); mix = np.tanh(mix * 1.05) * .86
g = np.ones(N); g[:int(.3 * R)] = np.linspace(0, 1, int(.3 * R)); z = int(1.6 * R); e = int(TE * R); g[e - z:e] *= np.linspace(1, 0, z) ** 1.2; g[e:] = 0
mix *= g[:, None]
w = wave.open(out, "wb"); w.setnchannels(2); w.setsampwidth(2); w.setframerate(R); w.writeframes((mix[:e] * 32767).astype("<i2").tobytes()); w.close()
