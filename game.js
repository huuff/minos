// Minos: Theseus (WASD / arrows) enters a dark labyrinth to find the minotaur,
// who roams the room at its centre and never leaves it. Once Theseus steps into
// the room he charges like a bull: he paws the ground while he takes aim, runs
// straight at where Theseus stood until he hits a wall, and needs a moment to
// come round. Ariadne's thread runs taut from a spool at the entrance to Theseus,
// bending only around wall corners it wraps on. Once he is inside the labyrinth,
// the gate locks behind him. If the minotaur runs over the thread he trips and
// drops to one knee. If Theseus runs into the minotaur while he's standing,
// Theseus dies. Theseus faces left or right and thrusts his sword that way
// (Space or J); it only hurts the minotaur while he's down. A hit brings him
// straight back to his feet, and three kill him. Wounded, he gets worse: after
// one hit he may leap over the thread instead of tripping, and after two he
// takes aim more quickly. The minotaur drops a key: carry it back along the
// thread to the padlock on the gate to win. Press R for a new labyrinth.
//
// The game opens on a menu: the title over a drawing of the labyrinth, and the
// modes to pick from (arrows, then Enter or Space, or a click). Human is the
// game above. In Hero the labyrinth is bigger and the minotaur takes five hits,
// charging faster after the third. Esc goes back to the menu.
//
// Sound: music on the menu and in the labyrinth, footsteps and hooves while
// someone moves, and a clip for each event (see SOUNDS). Browsers stay silent
// until the first key press or click.
//
// The artwork is cut from the source drawings by tools/sprites.py. Everything
// below is measured in game pixels; the canvas is drawn several screen pixels
// per game pixel so the drawings keep their detail.

// ---- Settings -------------------------------------------------------------
const VIEW_W = 160, VIEW_H = 120;  // what the camera shows, in game pixels
const BG = '#e76e35';              // the clay
const INK = '#000';                // walls, gate, text, darkness
const THREAD = '#f7f7f7';

// w, h: size of one frame in game pixels (must match what tools/sprites.py prints).
// Both sheets face right, with the body centred in the frame.
const MINOTAUR = { src: 'assets/minotaur_run.png', w: 28, h: 27, frames: 8, frameTime: 0.1, speed: 36 };
// Pawing the ground as he takes aim: standing as in the first running frame.
const PAW = { src: 'assets/minotaur_paw.png', w: 21, h: 27, frames: 8 };
const KNEEL = { src: 'assets/minotaur_kneel.png', w: 26, h: 22 };
// The leap: crouch, up, over and down, once per jump. The frame is taller than
// the running one, with the ground on its bottom edge.
const JUMP = { src: 'assets/minotaur_jump.png', w: 21, h: 46, frames: 8 };
const JUMP_UP = [3, 5];            // the frames in which his feet are off the ground
// box: the part of Theseus that collides with walls (his legs), so his head can
// overlap the wall above him like in most top-down games.
const THESEUS = { src: 'assets/theseus.png', w: 9, h: 18, frames: 8, frameTime: 0.09, speed: 60,
                  box: { x: 1, y: 10, w: 7, h: 8 } };
// The stab: the sword out and back once per thrust. The frame is wider than the
// walking one, with his head in the middle of both.
const STAB = { src: 'assets/theseus_stab.png', w: 14, h: 18, frames: 8 };
const KEY = { src: 'assets/key.png', w: 14, h: 3.3 };
const SPOOL = { src: 'assets/spool.png', w: 5, h: 12 };
const PADLOCK = { src: 'assets/padlock.png', w: 7.9, h: 10 };
const WALLS = { src: 'assets/walls.png' };   // 3 tiles: band across, band down, block
const MENU = { src: 'assets/menu.jpg' };     // the drawing behind the menu

const TITLE = 'ΜΙΝΩΣ';
// The modes on the menu: Human is the easy one and Hero the hard one (the menu
// doesn't say so). hp: sword hits to kill the minotaur, one each time he's down.
// maze: the labyrinth is this many cells each way (odd, so it has a centre).
const MODES = [
  { label: 'HUMAN', hp: 3, maze: 11 },
  { label: 'HERO', hp: 5, maze: 15 },
];

// volume: how loud each recording plays. Most of them fill the whole range
// already, so going much above 1 would distort.
const SOUNDS = {
  menuMusic: { src: 'assets/sounds/minosmenu.mp3', volume: 0.5 },   // loops on the menu
  mainMusic: { src: 'assets/sounds/minosmain.mp3', volume: 0.5 },   // loops in the labyrinth
  // These two are wav because mp3 pads its start with silence, which would
  // stutter every time round a short loop.
  walk:      { src: 'assets/sounds/walk.wav', volume: 0.5 },        // loops while Theseus walks
  run:       { src: 'assets/sounds/run.wav', volume: 0.6 },         // loops while the minotaur moves
  chillbull: { src: 'assets/sounds/chillbull.mp3', volume: 0.5 },   // the minotaur lows: stopping, or taking aim
  illbull:   { src: 'assets/sounds/illbull.mp3', volume: 0.6 },     // the minotaur is hurt
  swing1:    { src: 'assets/sounds/swing1.mp3', volume: 0.5 },      // a thrust, turn about with swing2
  swing2:    { src: 'assets/sounds/swing2.mp3', volume: 0.5 },
  sword:     { src: 'assets/sounds/sword.mp3', volume: 0.6 },       // the thrust lands...
  hit:       { src: 'assets/sounds/hit.mp3', volume: 0.8 },         // ...and bites
  fall:      { src: 'assets/sounds/fall.mp3', volume: 1 },          // the minotaur trips on the thread
  drop:      { src: 'assets/sounds/drop.mp3', volume: 1.2 },        // he dies and the key falls
  collect:   { src: 'assets/sounds/collect.mp3', volume: 1.2 },     // Theseus picks the key up
  slam:      { src: 'assets/sounds/slam.mp3', volume: 0.9 },        // the gate locks behind him
  unlock:    { src: 'assets/sounds/unlock.mp3', volume: 1.2 },      // the key opens the padlock
  victory:   { src: 'assets/sounds/victory.mp3', volume: 0.8 },     // ...and he is out
  defeat:    { src: 'assets/sounds/defeat.mp3', volume: 0.8 },      // the minotaur gets Theseus
};
const VOLUME = 0.8;                // everything together
const MUSIC_FADE = 0.5;            // seconds the music takes to fade out
const HEAR_NEAR = 40, HEAR_FAR = 160;   // the minotaur is at full volume this close, faintest this far
const HEAR_FAINT = 0.15;           // how much of him is heard from far away
const MOO_CHANCE = 0.5;            // how often he lows when he stops to stand
const DROP_DELAY = 0.4;            // seconds after the last hit until the key lands
const VICTORY_DELAY = 1.4;         // seconds the lock takes to open before the fanfare

