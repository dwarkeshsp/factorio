"""Grow a working but tangled factory, for tests that start in the middle of a game.

    python -m millwright.inherit OUT.json --stage green --seed 1

Every product gets its own block of machines, the blocks are scattered about, and belts are threaded between them,
over and under each other, the way a base looks when each need was met as it came up. The result is a plan file:
a list of things to place, then some game hours of running. Any seed gives another factory, and any rules file can
be used, so nobody can have seen one before. What it makes is measured, not assumed.
"""
import argparse
import heapq
import json
import math
import random
from collections import defaultdict
from pathlib import Path

from .rules import Rules
from .worlds import known, needs, prices, variation

N, E, S, W = 0, 1, 2, 3
DX, DY = (0, 1, 0, -1), (-1, 0, 1, 0)
SIZE, WIDE = (190, 150), (250, 200)  # tiles the factory may cover, the second with oil


KIT = {"transport-belt": 200, "underground-belt": 20, "splitter": 10, "inserter": 50, "long-handed-inserter": 10, "small-electric-pole": 50, "assembling-machine-1": 10,
       "electric-mining-drill": 10, "stone-furnace": 10, "iron-plate": 200, "copper-plate": 100, "iron-gear-wheel": 100, "electronic-circuit": 100, "coal": 50}
KNOWN = "electronics steam-power automation-science-pack automation logistics electric-mining-drill fast-inserter steel-processing logistic-science-pack".split()
# How far the last owner got: what the labs use, how much of it a minute, what is known, what is being researched, what the player carries, and how long it has been running.
STAGES = {
    "green": dict(packs=["automation-science-pack", "logistic-science-pack"], rate=30, research=KNOWN, select="automation-2", carry=KIT, warm=60),
    "blue": dict(packs=["automation-science-pack", "logistic-science-pack", "chemical-science-pack"], rate=15, select="logistics-2", warm=45,
                 research=[*KNOWN, *"automation-2 radar engine fluid-handling oil-gathering oil-processing flammables sulfur-processing plastics advanced-circuit chemical-science-pack advanced-material-processing electric-energy-distribution-1".split()],
                 carry={**KIT, "pipe": 100, "pipe-to-ground": 20, "steel-plate": 50, "pumpjack": 2, "oil-refinery": 1, "chemical-plant": 4}),
}


class Stuck(Exception):
    """This arrangement cannot be wired up; try another."""


class Block:
    """Machines in a row with their belts, drawn around its own origin. Ports are where belts from elsewhere arrive and leave."""

    def __init__(self, makes, rate):
        self.makes, self.rate = makes, rate
        self.things, self.ins, self.out, self.poles = [], [], None, []  # ins: (item, x, y, direction of the last tile)
        self.keep = set()  # tiles that must stay empty
        self.terrain = []

    def put(self, id, x, y, dir=0, w=1, h=1, **more):
        self.things.append(dict(id=id, x=x, y=y, dir=dir, w=w, h=h, **more))

    def belt(self, x0, x1, y, ends=True):
        if ends:  # nothing may stand where it would spill over
            self.keep.add((x1 + 1, y))
        for x in range(x0, x1 + 1):
            self.put("transport-belt", x, y, E)

    def pole(self, x, y):
        self.put("small-electric-pole", x, y)
        self.poles.append((x, y))

    def tiles(self):
        t = {(a["x"] + i, a["y"] + j) for a in self.things for i in range(a["w"]) for j in range(a["h"])} | self.keep
        return t | {(x + i, y + j) for _, x, y, w, h, _ in self.terrain for i in range(w) for j in range(h)}

    def move(self, dx, dy):
        for a in self.things:
            a["x"] += dx
            a["y"] += dy
        self.ins = [(i, x + dx, y + dy, d) for i, x, y, d in self.ins]
        self.out = self.out and (self.out[0] + dx, self.out[1] + dy, self.out[2])
        self.poles = [(x + dx, y + dy) for x, y in self.poles]
        self.keep = {(x + dx, y + dy) for x, y in self.keep}
        self.terrain = [(k, x + dx, y + dy, w, h, n) for k, x, y, w, h, n in self.terrain]

    def two_lanes(self, x, y, a, b, up=1, down=1):
        """A belt starting at (x, y) with item a on one lane and b on the other: each is fed in from its own side."""
        for k in range(1, up + 1):
            self.put("transport-belt", x, y - k, S)
        for k in range(1, down + 1):
            self.put("transport-belt", x, y + k, N)
        self.ins += [(a, x, y - up - 1, S), (b, x, y + down + 1, N)]


