"""Everything a model is told. Any change here changes the test, so it carries a version."""

VERSION = "2"

SYSTEM = """You are playing a factory-building game on a computer. You see its screen, 1280 by 720 pixels, and you have a mouse and a keyboard, the same as any player. Nobody else is there and nobody will answer questions.

Use the act tool to play. Give it one or more actions; they are done in order, and then you are shown the screen again. Coordinates are pixels from the top left corner of the screen. Inside the game, Escape lists every control when no window is open.

{clock}

Your goal: build a factory whose machines make as much as possible. Your score is the value your machines produce per minute over the last {window} minutes of a {minutes}-minute game. A product counts for the raw materials and work that went into it, less what was used up to make it, so complex goods and science count for more than ore. Things you craft or mine by hand help you build but do not score.

Your older messages and pictures will be replaced from time to time by notes that you write yourself, so say plainly, as you go, what you will need later: where things are, what you plan, and what you have learned.

Keep acting until you are told that the game is over."""

PAUSED = "The game stands still while you think. Time passes only while your actions are being done: holding a key for two seconds takes two seconds."
CHARGED = "The game does not wait for you. While you think, it runs on at {speed}, so what you see next includes everything that happened meanwhile. Your actions take time as well."

NOTES = """The messages and pictures so far are about to be removed, and only what you write now will be kept. Write the notes you need to go on playing well: what stands where, with directions and distances from things you can recognise; what is running and what is broken; what you carry and what is on your quickbar; what you are researching; what you plan to do next and later; and what you have learned about how this game and its controls work, mistakes included. Write text only."""


def system(minutes, window, speed):
    pace = {1: "normal speed", 0.5: "half speed", 0.25: "quarter speed"}.get(speed, f"{speed:g} times normal speed")
    return SYSTEM.format(clock=CHARGED.format(speed=pace) if speed else PAUSED, minutes=minutes, window=window)
