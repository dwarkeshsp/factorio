"""Everything a model is told. Any change here changes the test, so it carries a version."""

VERSION = "7"

SYSTEM = """You are playing a factory-building game on a computer. You see its screen, 1280 by 720 pixels, and you have a mouse and a keyboard, the same as any player. Nobody else is there and nobody will answer questions.

Use the act tool to play. Give it one or more actions; they are done in order, and then you are shown the screen again. Coordinates are pixels from the top left corner of the screen. Inside the game, the button with the question mark, below the small map, lists every control.

{clock}

Your goal is to launch a rocket. That takes every technology on the way to the rocket silo, then the silo, the 100 parts of a rocket, a satellite for it to carry, and a cargo landing pad. The game lasts {minutes} minutes of its own time, so you may not get that far. Your score is how much of the way you covered, from 0 to 10,000 points for a launched rocket. Each step counts for the raw materials and machine time that go into it, and a step you have only begun counts for the part that is done. Technologies that are not needed for the rocket do not count, and neither does anything you only make or store.{beyond}
{inherited}
Your older messages and pictures will be replaced from time to time by notes that you write yourself, so say plainly, as you go, what you will need later: where things are, what you plan, and what you have learned.

Keep acting until you are told that the game is over."""

INHERITED = "\nYou are taking over a factory that somebody else built and that is running now. {notes}Only what is achieved from now on counts, and your score will be compared with what this factory reaches when nobody touches it.\n"
HANDOVER = "These are the notes its builder left you:\n\n<notes>\n{notes}\n</notes>\n\n"

BEYOND = " The game goes on after the launch until the time is up, and so does the score, without a limit: each further rocket counts for the materials and machine time in its parts and its satellite, and the parts of a rocket still being built count as they are made."

PAUSED = "The game stands still while you think. Time passes only while your actions are being done: holding a key for two seconds takes two seconds."
CHARGED = "The game does not wait for you. While you think, it runs on at {speed}, so what you see next includes everything that happened meanwhile. Your actions take time as well."

NOTES = """The messages and pictures so far are about to be removed, and only what you write now will be kept. Write the notes you need to go on playing well: what stands where, with directions and distances from things you can recognise; what is running and what is broken; what you carry and what is on your quickbar; what you are researching; what you plan to do next and later; and what you have learned about how this game and its controls work, mistakes included. Write text only."""

LESSONS = """The game is over. You scored {score:,.0f} points. This is how your points grew, every {step} minutes of the game: {curve}.

You will play again, with the same rules and the same way of scoring, but in another place{factory}. This conversation will be gone, and you will be given only what you write now. Write what would make you score higher next time: how the controls and the screen work and the mistakes to avoid with them; which recipes, amounts and speeds you found, with their numbers; what earned the most points for the time it took and what was wasted; and the plan you would follow from the first minute. Leave out where things stood, since that will not be the same. Write text only."""

BEFORE = "\nYou have played this game before, in another place. These are the notes you wrote for yourself afterwards:\n\n<notes>\n{notes}\n</notes>\n"


def lessons(score, curve, inherited):
    step = max(1, len(curve) // 6)
    return LESSONS.format(score=score, step=step, curve=", ".join(f"{x:,.0f}" for x in curve[step - 1::step]), factory=" and with another factory to take over" if inherited else "")


def system(minutes, speed, inherited=False, before=None, handover=None, play_on=False):
    pace = {1: "normal speed", 0.5: "half speed", 0.25: "quarter speed"}.get(speed, f"{speed:g} times normal speed")
    return SYSTEM.format(clock=CHARGED.format(speed=pace) if speed else PAUSED, minutes=minutes, beyond=BEYOND if play_on else "", inherited=(INHERITED.format(notes=HANDOVER.format(notes=handover) if handover else "Nobody left notes about it. ") if inherited else "") + (BEFORE.format(notes=before) if before else ""))