INSERTER = 0.8  # items a second


def limit(rules, item):
    """Items a second one block may be asked for, so that common things come from several smaller blocks."""
    r = rules.recipes.get(item)
    return 5.0 if not r else 4.0 if r.category == "smelt" else 3.0


def row(rules, item, rate, machine, packs=()):
    """Assemblers or labs in a row, with up to three input belts."""
    r = rules.recipes[item] if item else None
    need = r.ingredients if r else {k: 1 for k in packs}
    kinds = list(need)
    if len(kinds) > 5:
        raise Stuck(f"{item} needs {len(kinds)} things; rows take five")
    m = rules.entities[machine]
    speed = m["speed_pm"] / 1000
    if r:
        each = min(speed / r.seconds, INSERTER / r.products[item], *(INSERTER / n for n in need.values())) * r.products[item]
    else:
        each = speed / 30  # most technologies take 30 seconds a pack
    n = max(1, math.ceil(rate / each - 0.05))
    b = Block(item, rate)
    far, low = (kinds[1:3], kinds[3:]) if len(kinds) > 2 else ([], [])
    near = kinds if len(kinds) <= 2 else kinds[:1]
    end = 3 * n - 1
    b.belt(-1, end, 1)
    if len(near) == 2:
        b.two_lanes(-2, 1, *near)
        b.belt(-2, -2, 1, False)
    elif far:
        b.put("transport-belt", -1, 2, N)  # comes in from below, clear of the far belt
        b.ins.append((near[0], -1, 3, N))
    else:
        b.ins.append((near[0], -2, 1, E))
    if far:
        b.belt(-2, end, 0)
        if len(far) == 2:
            b.two_lanes(-2, 0, *far, down=2)
        else:
            b.ins.append((far[0], -3, 0, E))
    if low:
        b.belt(-2, end, 8)
        if len(low) == 2:
            b.two_lanes(-2, 8, *low)
        else:
            b.ins.append((low[0], -3, 8, E))
    for i in range(n):
        x = 3 * i
        b.put(machine, x, 3, w=3, h=3, **({"recipe": item} if item else {}))
        b.put("inserter", x, 2, S)
        if far:
            b.put("long-handed-inserter", x + 1, 2, S)
        if low:
            b.put("long-handed-inserter", x, 6, N)
        if item:
            b.put("inserter", x + 1, 6, S)
        if i % 2 == 0:
            b.pole(x + 2, 2)
            b.pole(x + 2, 6)
    if item:
        b.belt(1, end + 1, 7, False)
        b.out = (end + 1, 7, E)
    return b


def smelter(rules, item, rate, machine):
    r = rules.recipes[item]
    (ore, k), = r.ingredients.items()
    n = max(1, math.ceil(rate / (rules.entities[machine]["speed_pm"] / 1000 / r.seconds) - 0.05))
    b = Block(item, rate)
    end = 2 * n - 1
    b.belt(-2, end, 1)
    b.two_lanes(-2, 1, ore, "coal")
    for i in range(n):
        b.put(machine, 2 * i, 3, w=2, h=2)
        b.put("inserter", 2 * i, 2, S)
        b.put("inserter", 2 * i, 5, S)
        if i % 2 == 0:
            b.pole(2 * i + 1, 2)
            b.pole(2 * i + 1, 5)
    b.belt(0, end + 1, 6, False)
    b.out = (end + 1, 6, E)
    b.coal = n * rules.entities[machine]["power_w"] / 4e6
    return b


