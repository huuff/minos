"""Compress the recordings in minos.rar into the game's sounds under assets/sounds/.

Needs ffmpeg and bsdtar (libarchive) on the PATH:  just sounds
Then rebuild the single-file game:  python3 tools/build_single.py

The file names written here must match SOUNDS at the top of game.js.
"""
import os, subprocess, tempfile

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
RAR = os.path.join(ROOT, 'minos.rar')
OUT = os.path.join(ROOT, 'assets', 'sounds')

# MP3 at a quality setting rather than a fixed bitrate: quiet and simple stretches
# cost little. Lower is better and bigger (0-9). ffmpeg notes the padding MP3 adds
# in the file itself, so browsers cut it and the music loops at its exact length.
def mp3(quality, channels):
    return 'mp3', ['-ac', str(channels), '-c:a', 'libmp3lame', '-q:a', str(quality),
                   '-write_xing', '1', '-id3v2_version', '0']

# Plain WAV for the two short loops, which must repeat without the slightest gap
# in every browser. Both are dull enough to keep only half the sample rate.
WAV = 'wav', ['-ac', '1', '-ar', '22050', '-c:a', 'pcm_s16le', '-fflags', '+bitexact']

# name: (extension of the source in the rar, how to write it)
SOUNDS = {
    # Music: the rar has it only as MP3.
    'minosmenu': ('mp3', mp3(5, 2)),
    'minosmain': ('mp3', mp3(5, 2)),
    # Left and right differ, so they stay stereo.
    'chillbull': ('wav', mp3(4, 2)),
    'illbull':   ('wav', mp3(4, 2)),
    'slam':      ('wav', mp3(4, 2)),
    'victory':   ('wav', mp3(4, 2)),
    'defeat':    ('wav', mp3(4, 2)),
    # Left and right are the same, so one channel is enough.
    'swing1':    ('wav', mp3(4, 1)),
    'swing2':    ('wav', mp3(4, 1)),
    'sword':     ('wav', mp3(4, 1)),
    'hit':       ('wav', mp3(4, 1)),
    'fall':      ('wav', mp3(4, 1)),
    'drop':      ('wav', mp3(4, 1)),
    'collect':   ('wav', mp3(4, 1)),
    'unlock':    ('wav', mp3(4, 1)),
    'walk':      ('wav', WAV),
    'run':       ('wav', WAV),
}


def main():
    os.makedirs(OUT, exist_ok=True)
    total = 0
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(['bsdtar', '-xf', RAR, '-C', tmp], check=True)
        for name, (source, (ext, options)) in SOUNDS.items():
            src = os.path.join(tmp, 'minos', f'{name}.{source}')
            out = os.path.join(OUT, f'{name}.{ext}')
            subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', src, '-vn', '-map_metadata', '-1',
                            *options, out], check=True)
            total += os.path.getsize(out)
            print(f'{name + "." + ext:16} {os.path.getsize(src) // 1024:5} KB -> {os.path.getsize(out) // 1024:5} KB')
    print(f'{"total":16} {total // 1024:14} KB')


if __name__ == '__main__':
    main()