const WALK_TIME = [1.5, 4];        // minotaur: seconds walking before stopping, while Theseus is outside
const IDLE_TIME = [0.8, 2.5];      // minotaur: seconds standing still between walks
const AIM_TIME = 0.8;              // minotaur: seconds he paws the ground before a charge
const CHARGE_SPEED = 80;           // minotaur: faster than Theseus, but in a straight line
// The minotaur gets worse as he's wounded, after this many hits. In Human the
// third hit kills him, so only in Hero does he live to charge faster.
const JUMP_HITS = 1;               // he may leap the thread instead of tripping
const QUICK_AIM_HITS = 2;          // he takes aim more quickly
const FAST_CHARGE_HITS = 3;        // he charges faster
const QUICK_AIM_TIME = 0.4;        // minotaur: seconds he paws the ground once he aims quickly
const FAST_CHARGE_SPEED = 110;     // minotaur: his charge once it's faster
const JUMP_CHANCE = 0.5;           // minotaur: how often he leaps the thread, once he does
const JUMP_TIME = 0.6;             // minotaur: seconds a leap takes, crouch to landing
const DAZE_TIME = 1;               // minotaur: seconds he stands dazed after running into a wall
const REST_TIME = [0.8, 2.5];      // minotaur: seconds he stands after getting back up
const FALL_TIME = 3;               // minotaur: seconds on one knee after tripping, unless he's hit first
const FADE_TIME = 1;               // minotaur: seconds his body takes to fade once dead
const SHAKE_TIME = 0.25;           // screen shake on a fall, hit, death or the gate slamming
const HURT_BLINK = 0.4;            // seconds he blinks after a hit, back on his feet but shaken
const ATTACK_TIME = 0.2;           // seconds the thrust lasts (Theseus can't move)
const ATTACK_COOLDOWN = 0.15;      // pause before the next thrust

const TILE = 8;                    // pixels per map tile
const CELL = 4;                    // tiles per maze cell: 3 floor + 1 wall
const OUTSIDE = 3;                 // tiles of open ground below the entrance
const LIGHT_R = 30;                // radius Theseus can see clearly
const LIGHT_FADE = 15;             // fade to black beyond that

// ---- Screen ---------------------------------------------------------------
const canvas = document.getElementById('screen');
const ctx = canvas.getContext('2d');
let zoom = 1;                      // screen pixels per game pixel

// Largest whole-number zoom that fits, so tiles meet without seams.
function resize() {
  const dpr = window.devicePixelRatio || 1;
  zoom = Math.max(1, Math.floor(Math.min(window.innerWidth * dpr / VIEW_W, window.innerHeight * dpr / VIEW_H)));
  canvas.width = VIEW_W * zoom;
  canvas.height = VIEW_H * zoom;
  canvas.style.width = `${canvas.width / dpr}px`;
  canvas.style.height = `${canvas.height / dpr}px`;
}
window.addEventListener('resize', resize);
resize();

const rand = (a, b) => a + Math.random() * (b - a);
const pick = arr => arr[Math.floor(Math.random() * arr.length)];
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), hi);
const snap = v => Math.round(v * zoom) / zoom;   // onto a whole screen pixel

function loadImage(kind) {
  kind.img = new Image();
  kind.img.src = kind.src;
  return kind.img;
}
const images = [MINOTAUR, PAW, KNEEL, JUMP, THESEUS, STAB, KEY, SPOOL, PADLOCK, WALLS, MENU].map(loadImage);

// ---- Sound ----------------------------------------------------------------
const audio = new (window.AudioContext || window.webkitAudioContext)();
const master = audio.createGain();
master.gain.value = VOLUME;
// A limiter on the way out, so several loud sounds at once (a hit over the
// music, say) get squeezed instead of distorting.
const limiter = audio.createDynamicsCompressor();
Object.assign(limiter.threshold, { value: -6 });
Object.assign(limiter.knee, { value: 0 });
Object.assign(limiter.ratio, { value: 20 });
Object.assign(limiter.attack, { value: 0.003 });
Object.assign(limiter.release, { value: 0.25 });
master.connect(limiter).connect(audio.destination);

// Sounds load in the background; until one is ready it is just not heard.
for (const sound of Object.values(SOUNDS)) {
  fetch(sound.src).then(r => r.arrayBuffer()).then(data => audio.decodeAudioData(data))
    .then(buffer => { sound.buffer = buffer; })
    .catch(() => {});
}

// Browsers keep sound off until the page is used; silence the game in a hidden tab.
const wake = () => { if (audio.state === 'suspended') audio.resume(); };
window.addEventListener('keydown', wake);
window.addEventListener('pointerdown', wake);
document.addEventListener('visibilitychange', () => { if (document.hidden) audio.suspend(); else wake(); });

const voices = new Set();                // every sound playing or about to
const loops = {};                        // the looping ones among them, by name

// Start a sound, now or after a delay. Returns its voice, to stop it or turn it
// down later; null while the sound is still loading.
function play(name, { volume = 1, delay = 0, loop = false } = {}) {
  const sound = SOUNDS[name];
  if (!sound.buffer) return null;
  const source = audio.createBufferSource(), gain = audio.createGain();
  source.buffer = sound.buffer;
  source.loop = loop;
  gain.gain.value = sound.volume * volume;
  source.connect(gain).connect(master);
  source.start(audio.currentTime + delay);
  const voice = { source, gain, loop, done: false };
  source.onended = () => { voice.done = true; voices.delete(voice); };
  voices.add(voice);
  return voice;
}

// Fade a voice out and stop it; one that hasn't started yet never will.
function stopVoice(voice, fade = 0.05) {
  if (!voice || voice.done) return;
  voice.done = true;
  voices.delete(voice);
  const now = audio.currentTime;
  voice.gain.gain.setValueAtTime(voice.gain.gain.value, now);
  voice.gain.gain.linearRampToValueAtTime(0, now + fade);
  voice.source.stop(now + fade);
}

// Keep a loop running while `on` is true, at this volume. Called every frame,
// so a loop that wasn't loaded yet starts as soon as it is.
function setLoop(name, on, volume = 1, fade = 0.1) {
  if (!on) { stopVoice(loops[name], fade); loops[name] = null; return; }
  const voice = loops[name] || (loops[name] = play(name, { volume, loop: true }));
  if (voice) voice.gain.gain.setTargetAtTime(SOUNDS[name].volume * volume, audio.currentTime, 0.05);
}

// Cut short whatever was played once: jingles and sounds still waiting to start.
function stopOneShots() {
  for (const voice of [...voices]) if (!voice.loop) stopVoice(voice);
}