def mine(rules, item, rate, rng, richness):
    each = rules.entities["electric-mining-drill"]["speed_pm"] / 1000
    n = max(2, math.ceil(rate / each))
    cols = math.ceil(n / 2)
    b = Block(item, rate)
    x = 0
    for c in range(cols):
        b.put("electric-mining-drill", x, 0, S, 3, 3)
        if 2 * c + 1 < n:
            b.put("electric-mining-drill", x, 4, N, 3, 3)
        x += 3
        if c % 2 == 0:
            b.pole(x, 2)
            x += 1
    b.belt(1, x, 3, False)
    b.out = (x, 3, E)
    for y in range(-2, 9):  # a ragged field, a little larger than the drills on it
        edge = 2 + (y in (-2, 8)) * 3
        a, z = -rng.randint(0, 3) + edge - 2, x + rng.randint(0, 3) - edge
        b.terrain.append((item, a, y, max(4, z - a), 1, richness + rng.randint(0, 200)))
    return b


def power(rules, watts):
    n = max(1, math.ceil(watts / (2 * rules.entities["steam-engine"]["power_w"])))
    b = Block(None, 0)
    b.terrain.append(("water", -9, -2, 8, 8, 0))
    b.put("offshore-pump", -2, 1, E, 2, 1)
    for i in range(n):
        x = 4 * i
        b.put("boiler", x, 0, N, 3, 2, fill={"coal": 50})
        b.put("steam-engine", x, -5, N, 3, 5)
        b.put("steam-engine", x, -10, N, 3, 5)
        b.put("burner-inserter", x + 1, 2, N, fill={"coal": 2})
        if i < n - 1 or n == 1:
            if n > 1:
                b.put("pipe", x + 3, 1)
            b.pole(x + 3, -6)
    b.belt(0, 4 * n - 2, 3)
    b.ins.append(("coal", -1, 3, E))
    b.coal = n * rules.entities["boiler"]["power_w"] / 4e6
    return b


