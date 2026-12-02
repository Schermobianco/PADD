# The story of PADD WS

PADD WS is whitescreen's paddle tournament: WS stands for *whitescreen*, the author's nickname. The
game tells its story like a 90s arcade game: shouted rivalries, exclamation marks, "THE ULTIMATE
TOURNAMENT!". Then the last line deflates it all with a joke.

The story is on PC, in the browser, on the MiSTer and on the Commodore 64. On the C64 the
illustrations are multicolor bitmaps, still, coming in and out by cells; the opponent card is on a
black background (the C64 has no backdrops) and on all four cartridges these screens are
horizontal.

## The setting

Somewhere in deep space floats a slab of glass, the tournament's playing field. Nobody knows who
built it. Alien crowds come from every galaxy and watch from the spaceship stands.

Every challenger plays at home: at each level the glass jumps into the opponent's sky. That is why
the background changes, and every background tells what its owner does for a living.

The tournament is run by OMEGA, the ultimate machine. It keeps the score, calls the balls and draws
the field: the pen of the laser field is OMEGA's. It has watched every match ever played and learned
to play like anyone. The prize is **THE GLASS CUP**, made of the same glass as the field.

## The characters

| | Job and sky | Line |
|---|---|---|
| **ARCADE** | Fixes arcade cabinets across the galaxy, paid in coins. Always on the road: the stars scroll by. | I'VE GOT COINS FOR EVERY CONTINUE! / ...AND A HOLE IN MY POCKET. |
| **TWIST** | Courier who delivers parcels through wormholes. Comes from the spiral galaxy. | I CAN BEND SPACE ITSELF! / I STILL CAN'T FOLD A MAP. |
| **HAMMER** | Breaks asteroids: the red belt. | MY SHOTS CAN SPLIT A PLANET! / ...MOSTLY SMALL ONES. |
| **TITAN** | Tows moons for planets that want a new one: the orange giant. | I MOVED A MOON ALL BY MYSELF! / IT ONLY TOOK ELEVEN YEARS. |
| **BLASTER** | Sergeant of the green fleet, which came along to cheer. | MY FLEET HAS NEVER LOST A BATTLE! / IT HAS NEVER FOUND ONE, EITHER. |
| **RUSH** | Hyperspace racer: the light streaks. | I BROKE THE SPEED OF LIGHT! / I'M STILL PAYING THE FINE. |
| **GUARDIAN** | Keeper of the glass: the hexagon shield protects the slab. The last wall of the ladder. | NOTHING GETS PAST MY WALL! / LUNCH BREAK IS FROM 12 TO 1. |
| **OMEGA** | Runs the tournament from inside the machine: the static and the glitches. "IT BECOMES THEM ALL". | FOOLISH PLAYER! I AM ALL OF THEM! / PREPARE TO BE DELETED! |

The ladder has all seven opponents, so you also meet your own character. That one is a copy built
by OMEGA: "OMEGA MADE A COPY OF YOU! / IT EVEN COPIED YOUR BAD HABITS."

## Where you see it

- **Intro**, in the attract mode after the title, every other cycle: the glass field with the
  crowd, OMEGA above the field ("IT HAS NEVER BLINKED. NOT ONCE.") and the seven challengers with
  OMEGA's silhouette. Coin and Start work as in the rest of the attract mode.
- **Opponent card**, before every VS screen of the ladder: the opponent's sky, portrait, name, JOB
  and HOME, and their line, typed one letter at a time. Start skips it.
- **OMEGA's warning**: under WARNING! the lines "A NEW CHALLENGER? NO... / THE MACHINE ITSELF WANTS
  TO PLAY!", then OMEGA's card.
- **Character ending**, after YOU ARE THE PADD WS CHAMPION and before the credits: an illustration
  and two or three lines for the character the player picked.
- **OMEGA's end**: to reboot it after its defeat, someone pulls the plug ("THE ULTIMATE MACHINE HAS
  FALLEN! / TIME FOR A REBOOT! UNPLUG IT!"). Nobody knew OMEGA also ran the airlocks: its rack ends
  up drifting in space ("OMEGA ALSO RAN THE AIRLOCKS! / NOBODY READ THE MANUAL.").

| | | |
|---|---|---|
| ![Intro: the glass field in space](../screenshots/story-intro.png) | ![Opponent card: BLASTER](../screenshots/story-card.png) | ![HAMMER's ending](../screenshots/story-ending.png) |
| The intro in the attract mode | BLASTER's card before the VS screen | HAMMER's ending |

## The endings

| | |
|---|---|
| ARCADE | ARCADE TYPED THE WINNING INITIALS / AT THE TOP OF THE TABLE, FOREVER! / ...A A A. THE STICK WAS STUCK. |
| TWIST | TWIST HAD ONE LAST PARCEL: / TO: THE PADD WS CHAMPION. / IT WAS THE CUP. SIGNED FOR! |
| HAMMER | HAMMER CELEBRATED WITH ONE SWING! / THE GLASS CUP WAS IN THE WAY. |
| TITAN | TITAN IS TOWING THE GLASS CUP HOME! / EXPECTED ARRIVAL: IN NINE YEARS. |
| BLASTER | THE GREEN FLEET'S FIRST VICTORY! / IT WAS A TABLE GAME. IT COUNTS. |
| RUSH | RUSH WON IN RECORD TIME! / THE ONLY PHOTO IS A BLUE BLUR. |
| GUARDIAN | GUARDIAN WON THE GLASS CUP / AND NOW GUARDS IT DAY AND NIGHT. / NOBODY HAS SEEN IT SINCE. |

## For modders

Texts, timings and illustrations are in `assets/story/` and are shared by all versions: `story.json`
for texts and timings, the PNG files for the illustrations. The PC reads them in
`rust/game/src/story.rs`. For the MiSTer, `tools/gen_mister_ui.py` puts them in the firmware, with
the illustrations compressed, and writes the timings to `mister/rtl/gen/pong_story.vh`.

- Lines in English, upper case, 36 characters at most: the MiSTer screen is 40 wide.
- Illustrations are 320x240 with 16 indexed colours; colour 0 is black. They are still: they
  fade in from black (`fade_in`) and out to black (`fade_out`). In `story.json`, under `images`, each
  colour group could have a palette animation (`cycle`, `pulse`, `shine`); today they are all
  `none`.
- Every scene lasts a fixed number of frames (`page_frames`, `card_frames`, `ending_frames`), which
  pong_top counts the same way. After a change: `tools/gen_mister_ui.py`, then
  `tools/gen_ending_assets.py` and `tools/gen_mister_fw.py`.
- For the C64, `tools/gen_c64_story.py convert` converts the illustrations from the large originals
  (crop and colour matching chosen picture by picture) into `assets/story/c64/`, PNGs that the C64
  editor opens and that can be retouched; `tools/gen_c64_story.py` makes the cartridge banks from
  them, with the lines and timings of `story.json`, then `c64/build.ps1`.