// ---- Labyrinth ------------------------------------------------------------
// How big the labyrinth is depends on the mode, so these are worked out by
// sizeLabyrinth() when a game starts and don't change during it.
let MAZE_N;                              // the maze is MAZE_N x MAZE_N cells
let MID;                                 // its middle cell
let ROOM_LO, ROOM_HI;                    // the minotaur's room: these cells in both directions
let TW, TH;                              // map size in tiles
let WORLD_W, WORLD_H;                    // and in pixels
let ROOM;                                // the room's floor, in pixels
let GATE;                                // the entrance: a gap in the bottom wall
let PEN;                                 // as far as the minotaur can go in his room

function sizeLabyrinth(cells) {
  MAZE_N = cells;
  MID = Math.floor(MAZE_N / 2);
  ROOM_LO = MID - 1;
  ROOM_HI = MID + 1;
  TW = MAZE_N * CELL + 1;
  TH = MAZE_N * CELL + 1 + OUTSIDE;
  WORLD_W = TW * TILE;
  WORLD_H = TH * TILE;
  ROOM = {
    x: (ROOM_LO * CELL + 1) * TILE, y: (ROOM_LO * CELL + 1) * TILE,
    w: ((ROOM_HI - ROOM_LO + 1) * CELL - 1) * TILE, h: ((ROOM_HI - ROOM_LO + 1) * CELL - 1) * TILE,
  };
  GATE = { x: (MID * CELL + 1) * TILE, y: MAZE_N * CELL * TILE, w: 3 * TILE, h: TILE };
  // The minotaur's frame is wider than his body, and his head may overlap the
  // wall above, as Theseus' does.
  PEN = {
    minX: ROOM.x - 7, maxX: ROOM.x + ROOM.w - MINOTAUR.w + 7,
    minY: ROOM.y - 9, maxY: ROOM.y + ROOM.h - MINOTAUR.h,
  };
}

let map;                                 // map[y][x]: 1 = wall, 0 = floor
let wallTile;                            // wallTile[y][x]: which tile of WALLS to draw there

function generateMaze() {
  map = Array.from({ length: TH }, (_, y) => new Uint8Array(TW).fill(y > MAZE_N * CELL ? 0 : 1));
  const floor = (x0, y0, x1, y1) => {
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) map[y][x] = 0;
  };
  const carveCell = (cx, cy) => floor(cx * CELL + 1, cy * CELL + 1, cx * CELL + 3, cy * CELL + 3);
  const carveBetween = (a, b) => {
    if (a.x !== b.x) {
      const x = Math.max(a.x, b.x) * CELL;
      floor(x, a.y * CELL + 1, x, a.y * CELL + 3);
    } else {
      const y = Math.max(a.y, b.y) * CELL;
      floor(a.x * CELL + 1, y, a.x * CELL + 3, y);
    }
  };
  const inRoom = (cx, cy) => cx >= ROOM_LO && cx <= ROOM_HI && cy >= ROOM_LO && cy <= ROOM_HI;
  const DIRS = [[1, 0], [-1, 0], [0, 1], [0, -1]];

  // Depth-first maze over every cell outside the room.
  const seen = Array.from({ length: MAZE_N }, (_, cy) =>
    Array.from({ length: MAZE_N }, (_, cx) => inRoom(cx, cy)));
  const start = { x: MID, y: MAZE_N - 1 };
  const stack = [start];
  seen[start.y][start.x] = true;
  carveCell(start.x, start.y);
  while (stack.length) {
    const cur = stack[stack.length - 1];
    const next = DIRS.map(([dx, dy]) => ({ x: cur.x + dx, y: cur.y + dy }))
      .filter(n => n.x >= 0 && n.y >= 0 && n.x < MAZE_N && n.y < MAZE_N && !seen[n.y][n.x]);
    if (!next.length) { stack.pop(); continue; }
    const n = pick(next);
    seen[n.y][n.x] = true;
    carveCell(n.x, n.y);
    carveBetween(cur, n);
    stack.push(n);
  }

  // The room, with doors on two different sides.
  floor(ROOM_LO * CELL + 1, ROOM_LO * CELL + 1, ROOM_HI * CELL + 3, ROOM_HI * CELL + 3);
  const span = () => ROOM_LO + Math.floor(Math.random() * (ROOM_HI - ROOM_LO + 1));
  const doors = [
    () => { const c = span(); return [{ x: c, y: ROOM_LO }, { x: c, y: ROOM_LO - 1 }]; },
    () => { const c = span(); return [{ x: c, y: ROOM_HI }, { x: c, y: ROOM_HI + 1 }]; },
    () => { const c = span(); return [{ x: ROOM_LO, y: c }, { x: ROOM_LO - 1, y: c }]; },
    () => { const c = span(); return [{ x: ROOM_HI, y: c }, { x: ROOM_HI + 1, y: c }]; },
  ].sort(() => Math.random() - 0.5).slice(0, 2);
  for (const door of doors) carveBetween(...door());

  // Entrance in the middle of the bottom wall.
  floor(MID * CELL + 1, MAZE_N * CELL, MID * CELL + 3, MAZE_N * CELL);
  chooseWallTiles();
  findCorners();
}

// Straight runs of wall get the meander band, along the run; corners, junctions
// and wall ends get the block.
const ACROSS = 0, DOWN = 1, BLOCK = 2;
function chooseWallTiles() {
  const wall = (tx, ty) => tx >= 0 && ty >= 0 && tx < TW && ty < TH && map[ty][tx] === 1;
  wallTile = map.map((row, ty) => row.map((_, tx) => {
    const sides = wall(tx - 1, ty) && wall(tx + 1, ty);
    const ends = wall(tx, ty - 1) && wall(tx, ty + 1);
    const anySide = wall(tx - 1, ty) || wall(tx + 1, ty);
    const anyEnd = wall(tx, ty - 1) || wall(tx, ty + 1);
    return sides && !anyEnd ? ACROSS : ends && !anySide ? DOWN : BLOCK;
  }));
}

const isWallTile = (tx, ty) => tx < 0 || ty < 0 || tx >= TW || ty >= TH || map[ty][tx] === 1;
function rectHitsWall(x, y, w, h) {
  const x0 = Math.floor(x / TILE), x1 = Math.floor((x + w - 0.001) / TILE);
  const y0 = Math.floor(y / TILE), y1 = Math.floor((y + h - 0.001) / TILE);
  for (let ty = y0; ty <= y1; ty++) for (let tx = x0; tx <= x1; tx++) {
    if (isWallTile(tx, ty)) return true;
  }
  return false;
}