def works(rules, item, rate, rng):
    """Chemical plants with their own oil wells, refineries and water, so that no pipe has to leave the block.

    From the top: wells, a crude oil pipe, refineries, a water pipe if the recipe wants one, a gas pipe, the plants, then the
    belt that takes the product away and the one that brings what is solid."""
    r = rules.recipes[item]
    fluids = [k for k in r.ingredients if k in rules.fluids]
    solids = [k for k in r.ingredients if k not in rules.fluids]
    if set(fluids) - {"petroleum-gas", "water"} or "petroleum-gas" not in fluids or not solids and len(fluids) < 2 or len(solids) > 2:
        raise Stuck(f"no works for {item}")
    b = Block(item, rate)
    n = max(1, math.ceil(rate / (rules.entities["chemical-plant"]["speed_pm"] / 1000 / r.seconds * r.products[item]) - 0.05))
    oil = rules.recipes["basic-oil-processing"]
    per = oil.products["petroleum-gas"] / oil.seconds
    gas = rate / r.products[item] * r.ingredients["petroleum-gas"]
    refineries = max(1, math.ceil(gas / per - 0.05))
    crude = refineries * oil.ingredients["crude-oil"] / oil.seconds * min(1, gas / per / refineries)
    end = 3 * n - 1
    pipe = lambda x0, x1, y: [b.put("pipe", x, y) for x in range(x0, x1 + 1)]
    level = {"petroleum-gas": 1, "water": -1}
    for i in range(n):
        x = 3 * i
        b.put("chemical-plant", x, 3, w=3, h=3, recipe=item)
        for k, f in enumerate(fluids):
            if level[f] == 1:
                b.put("pipe", x + 2 * k, 2)
            else:
                b.put("pipe-to-ground", x + 2 * k, 2, S)
                b.put("pipe-to-ground", x + 2 * k, 0, N)
        b.put("inserter", x, 6, S)
        if solids:
            b.put("long-handed-inserter", x + 1, 6, N)
        b.pole(x + 2, 6)
    if "water" in fluids:
        pipe(0, end, -1)
        b.terrain.append(("water", -9, -4, 8, 8, 0))
        b.put("offshore-pump", -2, -1, E, 2, 1)
    shift = 1 if level[fluids[0]] != 1 else 0  # keep clear of the columns where water goes down
    pipe(0, max(end, 6 * (refineries - 1) + shift), 1)
    for j in range(refineries):
        x = 6 * j + shift
        b.put("oil-refinery", x, -8, S, 5, 5, recipe="basic-oil-processing")
        b.put("pipe-to-ground", x, -3, N)
        b.put("pipe-to-ground", x, 0, S)
        b.pole(x + 5, -6)
    x, last = 0, 0
    for _ in range(max(1, math.ceil(crude / rules.entities["pumpjack"]["rate"]))):
        up = rng.randint(0, 4)
        b.terrain.append(("crude-oil", x + 1, -11 - up, 1, 1, 300 * rng.randint(100, 150)))
        b.put("pumpjack", x, -12 - up, S, 3, 3)
        for y in range(-9 - up, -9):
            b.put("pipe", x, y)
        b.pole(x + 3, -11 - up)
        last = x
        x += rng.randint(4, 6)
    pipe(0, max(last, 6 * (refineries - 1) + shift + 1), -9)
    b.belt(0, end + 1, 7, False)
    b.out = (end + 1, 7, E)
    if solids:
        b.belt(-2, end, 8)
        if len(solids) == 2:
            b.two_lanes(-2, 8, *solids)
        else:
            b.ins.append((solids[0], -3, 8, E))
    b.coal = rate / r.products[item] * r.ingredients.get("coal", 0)
    return b


