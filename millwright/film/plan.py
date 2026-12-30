"""What each frame of the film shows: which moment of the game, and where the camera is."""
import json, bisect, math
FPS = 60
def key_path(keys, n):
    """Smooth way through (second, x, y, pixels a tile); the zoom is eased in its logarithm."""
    t = [k[0] * FPS for k in keys]; V = [[k[1] for k in keys], [k[2] for k in keys], [math.log(k[3]) for k in keys]]
    out = []
    # Monotone cubic, so the camera never swings past a key.
    M = []
    for v in V:
        d = [(v[i + 1] - v[i]) / (t[i + 1] - t[i]) for i in range(len(t) - 1)]
        m = [0.] + [0. if d[i - 1] * d[i] <= 0 else 2 * d[i - 1] * d[i] / (d[i - 1] + d[i]) for i in range(1, len(d))] + [0.]
        M.append(m)
    for f in range(n):
        i = min(max(bisect.bisect_right(t, f) - 1, 0), len(t) - 2); h = t[i + 1] - t[i]; s = min(max((f - t[i]) / h, 0), 1)
        r = []
        for v, m in zip(V, M): r.append((2 * s**3 - 3 * s**2 + 1) * v[i] + (s**3 - 2 * s**2 + s) * h * m[i] + (-2 * s**3 + 3 * s**2) * v[i + 1] + (s**3 - s**2) * h * m[i + 1])
        out.append((r[0], r[1], math.exp(r[2])))
    return out
TITLE, SILO, LAUNCH, END = 4, 60, 72, 88
def ticks():
    a = [min(10 * i, 2390) for i in range(1, 241)]                             # 10 times real speed
    b = [162 * (15 + i) for i in range(2335)]                         # 162 times
    c = [162 * (2350 + 2 * i) for i in range(1025)]                   # 324 times
    d = [712800 + 34 * i for i in range(717)]; d = [d[0]] * 0 + d     # 34 times
    e = [737160 + 2 * i for i in range(END * FPS - 240 - 2335 - 1025 - 717)]
    speed = [10] * 240 + [162] * 2335 + [324] * 1025 + [34] * 717 + [2] * len(e)
    return a + b + c + d + e, speed
KEYS = [(0, 283.5, 240, 32), (2, 283.5, 241.5, 28), (6.3, 230, 325, 8), (8.2, 220, 310, 8.4), (10.5, 300, 285, 5.1), (12.6, 200, 325, 8.6), (15.9, 150, 438, 6.8), (19.3, 184, 256, 9.4), (22, 232, 300, 7.4), (24.4, 225, 330, 10), (26.8, 213, 304, 12.5), (29.4, 220, 272, 10),
        (33.4, 172, 362, 8.6), (36.4, 226, 312, 11), (38.2, 246, 346, 9.6), (40.8, 226, 268, 11), (43, 250, 320, 6.2), (50, 272, 312, 5.1), (57.5, 270, 313, 5.1), (62.3, 258.5, 325, 18), (70.5, 259.5, 323, 36), (72.6, 259.5, 322.5, 36), (75.5, 259.5, 315, 24), (80, 262, 304, 11), (88, 276, 322, 4.6)]
def second(minute):
    """The second of the film at which the game reaches this minute."""
    T = ticks()[0]; return bisect.bisect_left(T, minute * 3600) / FPS
CRF = 19
CARD = 82.5
W_, G_, S_ = (255, 255, 255, 255), (255, 200, 92, 255), (226, 226, 218, 255)
TITLE_CARD = [(470, "big", "Claude Opus 5.6 builds a rocket", W_), (552, "sub", "It takes over a working factory of 3,175 pieces. One goal: launch.", S_), (606, "small", "Mouse, keyboard and screenshots only", G_)]
END_CARD = [(420, "big", "Launched after 3 hours 24 minutes", W_), (505, "sub", "{built} pieces standing, up from 3,175", S_), (556, "sub", "3,244 turns of looking at the screen and acting", S_), (640, "small", "Game time. Drawn from an exact replay of the run, with smoke and flame added at launch", G_)]
# (game minute, seconds later, seconds shown, title, note)
CAPTIONS = [
    (4.5, 0, 3.4, "More iron, more copper", "New mines and smelters down the west side"),
    (16.4, 0, 3.0, "Second power plant", "Far to the east, beside a lake. Minute 16"),
    (31.0, 0, 3.0, "A new oil field", "Six pumpjacks in the southwest. Minute 31"),
    (59.3, 0, 3.0, "Electric furnaces", "Minute 59. Needed for purple science"),
    (86.7, 0, 3.0, "Purple science", "Minute 87. Made from rails, electric furnaces and productivity modules"),
    (98.0, 0, 3.0, "Yellow science", "Minute 98. The last of the five science packs"),
    (148.0, 0, 3.6, "Researching the rocket silo", "The last and longest research, 52 minutes"),
    (198.77, 0, 3.4, "Rocket silo placed", "Minute 199. Now it needs 100 rocket parts"),
    (204.2, 0, 3.8, "“Rocket ready. Load the satellite and launch.”", "Opus 5.6, on its last turn"),
]
def night(f): return 45 if f < SILO * FPS else 60