// ---- Actors ---------------------------------------------------------------
const makeActor = kind => ({ kind, x: 0, y: 0, moving: false, animTime: 0, flip: false });
const minotaur = makeActor(MINOTAUR);
const theseus = makeActor(THESEUS);
let shake = 0;
let spool;                               // where the thread starts (centre of the spool)
let thread;                              // spool, then the wall corners it's wrapped around
let gate;                                // 'open' until Theseus is inside, then 'locked', then 'unlocked'
let key;                                 // where the dropped key lies, or null
let hasKey, won;
let scene = 'menu';                      // 'menu' until a mode is picked, then 'game'
let choice = 0;                          // the mode highlighted on the menu
let mode = MODES[0];                     // the mode being played
let lowing;                              // the minotaur's voice: one moo or bellow at a time
let swing;                               // the whoosh of the thrust under way
let thrusts = 0;                         // counted, to take the two whooshes in turn

// Where the thread is tied on Theseus (his belt).
const belt = t => ({ x: t.x + 4.5, y: t.y + 11.5 });

function reset() {
  stopOneShots();
  generateMaze();
  const entranceX = (MID * CELL + 2) * TILE + TILE / 2;   // centre of the entrance
  const groundY = (MAZE_N * CELL + 1) * TILE;             // top of the open ground
  spool = { x: entranceX - 12, y: groundY + 11 };
  Object.assign(minotaur, {
    x: ROOM.x + (ROOM.w - MINOTAUR.w) / 2, y: ROOM.y + (ROOM.h - MINOTAUR.h) / 2,
    flip: false,
    state: 'idle',             // idle and walk while Theseus is outside; aim, charge and dazed once he's in
    timer: rand(...IDLE_TIME), // seconds left in that state
    moving: false,             // walking or charging: only then can he trip
    dirX: 0, dirY: 0,          // the way he walks or charges
    jump: 0,                   // seconds left of a leap over the thread
    fate: null,                // what the thread ahead will do to him: 'trip', or null if not settled
    fallen: 0,                 // seconds left on one knee
    immune: false,             // just got up: ignore the thread until his feet are clear
    hp: mode.hp, hurt: 0, dead: false, deadTime: 0,
  });
  Object.assign(theseus, {
    x: entranceX - THESEUS.w / 2, y: groundY + 4, moving: false, animTime: 0,
    dead: false, deadTime: 0,
    flip: false,               // the sheets face right; flipped = facing left
    attack: 0, cooldown: 0, hasHit: false,
  });
  thread = [{ x: spool.x, y: spool.y }];
  gate = 'open';
  key = null;
  hasKey = false;
  won = false;
  shake = 0;
}

// ---- Thread ---------------------------------------------------------------
// The thread is kept taut: a chain of wall corners from the spool to Theseus.
// When its last straight piece would cut through a wall it wraps the corner it
// swept into; when Theseus swings back past that corner it unwraps.
let corners;                             // outside wall corners, nudged 1px into the floor

function findCorners() {
  corners = [];
  for (let vy = 0; vy <= TH; vy++) for (let vx = 0; vx <= TW; vx++) {
    // [tile offset from this grid point, direction away from that tile]
    const around = [[-1, -1, 1, 1], [0, -1, -1, 1], [-1, 0, 1, -1], [0, 0, -1, -1]]
      .filter(([dx, dy]) => isWallTile(vx + dx, vy + dy));
    if (around.length !== 1) continue;   // only outside corners can catch a thread
    const [, , ox, oy] = around[0];
    corners.push({ x: vx * TILE + ox, y: vy * TILE + oy });
  }
}

const cross = (o, a, b) => (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);

function blocked(p, q) {
  const n = Math.ceil(Math.hypot(q.x - p.x, q.y - p.y) * 2);
  for (let i = 1; i < n; i++) {
    const x = p.x + (q.x - p.x) * i / n, y = p.y + (q.y - p.y) * i / n;
    if (isWallTile(Math.floor(x / TILE), Math.floor(y / TILE))) return true;
  }
  return false;
}

function inTriangle(c, a, b, d) {
  const s1 = cross(a, b, c), s2 = cross(b, d, c), s3 = cross(d, a, c);
  return (s1 >= 0 && s2 >= 0 && s3 >= 0) || (s1 <= 0 && s2 <= 0 && s3 <= 0);
}

// Theseus' belt moved from prev to cur: unwrap and wrap corners as needed.
function updateThread(prev, cur) {
  // Unwrap: the thread straightens once Theseus swings back past the last corner.
  while (thread.length >= 2) {
    const c = thread[thread.length - 1], a = thread[thread.length - 2];
    if (Math.sign(cross(a, c, cur)) === -c.turn) thread.pop(); else break;
  }
  // Wrap: if the last piece now cuts through a wall, catch it on a corner.
  for (let tries = 0; tries < 8; tries++) {
    const p = thread[thread.length - 1];
    if (!blocked(p, cur)) break;
    // The corner it swept into lies in the triangle (pivot, before, after);
    // take the first one met when turning from the old direction.
    let best = null, bestScore = Infinity;
    for (const c of corners) {
      if ((c.x === p.x && c.y === p.y) || !inTriangle(c, p, prev, cur)) continue;
      const dot = (prev.x - p.x) * (c.x - p.x) + (prev.y - p.y) * (c.y - p.y);
      const angle = Math.abs(Math.atan2(cross(p, prev, c), dot));
      if (angle < bestScore) { bestScore = angle; best = c; }
    }
    if (!best) {
      // Fallback for big jumps: a corner both ends can see, closest to the line.
      for (const c of corners) {
        if (blocked(p, c) || blocked(c, cur)) continue;
        const score = Math.abs(cross(p, cur, c));
        if (score < bestScore) { bestScore = score; best = c; }
      }
      if (!best) break;
    }
    thread.push({ x: best.x, y: best.y, turn: Math.sign(cross(p, best, cur)) || 1 });
  }
}

// Every straight piece of the thread, ending at Theseus.
function threadSegments() {
  const pts = [...thread, belt(theseus)];
  const segs = [];
  for (let i = 0; i < pts.length - 1; i++) segs.push([pts[i], pts[i + 1]]);
  return segs;
}

// The minotaur's feet: bottom rows of the sprite, across both legs.
const feetBox = m => ({ x: m.x + 8, y: m.y + m.kind.h - 3, w: 12, h: 3 });

// Does the segment p->q cross the rectangle r? (Liang-Barsky clipping)
function segmentHitsRect(p, q, r) {
  let t0 = 0, t1 = 1;
  const dx = q.x - p.x, dy = q.y - p.y;
  const checks = [[-dx, p.x - r.x], [dx, r.x + r.w - p.x], [-dy, p.y - r.y], [dy, r.y + r.h - p.y]];
  for (const [pp, qq] of checks) {
    if (pp === 0) { if (qq < 0) return false; continue; }
    const t = qq / pp;
    if (pp < 0) { if (t > t1) return false; if (t > t0) t0 = t; }
    else { if (t < t0) return false; if (t < t1) t1 = t; }
  }
  return true;
}

