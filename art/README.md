# The art

The splash picture is ASCII, made byte for byte by:

```bash
python3 art/ascii.py src/ui
```

It writes `src/ui/wolf_art.rs`. The picture is painted in tone first; then, cell by
cell, the tone sets how much ink the cell carries and the character of that
weight whose shape lies closest to the picture is taken. Characters that
terminal fonts join into ligatures are not used.

The wolf head is "Wolf head" by Lorc, from [game-icons.net](https://game-icons.net),
under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). The joint, its
ember and the smoke are drawn by `ascii.py`. The shapes are measured in DejaVu
Sans Mono.
