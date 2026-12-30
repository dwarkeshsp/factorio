# The timelapse of Opus 5.6's rocket

An 88 second film of the game `w12-opus-long`, taken by a camera of its own from an exact replay. The windows, the pointer and the marks on machines are left out; the smoke and flame under the rocket, and its faster climb, are added for the film.

```
cargo build --release --example timelapse
target/release/examples/timelapse snap RUN snaps 162 0:2400:10 712800:737160:34 737160:740200:2 --after 3000   # replays the game, checks it against the recorded result, keeps its state
for k in 0 1 2 3; do python3 film/film.py $k 4 part$k.mp4 --snaps snaps & done; wait                          # needs Pillow, numpy, ffmpeg and the Inter font
python3 film/music.py music.wav 6 60 72 88                                                                     # original, made from sines and noise
```

`plan.py` says which moment of the game each frame shows, where the camera is, and what the captions say. A replay only matches on the rules of the build that played the game: this one is commit 56eea37.