// Bodies for the deadly touch: tighter than the sprites, so horns, tail and
// Theseus' sword don't count.
const bodyBox = a => a === minotaur
  ? { x: a.x + 8, y: a.y + 7, w: 12, h: a.kind.h - 7 }
  : { x: a.x + 2, y: a.y + 4, w: 5, h: a.kind.h - 4 };
const overlaps = (a, b) =>
  a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

// ---- Updates --------------------------------------------------------------
// How loud the minotaur sounds to Theseus: 1 nearby, fading to HEAR_FAINT far off.
function heard() {
  const dist = Math.hypot(minotaur.x + MINOTAUR.w / 2 - theseus.x - THESEUS.w / 2,
                          minotaur.y + MINOTAUR.h / 2 - theseus.y - THESEUS.h / 2);
  return clamp((HEAR_FAR - dist) / (HEAR_FAR - HEAR_NEAR), HEAR_FAINT, 1);
}

// The minotaur lows or bellows, cutting off whatever he was voicing.
function low(name, volume) {
  stopVoice(lowing, 0.1);
  lowing = play(name, { volume });
}

function setState(m, state, timer = 0) {
  m.state = state;
  m.timer = timer;
  m.moving = state === 'walk' || state === 'charge';
  m.animTime = 0;
}

// His legs are going: walking, charging, or pawing the ground as he takes aim.
const stamping = m => m.moving || m.state === 'aim';

// Now and then he lows, unless he still is.
function maybeLow(volume) {
  if ((!lowing || lowing.done) && Math.random() < MOO_CHANCE) low('chillbull', volume);
}

// How many times he's been hit.
const hits = m => mode.hp - m.hp;

// How fast he goes: walking, charging, or charging once he's badly wounded.
const speedOf = m => m.state !== 'charge' ? m.kind.speed
  : hits(m) >= FAST_CHARGE_HITS ? FAST_CHARGE_SPEED : CHARGE_SPEED;

// How far ahead on his way the thread crosses the path of his feet, looking up
// to `reach` pixels on; Infinity if it doesn't.
function threadAhead(m, reach) {
  const feet = feetBox(m), segments = threadSegments();
  for (let d = 0; d <= reach; d += 2) {
    const box = { x: feet.x + m.dirX * d, y: feet.y + m.dirY * d, w: feet.w, h: feet.h };
    if (segments.some(([p, q]) => segmentHitsRect(p, q, box))) return d;
  }
  return Infinity;
}

// Step along his direction. Returns which walls of the room stopped him: the
// ones to the side (x), the ones above and below (y).
function stepMinotaur(m, speed, dt) {
  const x = m.x + m.dirX * speed * dt, y = m.y + m.dirY * speed * dt;
  m.x = clamp(x, PEN.minX, PEN.maxX);
  m.y = clamp(y, PEN.minY, PEN.maxY);
  return { x: Math.abs(m.x - x) > 1e-6, y: Math.abs(m.y - y) > 1e-6 };
}

function updateMinotaur(m, dt) {
  if (m.hurt > 0) m.hurt -= dt;
  if (m.dead) { m.deadTime += dt; return; }
  if (m.fallen > 0) {
    m.fallen -= dt;
    if (m.fallen <= 0) { m.immune = true; setState(m, 'dazed', rand(...REST_TIME)); }
    return;
  }
  const before = feetBox(m);
  const prey = !theseus.dead && overlaps(wallBox(theseus), ROOM);   // Theseus is in his room
  m.timer -= dt;
  if (m.state === 'idle') {
    if (prey) {
      setState(m, 'aim', hits(m) >= QUICK_AIM_HITS ? QUICK_AIM_TIME : AIM_TIME);
      maybeLow(1);
    } else if (m.timer <= 0) {
      const angle = Math.random() * Math.PI * 2;
      m.dirX = Math.cos(angle);
      m.dirY = Math.sin(angle);
      m.flip = m.dirX < 0;
      setState(m, 'walk', rand(...WALK_TIME));
    }
  } else if (m.state === 'walk') {
    // Roaming: he bounces off the walls of his room.
    m.animTime += dt;
    const wall = stepMinotaur(m, m.kind.speed, dt);
    if (wall.x) { m.dirX = -m.dirX; m.flip = m.dirX < 0; }
    if (wall.y) m.dirY = -m.dirY;
    if (prey) setState(m, 'idle');
    else if (m.timer <= 0) { setState(m, 'idle', rand(...IDLE_TIME)); maybeLow(heard()); }
  } else if (m.state === 'aim') {
    // Pawing the ground, turned towards Theseus. When the time is up he fixes on
    // where Theseus stands, feet to feet, and goes.
    m.animTime += dt;
    m.flip = theseus.x + THESEUS.w / 2 < m.x + m.kind.w / 2;
    if (!prey) setState(m, 'idle', rand(...IDLE_TIME));
    else if (m.timer <= 0) {
      const dx = clamp(theseus.x + (THESEUS.w - m.kind.w) / 2, PEN.minX, PEN.maxX) - m.x;
      const dy = clamp(theseus.y + THESEUS.h - m.kind.h, PEN.minY, PEN.maxY) - m.y;
      const dist = Math.hypot(dx, dy) || 1;
      m.dirX = dx / dist;
      m.dirY = dy / dist;
      setState(m, 'charge');
    }
  } else if (m.state === 'charge') {
    // Straight on, whatever Theseus does, until a wall stops him.
    m.animTime += dt * speedOf(m) / m.kind.speed;
    const wall = stepMinotaur(m, speedOf(m), dt);
    if (wall.x || wall.y) {
      setState(m, 'dazed', DAZE_TIME);
      shake = SHAKE_TIME;
      play('hit', { volume: 0.7 * heard() });
    }
  } else if (m.timer <= 0) {     // dazed: after a wall or a fall
    setState(m, 'idle', rand(...IDLE_TIME));
  }

  // The thread. In a leap nothing trips him, and when he lands the thread under
  // him doesn't count until he is clear of it.
  if (m.jump > 0) {
    m.jump -= dt;
    if (m.jump <= 0) m.immune = true;
    return;
  }
  // Everything his feet passed over this frame counts, so a fast charge can't
  // skip across it.
  const after = feetBox(m);
  const swept = {
    x: Math.min(before.x, after.x), y: Math.min(before.y, after.y),
    w: Math.abs(after.x - before.x) + after.w, h: Math.abs(after.y - before.y) + after.h,
  };
  const onThread = threadSegments().some(([p, q]) => segmentHitsRect(p, q, swept));
  if (m.immune && !onThread) m.immune = false;
  if (!m.moving || m.immune) { m.fate = null; return; }
  // Moving, with the thread under his feet or just ahead: it trips him when he
  // reaches it, unless he's wounded and leaps it. Settled once for each time he
  // comes to the thread. He starts early enough to leave the ground as he gets there.
  const takeoff = JUMP_TIME * JUMP_UP[0] / JUMP.frames;      // seconds of crouch before his feet lift
  const ahead = onThread ? 0 : threadAhead(m, speedOf(m) * takeoff);
  if (ahead === Infinity) { m.fate = null; return; }
  if (!m.fate) m.fate = hits(m) >= JUMP_HITS && Math.random() < JUMP_CHANCE ? 'jump' : 'trip';
  if (m.fate === 'jump') {
    // With the thread closer than that he cuts the crouch short.
    m.jump = JUMP_TIME - clamp(takeoff - ahead / speedOf(m), 0, takeoff);
    m.fate = null;
  } else if (onThread) {
    setState(m, 'dazed');
    m.fate = null;
    m.fallen = FALL_TIME;
    shake = SHAKE_TIME;
    stopVoice(lowing, 0.1);
    play('fall');
  }
}