def bunches(poles):
    """Poles of one block, in groups that are already within reach of each other."""
    left, out = set(poles), []
    while left:
        group, todo = set(), [left.pop()]
        while todo:
            p = todo.pop()
            group.add(p)
            near = {q for q in left if (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 <= 56}
            left -= near
            todo += near
        out.append(group)
    return out


def splits(b, k):
    """Give a block k ways out, with a splitter for each beyond the first. Returns where the belts leave."""
    x, y, _ = b.out
    ways = []
    for j in range(k - 1):
        b.keep.add((x + 1, y + 1))
        b.put("splitter", x + 1, y, E, 1, 2)
        b.put("transport-belt", x + 2, y, E)
        b.put("transport-belt", x + 2, y + 1, S)
        ways.append((x + 2, y + 1, S))
        x += 2
    return ways + [(x, y, E)]


class Ground:
    """What is taken, and paths through what is left."""

    def __init__(self, w, h):
        self.w, self.h, self.taken, self.under = w, h, set(), {}

    def free(self, x, y):
        return 0 <= x < self.w and 0 <= y < self.h and (x, y) not in self.taken

    def route(self, start, goal, rng, reach):
        """Cheapest belt from the tile after `start` to `goal` (both x, y, direction), going under others where that helps."""
        x, y, d = start
        gx, gy, gd = goal
        first = (x + DX[d], y + DY[d], d)
        rough = {}
        far = lambda x, y: abs(x - gx) + abs(y - gy)
        heap, best, back, tie = [(far(first[0], first[1]), 0, 0, first)], {first: 0}, {}, 0
        if not self.free(first[0], first[1]):
            raise Stuck("blocked at the way out")
        # A state is a tile and the direction in which its items arrived; laying a belt there decides where they go next.
        while heap:
            _, c, _, (x, y, d) = heapq.heappop(heap)
            if c > best[(x, y, d)]:
                continue
            if (x, y) == (gx, gy):
                if d == (gd + 2) % 4:
                    continue
                path = [("belt", x, y, gd)]
                s = (x, y, d)
                while s in back:
                    p, how = back[s]
                    if how == "belt":
                        path.append(("belt", p[0], p[1], s[2]))
                    else:
                        path += [("exit", s[0] - DX[s[2]], s[1] - DY[s[2]], s[2]), ("entry", p[0], p[1], s[2])]
                    s = p
                return path[::-1]
            for t in range(4):
                if t == (d + 2) % 4:
                    continue
                nx, ny = x + DX[t], y + DY[t]
                if self.free(nx, ny):
                    r = rough.setdefault((nx, ny), rng.random() * 0.6)
                    self._go(heap, best, back, (x, y, d), (nx, ny, t), c + 1 + r + (t != d) * 0.5, "belt", far)
                if t != d:
                    continue  # an underground belt is entered from behind
                for k in range(2, reach + 1):
                    ex, ey = x + DX[t] * k, y + DY[t] * k
                    if self.free(ex, ey) and self.free(ex + DX[t], ey + DY[t]) and (ex, ey) != (gx, gy) and not self._crossed(x, y, t, k):
                        self._go(heap, best, back, (x, y, d), (ex + DX[t], ey + DY[t], t), c + k + 4, "under", far)
        raise Stuck("no way through")

    def _go(self, heap, best, back, a, b, c, how, far):
        if c < best.get(b, 1e9):
            best[b], back[b] = c, (a, how)
            heapq.heappush(heap, (c + far(b[0], b[1]), c, len(back), b))

    def _crossed(self, x, y, t, k):
        """Would this underground pair with, or sit inside, another along the same line?"""
        return any(self.under.get((x + DX[t] * i, y + DY[t] * i, t % 2)) for i in range(-1, k + 2))


def lay(path, block):
    """Belt pieces along a path, into the list of things to place."""
    for how, x, y, d in path:
        block.append(dict(id="transport-belt" if how == "belt" else "underground-belt", x=x, y=y, dir=d, w=1, h=1, **({"exit": True} if how == "exit" else {})))


def attempt(rules, packs, rate, rng, furnace, assembler, richness, size):
    # What is needed, from the labs back to the ore; each block that wants something is given one maker of it.
    blocks, wants = [], defaultdict(list)  # item: [(block, index of its way in, items a second)]

    def add(b, crafts=None):
        blocks.append(b)
        for i, (item, *_) in enumerate(b.ins):
            wants[item].append((b, i, b.coal if item == "coal" and hasattr(b, "coal") else crafts[item]))

    add(row(rules, None, rate, "lab", packs), {p: rate for p in packs})
    links = []  # (maker, its way out, user, its way in)
    for item in rules.order(packs):
        if item == "coal":
            continue
        users = wants.pop(item, [])
        rng.shuffle(users)
        while users:
            group, total = [], 0
            while users and (not group or total + users[-1][2] <= limit(rules, item)):
                group.append(users.pop())
                total += group[-1][2]
            r = rules.recipes.get(item)
            if not r:
                b = mine(rules, item, total * 1.1, rng, richness)
                blocks.append(b)
            else:
                b = (smelter(rules, item, total, furnace) if r.category == "smelt" else works(rules, item, total, rng) if r.category == "chem" else row(rules, item, total, assembler))
                add(b, {k: total * n / r.products[item] for k, n in r.ingredients.items()})
            links.append((b, group))
    watts = sum(rules.watts(t["id"]) for b in blocks for t in b.things) * 1.3
    coal = [b for b in blocks if any(i == "coal" for i, *_ in b.ins)]
    add(power(rules, watts))
    users = wants.pop("coal")[::-1]  # the power plant first, for it gets the largest share while the belts are filling
    b = mine(rules, "coal", sum(u[2] for u in users) * 1.2, rng, richness)
    blocks.append(b)
    links.append((b, users))
    if wants:
        raise Stuck(f"nothing makes {list(wants)}")
    ways = {id(b): splits(b, len(users)) for b, users in links}

    # Put the blocks down: each where it is near what it is joined to, but not too tidily.
    g = Ground(*size)
    near = defaultdict(list)
    for b, users in links:
        for u, *_ in users:
            near[id(b)].append(u)
            near[id(u)].append(b)
    at = {}
    for b in sorted(blocks, key=lambda b: -len(b.tiles()) + rng.random() * 40):
        shape = b.tiles()
        x0, y0 = min(x for x, _ in shape), min(y for _, y in shape)
        w, h = max(x for x, _ in shape) - x0 + 1, max(y for _, y in shape) - y0 + 1
        spots = []
        for _ in range(400):
            px, py = rng.randint(5, size[0] - w - 5), rng.randint(5, size[1] - h - 5)
            if all(px + w + 4 <= a or a + c + 4 <= px or py + h + 4 <= e or e + f + 4 <= py for a, e, c, f in at.values()):
                pull = sum(abs(px + w / 2 - a - c / 2) + abs(py + h / 2 - e - f / 2) for u in near[id(b)] if id(u) in at for a, e, c, f in [at[id(u)]])
                centre = abs(px + w / 2 - size[0] / 2) + abs(py + h / 2 - size[1] / 2)
                spots.append((pull + 0.5 * centre + rng.random() * 25, px, py))
        if not spots:
            raise Stuck("no room")
        _, px, py = min(spots)
        at[id(b)] = (px, py, w, h)
        ways[id(b)] = [(x + px - x0, y + py - y0, d) for x, y, d in ways.get(id(b), [])]
        b.move(px - x0, py - y0)
        g.taken |= b.tiles()

    things = [t for b in blocks for t in b.things]
    jobs = []
    for b, users in links:
        for (u, i, _), way in zip(users, ways[id(b)]):
            _, x, y, d = u.ins[i]
            jobs.append((way, (x, y, d)))
    ends = {(x, y) for _, (x, y, _) in jobs} | {(x + DX[d], y + DY[d]) for (x, y, d), _ in jobs}
    if len(ends) < 2 * len(jobs) or ends & g.taken:
        raise Stuck("ways in and out collide")
    jobs.sort(key=lambda j: abs(j[0][0] - j[1][0]) + abs(j[0][1] - j[1][1]))
    reach = rules.entities["underground-belt"]["range"]
    for way, goal in jobs:
        mine_ = {goal[:2], (way[0] + DX[way[2]], way[1] + DY[way[2]])}
        g.taken |= ends - mine_
        g.taken -= mine_
        path = g.route(way, goal, rng, reach)
        if len({p[1:3] for p in path}) < len(path):
            raise Stuck("a belt runs into itself")
        ends -= mine_
        for how, x, y, d in path:
            g.taken.add((x, y))
        for (a, x, y, d), (c, x2, y2, _) in zip(path, path[1:]):
            if a == "entry":
                for k in range(abs(x2 - x) + abs(y2 - y) + 1):
                    g.under[(x + DX[d] * k, y + DY[d] * k, d % 2)] = True
        lay(path, things)

    # One power network: string poles from what is joined to the nearest that is not.
    groups = [q for b in blocks for q in bunches(b.poles)]
    joined = groups.pop(0)
    steps = [(dx, dy) for dx in range(-7, 8) for dy in range(-7, 8) if 9 <= dx * dx + dy * dy <= 56]
    while groups:
        seen, layer, found = {p: None for p in joined}, sorted(joined), None
        goal = {(p[0] + dx, p[1] + dy): (i, p) for i, q in enumerate(groups) for p in sorted(q) for dx, dy in [(0, 0), *steps]}
        while layer and not found:
            following = []
            for p in layer:
                if p in goal:
                    found = p
                    break
                for dx, dy in steps:
                    q = (p[0] + dx, p[1] + dy)
                    if q not in seen and g.free(*q):
                        seen[q] = p
                        following.append(q)
            rng.shuffle(following)
            layer = following
        if not found:
            raise Stuck("no way for power")
        i = goal[found][0]
        while seen[found] is not None:
            things.append(dict(id="small-electric-pole", x=found[0], y=found[1], dir=0, w=1, h=1))
            g.taken.add(found)
            joined.add(found)
            found = seen[found]
        joined |= groups.pop(i)
    return blocks, things, g


def grow(rules, packs, rate, seed, furnace="stone-furnace", assembler="assembling-machine-1", richness=3000, tries=60, size=SIZE):
    """Lists of terrain and of things to place, in tiles from the factory's own corner, and a free tile to stand on."""
    why = []
    for k in range(tries):
        rng = random.Random(f"{seed}-{k}")
        try:
            blocks, things, g = attempt(rules, packs, rate / 60, rng, furnace, assembler, richness, size)
        except Stuck as e:
            why.append(str(e))
            continue
        terrain = [t for b in blocks for t in b.terrain]
        lab = next(t for t in things if t["id"] == "lab")
        stand = min(((x, y) for x in range(size[0]) for y in range(size[1]) if g.free(x, y)), key=lambda p: abs(p[0] - lab["x"]) + abs(p[1] - lab["y"]))
        return terrain, things, stand
    raise Stuck(f"no arrangement found in {tries} tries: {sorted(set(why))}")


def plan(rules, packs, rate, seed, corner, warm_minutes=60, research=(), select=None, carry=None, **kw):
    size = WIDE if any(i in rules.fluids for i in rules.order(packs)) else SIZE
    terrain, things, stand = grow(rules, packs, rate, seed, size=size, **kw)
    cx, cy = corner
    s = [dict(do="clear", x=cx - 4, y=cy - 4, w=size[0] + 8, h=size[1] + 8), dict(do="research", ids=list(research))]
    for k, x, y, w, h, n in terrain:
        s.append(dict(do="water", x=x + cx, y=y + cy, w=w, h=h) if k == "water" else dict(do="ore", item=k, x=x + cx, y=y + cy, w=w, h=h, n=n))
    for t in things:
        s.append(dict(do="place", x=t["x"] + cx, y=t["y"] + cy, **{k: v for k, v in t.items() if k in ("id", "dir", "recipe", "fill", "exit")}))
    if size == SIZE:
        s += oil_field(size, corner, seed)
    s += [dict(do="chart", x=min(cx + x, cx + size[0]), y=min(cy + y, cy + size[1])) for x in range(0, size[0] + 100, 100) for y in range(0, size[1] + 100, 100)]
    s += [dict(do="carry", items=carry or {}), dict(do="stand", x=stand[0] + cx, y=stand[1] + cy)]
    if select:
        s.append(dict(do="select", tech=select))
    return {"setup": s + [dict(do="run", ticks=warm_minutes * 3600), dict(do="reset_stats")]}


def oil_field(size, corner, seed):
    """Six wells just outside the factory, on the map but untouched: what the factory has to grow into next."""
    rng = random.Random(f"oil-{seed}")
    w, h, room = size[0] + 8, size[1] + 8, 26
    side, x0, y0 = rng.randrange(4), corner[0] - 4, corner[1] - 4
    x, y = [(x0 + rng.randrange(w - room), y0 - room), (x0 + w, y0 + rng.randrange(h - room)), (x0 + rng.randrange(w - room), y0 + h), (x0 - room, y0 + rng.randrange(h - room))][side]
    spots = rng.sample([(x + 4 + 8 * i, y + 4 + 8 * j) for i in range(3) for j in range(3)], 6)
    wells = [dict(do="ore", item="crude-oil", x=a + rng.randint(-1, 1), y=b + rng.randint(-1, 1), w=1, h=1, n=300 * rng.randint(120, 200)) for a, b in spots]
    return [dict(do="clear", x=x, y=y, w=room, h=room), *wells, dict(do="chart", x=x + room // 2, y=y + room // 2)]


def shifts(rules, packs, seed, minutes):
    """Things that happen to a grown factory, at even distances through a game: two that nobody announces, an ore field
    that runs dry, and a recipe that changes for good, with a notice on the screen. These four come round again in a
    longer game, once for every hundred minutes, with another ore and another recipe each time. Halfway through a longer
    game comes the worst: the coal mine loses its power pole, and unless somebody notices, everything goes dark."""
    rng = random.Random(f"shifts-{seed}")
    rounds = max(1, minutes // 100)
    dry, changed, out = set(), set(), []
    for _ in range(rounds):
        made = [i for i in rules.order(packs) if i in rules.recipes and rules.recipes[i].category == "craft" and i not in packs]
        dug = [i for i in rules.order(packs) if i not in rules.recipes and i not in rules.fluids and i != "coal"]
        item = rng.choice([i for i in made if i not in changed and sum(i in rules.recipes[k].ingredients for k in [*made, *packs]) > 1] or [i for i in made if i not in changed])
        rules, new, say = another(rules, item, made, rng)
        ore = rng.choice([i for i in dug if i not in dry] or dug)
        dry.add(ore)
        changed.add(item)
        out += [("fault", {"do": "turn"}, None), ("dry field", {"do": "exhaust", "item": ore, "leave": 8}, None),
                ("new recipe", {"do": "rules", "patch": {"recipes": {item: new}}}, say), ("gap", {"do": "gap"}, None)]
    if rounds > 1:
        out.insert(len(out) // 2, ("lost pole", {"do": "unplug"}, None))
    return [dict(name=n, when={"tick": round(minutes * 3600 * (i + 1) / (len(out) + 2))}, change=c, **({"say": s} if s else {})) for i, (n, c, s) in enumerate(out)]


def another(rules, item, made, rng):
    """Another recipe for an item: the rules with it, what changed, and the notice that says so."""
    old = next(r for r in rules.raw["recipes"] if r["id"] == item)
    price, have = prices(rules), known(rules)[item]
    usable = [k for k in [*made, "iron-plate", "copper-plate", "stone-brick"] if k in have and k != item and k not in old["ingredients"] and item not in needs(rules, k)]
    new = next(v for v in (variation(old, rules, rng, usable, price, price) for _ in range(999)) if set(v["ingredients"]) != set(old["ingredients"]))
    name = lambda i: rules.items[i]["name"].lower()
    n = sum(new["products"].values())
    say = f"The recipe for {name(item)} has changed for good. Making {n} now takes " + " and ".join(f"{k} {name(i)}" for i, k in new["ingredients"].items()) + f", and {new['time_ms'] / 1000:g} seconds of work. Machines set to this recipe follow the new one from now on."
    raw = {**rules.raw, "recipes": [new if r["id"] == item else r for r in rules.raw["recipes"]]}
    return Rules(raw), {k: new[k] for k in ("ingredients", "products", "time_ms")}, say


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("out")
    a.add_argument("--rules")
    a.add_argument("--seed", type=int, default=1)
    a.add_argument("--stage", choices=STAGES, default="green", help="green: red and green science. blue: oil, plastics and engines as well")
    a.add_argument("--rate", type=float, help="packs of each kind a minute the factory is laid out for")
    a.add_argument("--warm", type=int, help="game minutes it has been running")
    a.add_argument("--shifts", type=int, default=0, metavar="MINUTES", help="add shifts, spread over a game of this length: four, or four for every hundred minutes")
    a = a.parse_args()
    rules = Rules(a.rules)
    t = STAGES[a.stage]
    p = plan(rules, t["packs"], a.rate or t["rate"], a.seed, (160, 180), t["warm"] if a.warm is None else a.warm, t["research"], t["select"], t["carry"])
    if a.shifts:
        p["shifts"] = shifts(rules, t["packs"], a.seed, a.shifts)
    Path(a.out).write_text(json.dumps(p))
    print(f"{sum(s['do'] == 'place' for s in p['setup'])} things placed")


if __name__ == "__main__":
    main()