const keys = new Set();
const KEYMAP = {
  KeyW: [0, -1], ArrowUp: [0, -1],
  KeyS: [0, 1],  ArrowDown: [0, 1],
  KeyA: [-1, 0], ArrowLeft: [-1, 0],
  KeyD: [1, 0],  ArrowRight: [1, 0],
};
window.addEventListener('keydown', e => {
  if (scene === 'menu') { menuKey(e); return; }
  if (KEYMAP[e.code]) { keys.add(e.code); e.preventDefault(); }
  if (e.code === 'Space' || e.code === 'KeyJ') { startAttack(theseus); e.preventDefault(); }
  if (e.code === 'KeyR' && ((theseus.dead && theseus.deadTime > 0.4) || won)) reset();
  if (e.code === 'Escape') {           // back to the menu, to pick a mode again
    stopOneShots();
    keys.clear();
    scene = 'menu';
  }
});
window.addEventListener('keyup', e => keys.delete(e.code));
window.addEventListener('blur', () => keys.clear());

const wallBox = (a, x = a.x, y = a.y) =>
  ({ x: x + a.kind.box.x, y: y + a.kind.box.y, w: a.kind.box.w, h: a.kind.box.h });

// Move along one axis unless the wall box would end up inside a wall or the locked gate.
function tryMove(a, nx, ny) {
  const b = wallBox(a, nx, ny);
  if (rectHitsWall(b.x, b.y, b.w, b.h)) return;
  if (gate === 'locked' && overlaps(b, GATE)) return;
  a.x = nx;
  a.y = ny;
}

function startAttack(t) {
  if (t.dead || minotaur.dead || t.attack > 0 || t.cooldown > 0) return;
  t.attack = ATTACK_TIME;
  t.hasHit = false;
  t.moving = false;
  swing = play(thrusts++ % 2 ? 'swing2' : 'swing1');
}

// Where the sword reaches, on the side he's facing.
const swordBox = t => t.flip
  ? { x: t.x - 5, y: t.y + 7, w: 10, h: 6 }
  : { x: t.x + 4, y: t.y + 7, w: 10, h: 6 };

// The minotaur's body; on one knee he's lower and wider.
const minotaurBody = m => m.fallen <= 0 ? bodyBox(m)
  : { x: m.x + 5, y: m.y + m.kind.h - 20, w: 18, h: 20 };

const keyBox = () => ({ x: key.x, y: key.y, w: KEY.w, h: KEY.h });

function updateTheseus(t, dt) {
  if (t.dead) { t.deadTime += dt; return; }
  if (t.cooldown > 0) t.cooldown -= dt;
  if (t.attack > 0) {
    t.attack -= dt;
    const m = minotaur;
    // One hit per thrust, and only while he's down.
    if (!t.hasHit && !m.dead && m.fallen > 0 && overlaps(swordBox(t), minotaurBody(m))) {
      t.hasHit = true;
      m.hp -= 1;
      m.hurt = HURT_BLINK;
      shake = SHAKE_TIME;
      stopVoice(swing, 0.03);       // the blade bites instead of whistling past
      play('sword');
      play('hit');
      low('illbull');
      if (m.hp <= 0) {         // he dies where he knelt and drops the key at his feet
        m.dead = true;
        key = { x: m.x + (m.kind.w - KEY.w) / 2, y: m.y + m.kind.h - KEY.h - 1 };
        play('drop', { delay: DROP_DELAY });
      } else {                 // wounded, he is straight back on his feet, shaken for a moment
        m.fallen = 0;
        m.immune = true;
        setState(m, 'dazed', HURT_BLINK);
      }
    }
    if (t.attack <= 0) t.cooldown = ATTACK_COOLDOWN;
    return;
  }
  let dx = 0, dy = 0;
  for (const k of keys) { dx += KEYMAP[k][0]; dy += KEYMAP[k][1]; }
  if (dx) t.flip = dx < 0;             // face the way he last walked sideways
  const len = Math.hypot(dx, dy);
  t.moving = len > 0;
  if (!t.moving) { t.animTime = 0; return; }
  t.animTime += dt;
  const d = t.kind.speed * dt / len;   // same speed on diagonals
  const before = belt(t);
  tryMove(t, t.x + dx * d, t.y);       // one axis at a time, so he slides along walls
  tryMove(t, t.x, t.y + dy * d);
  updateThread(before, belt(t));
}

// The key, the gate and the padlock.
function updateQuest(t) {
  if (t.dead || won) return;
  const feet = wallBox(t);
  if (key && overlaps({ x: feet.x - 1, y: feet.y - 1, w: feet.w + 2, h: feet.h + 2 }, keyBox())) {
    key = null;
    hasKey = true;
    play('collect');
  }
  // The gate slams shut once he is wholly inside.
  if (gate === 'open' && feet.y + feet.h < GATE.y - 1) {
    gate = 'locked';
    shake = SHAKE_TIME;
    play('slam');
  }
  // Walking up to the padlock with the key opens it.
  if (gate === 'locked' && hasKey &&
      overlaps({ x: feet.x, y: feet.y, w: feet.w, h: feet.h + 1.5 }, GATE)) {
    gate = 'unlocked';
    won = true;
    shake = SHAKE_TIME;
    play('unlock');
    play('victory', { delay: VICTORY_DELAY });
  }
}

// ---- Drawing --------------------------------------------------------------
// One frame of a sheet, in a w x h box at (x, y), optionally mirrored.
function drawFrame(kind, frame, x, y, flip) {
  const fw = kind.img.width / (kind.frames || 1);
  ctx.save();
  ctx.translate(flip ? x + kind.w : x, y);
  if (flip) ctx.scale(-1, 1);
  ctx.drawImage(kind.img, frame * fw, 0, fw, kind.img.height, 0, 0, kind.w, kind.h);
  ctx.restore();
}

function drawMinotaur(m) {
  if (m.hurt > 0 && Math.floor(m.hurt * 20) % 2) return;   // blink after a hit
  const x = snap(m.x), y = snap(m.y);
  if (m.fallen > 0 || m.dead) {
    // On one knee, feet where they were; fading away once dead.
    const fade = m.dead ? 1 - m.deadTime / FADE_TIME : 1;
    if (fade <= 0) return;
    ctx.globalAlpha = fade;
    drawFrame(KNEEL, 0, x + (m.kind.w - KNEEL.w) / 2, y + m.kind.h - KNEEL.h, m.flip);
    ctx.globalAlpha = 1;
    return;
  }
  if (m.jump > 0) {
    // The leap, feet on the same ground; a shadow under him while he's in the air.
    const frame = Math.min(JUMP.frames - 1, Math.floor((1 - m.jump / JUMP_TIME) * JUMP.frames));
    if (frame >= JUMP_UP[0] && frame <= JUMP_UP[1]) {
      ctx.fillStyle = INK;
      ctx.globalAlpha = 0.3;
      ctx.beginPath();
      ctx.ellipse(x + m.kind.w / 2, y + m.kind.h - 1, 7, 1.5, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.globalAlpha = 1;
    }
    drawFrame(JUMP, frame, x + (m.kind.w - JUMP.w) / 2, y + m.kind.h - JUMP.h, m.flip);
    return;
  }
  const frame = kind => Math.floor(m.animTime / m.kind.frameTime) % kind.frames;
  if (m.state === 'aim') drawFrame(PAW, frame(PAW), x + (m.kind.w - PAW.w) / 2, y, m.flip);
  else drawFrame(m.kind, m.moving ? frame(m.kind) : 0, x, y, m.flip);
}

function drawTheseus(t) {
  const { w, h } = t.kind;
  const x = snap(t.x), y = snap(t.y);
  if (t.dead) {
    // Lying on the ground: the standing frame turned a quarter.
    ctx.save();
    ctx.translate(x + w / 2, y + h - w / 2);
    ctx.rotate(t.flip ? Math.PI / 2 : -Math.PI / 2);
    drawFrame(t.kind, 0, -w / 2, -h / 2, t.flip);
    ctx.restore();
    return;
  }
  if (t.attack > 0) {            // the stab, played once through over the thrust
    const frame = Math.min(STAB.frames - 1, Math.floor((1 - t.attack / ATTACK_TIME) * STAB.frames));
    drawFrame(STAB, frame, x + (w - STAB.w) / 2, y, t.flip);
    return;
  }
  const frame = t.moving ? Math.floor(t.animTime / t.kind.frameTime) % t.kind.frames : 0;
  drawFrame(t.kind, frame, x, y, t.flip);
}

// Only the wall tiles the camera can see.
function drawWalls(camX, camY) {
  const tile = WALLS.img.height;
  const x0 = Math.max(0, Math.floor(camX / TILE)), x1 = Math.min(TW - 1, Math.floor((camX + VIEW_W) / TILE));
  const y0 = Math.max(0, Math.floor(camY / TILE)), y1 = Math.min(TH - 1, Math.floor((camY + VIEW_H) / TILE));
  for (let ty = y0; ty <= y1; ty++) for (let tx = x0; tx <= x1; tx++) {
    if (!map[ty][tx]) continue;
    ctx.drawImage(WALLS.img, wallTile[ty][tx] * tile, 0, tile, tile, tx * TILE, ty * TILE, TILE, TILE);
  }
}

function drawGate() {
  if (gate !== 'locked') return;
  ctx.fillStyle = INK;
  ctx.fillRect(GATE.x, GATE.y + 1, GATE.w, 1);                 // rails
  ctx.fillRect(GATE.x, GATE.y + GATE.h - 2, GATE.w, 1);
  for (let x = 1.5; x < GATE.w; x += 3) ctx.fillRect(GATE.x + x, GATE.y, 1, GATE.h);   // bars
}

function drawThread() {
  ctx.strokeStyle = THREAD;
  ctx.lineWidth = 0.6;
  ctx.lineJoin = ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.moveTo(spool.x, spool.y);
  for (const [, q] of threadSegments()) ctx.lineTo(q.x, q.y);
  ctx.stroke();
}

// Darkness around Theseus: clear circle, a fade, then black.
function drawDarkness(x, y) {
  const g = ctx.createRadialGradient(x, y, LIGHT_R, x, y, LIGHT_R + LIGHT_FADE);
  g.addColorStop(0, 'rgba(0, 0, 0, 0)');
  g.addColorStop(1, INK);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, VIEW_W, VIEW_H);
}

// Tiny pixel font (5 rows, mostly 3 wide), just the letters we need.
const FONT = {
  Y: ['#.#', '#.#', '.#.', '.#.', '.#.'], O: ['###', '#.#', '#.#', '#.#', '###'],
  U: ['#.#', '#.#', '#.#', '#.#', '###'], D: ['##.', '#.#', '#.#', '#.#', '##.'],
  I: ['###', '.#.', '.#.', '.#.', '###'], E: ['###', '#..', '##.', '#..', '###'],
  P: ['###', '#.#', '###', '#..', '#..'], R: ['##.', '#.#', '##.', '#.#', '#.#'],
  S: ['###', '#..', '###', '..#', '###'], ' ': ['...', '...', '...', '...', '...'],
  W: ['#...#', '#...#', '#.#.#', '#.#.#', '.#.#.'], N: ['#..#', '##.#', '#.##', '#..#', '#..#'],
  M: ['#...#', '##.##', '#.#.#', '#...#', '#...#'], H: ['#.#', '#.#', '###', '#.#', '#.#'],
  A: ['###', '#.#', '###', '#.#', '#.#'], C: ['###', '#..', '#..', '#..', '###'],
};
// Greek capitals for the title, 7 rows tall so omega and sigma have room. Mu,
// iota and nu look like M, I and N but are different characters.
Object.assign(FONT, {
  '\u039c': ['#...#', '##.##', '#.#.#', '#.#.#', '#...#', '#...#', '#...#'],   // mu
  '\u0399': ['###', '.#.', '.#.', '.#.', '.#.', '.#.', '###'],                 // iota
  '\u039d': ['#...#', '##..#', '##..#', '#.#.#', '#..##', '#..##', '#...#'],   // nu
  '\u03a9': ['.###.', '#...#', '#...#', '#...#', '#...#', '.#.#.', '##.##'],   // omega
  '\u03a3': ['#####', '.#...', '..#..', '...#.', '..#..', '.#...', '#####'],   // sigma
});
const textWidth = (text, size) =>
  ([...text].reduce((n, ch) => n + FONT[ch][0].length + 1, 0) - 1) * size;
function drawText(text, cy, size) {
  let x = Math.round((VIEW_W - textWidth(text, size)) / 2);
  for (const ch of text) {
    FONT[ch].forEach((row, j) => [...row].forEach((c, i) => {
      if (c === '#') ctx.fillRect(x + i * size, cy + j * size, size, size);
    }));
    x += (FONT[ch][0].length + 1) * size;
  }
}

function drawBanner(title) {
  ctx.fillStyle = BG;
  ctx.fillRect(VIEW_W / 2 - 34, 10, 68, 35);   // top of the screen, clear of the bodies
  ctx.fillStyle = INK;
  drawText(title, 14, 2);
  drawText('PRESS R', 28, 1);
  drawText('ESC MENU', 36, 1);
}

// The key he carries, on a patch of clay in the corner so it shows in the dark.
function drawCarriedKey() {
  ctx.fillStyle = BG;
  ctx.fillRect(3, 3, KEY.w + 4, KEY.h + 4);
  drawFrame(KEY, 0, 5, 5, false);
}

// ---- Menu -----------------------------------------------------------------
const TITLE_Y = 7, TITLE_SIZE = 2;       // top of the title's letters, and their size
const MODES_Y = 78, MODES_STEP = 21, MODES_SIZE = 2;

// The plaque behind a line of text: two font pixels of margin all round.
function plaqueBox(text, y, size) {
  const w = textWidth(text, size) + 4 * size;
  const rows = FONT[[...text][0]].length;
  return { x: Math.round((VIEW_W - w) / 2), y: y - 2 * size, w, h: (rows + 4) * size };
}
const modeBox = i => plaqueBox(MODES[i].label, MODES_Y + i * MODES_STEP, MODES_SIZE);

// Text on a framed plaque so it reads over the drawing; the chosen one is inked in.
function drawPlaque(text, y, size, chosen) {
  const b = plaqueBox(text, y, size);
  ctx.fillStyle = INK;
  ctx.fillRect(b.x - 1, b.y - 1, b.w + 2, b.h + 2);
  ctx.fillStyle = chosen ? INK : BG;
  ctx.fillRect(b.x, b.y, b.w, b.h);
  ctx.fillStyle = chosen ? BG : INK;
  drawText(text, y, size);
}

function drawMenu() {
  // The whole drawing, as tall as the screen; its clay carries on to the sides.
  const size = VIEW_H;
  ctx.drawImage(MENU.img, (VIEW_W - size) / 2, 0, size, size);
  drawPlaque(TITLE, TITLE_Y, TITLE_SIZE, false);
  MODES.forEach((m, i) => drawPlaque(m.label, MODES_Y + i * MODES_STEP, MODES_SIZE, i === choice));
}

function startGame() {
  mode = MODES[choice];
  sizeLabyrinth(mode.maze);
  keys.clear();
  reset();
  scene = 'game';
}

function menuKey(e) {
  const step = { ArrowUp: -1, KeyW: -1, ArrowDown: 1, KeyS: 1 }[e.code];
  if (step) choice = (choice + step + MODES.length) % MODES.length;
  else if (e.code === 'Enter' || e.code === 'Space') startGame();
  else return;
  e.preventDefault();
}

// A click or tap on a mode starts it.
canvas.addEventListener('pointerdown', e => {
  if (scene !== 'menu') return;
  const r = canvas.getBoundingClientRect();
  const point = {                        // where on the screen, in game pixels
    x: (e.clientX - r.left) / r.width * VIEW_W, y: (e.clientY - r.top) / r.height * VIEW_H, w: 0, h: 0,
  };
  const i = MODES.findIndex((_, i) => overlaps(point, modeBox(i)));
  if (i >= 0) { choice = i; startGame(); }
});

// ---- Main loop ------------------------------------------------------------
// Music and the loops that follow what's going on, set every frame. The music
// stops for the jingle when the game is won or lost.
function updateLoops() {
  const inGame = scene === 'game';
  setLoop('menuMusic', scene === 'menu', 1, MUSIC_FADE);
  setLoop('mainMusic', inGame && !theseus.dead && !won, 1, MUSIC_FADE);
  setLoop('walk', inGame && theseus.moving);
  setLoop('run', inGame && stamping(minotaur) && minotaur.jump <= 0, heard());
}

let last = performance.now();
function loop(now) {
  const dt = Math.min((now - last) / 1000, 0.1);
  last = now;
  updateLoops();
  ctx.setTransform(zoom, 0, 0, zoom, 0, 0);
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';
  ctx.fillStyle = BG;
  ctx.fillRect(0, 0, VIEW_W, VIEW_H);
  if (scene === 'menu') {
    drawMenu();
    requestAnimationFrame(loop);
    return;
  }

  updateMinotaur(minotaur, dt);
  updateTheseus(theseus, dt);
  updateQuest(theseus);
  if (!theseus.dead && !minotaur.dead && minotaur.fallen <= 0 &&
      overlaps(bodyBox(minotaur), bodyBox(theseus))) {
    theseus.dead = true;
    theseus.moving = false;
    shake = SHAKE_TIME;
    play('defeat');
  }

  // Camera centred on Theseus, kept inside the world.
  let camX = snap(clamp(theseus.x + THESEUS.w / 2 - VIEW_W / 2, 0, WORLD_W - VIEW_W));
  let camY = snap(clamp(theseus.y + THESEUS.h / 2 - VIEW_H / 2, 0, WORLD_H - VIEW_H));
  if (shake > 0) {
    shake -= dt;
    camX += Math.round(rand(-1, 1));
    camY += Math.round(rand(-1, 1));
  }

  ctx.save();
  ctx.translate(-camX, -camY);
  drawWalls(camX, camY);
  drawGate();
  drawThread();
  if (gate === 'locked') drawFrame(PADLOCK, 0, GATE.x + (GATE.w - PADLOCK.w) / 2, GATE.y - 1, false);
  drawFrame(SPOOL, 0, spool.x - SPOOL.w / 2, spool.y - SPOOL.h / 2, false);
  // Whoever stands lower on screen is in front.
  [[minotaur, drawMinotaur], [theseus, drawTheseus]]
    .sort(([a], [b]) => (a.y + a.kind.h) - (b.y + b.kind.h))
    .forEach(([a, draw]) => draw(a));
  if (key) drawFrame(KEY, 0, snap(key.x), snap(key.y), false);
  ctx.restore();

  drawDarkness(theseus.x + THESEUS.w / 2 - camX, theseus.y + THESEUS.h / 2 - camY);
  if (hasKey) drawCarriedKey();
  if (theseus.dead) drawBanner('YOU DIED');
  else if (won) drawBanner('YOU WIN');
  requestAnimationFrame(loop);
}

sizeLabyrinth(mode.maze);
reset();
Promise.all(images.map(img => img.decode())).then(() => requestAnimationFrame(loop));
