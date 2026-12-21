#!/bin/sh
# Draws each platform's icon from assets/icon.png. Run through `just icons`,
# which provides imagemagick. The browser takes assets/icon.png as it is.
set -eu

# Android cuts launcher icons to a shape of its own choosing, and promises to
# show only the middle 66 of the foreground's 108 units: the bull, horn tips
# included, is drawn inside that, on a canvas of the largest density (432px).
magick assets/icon.png -resize 272x272 -background black -gravity center -extent 432x432 -strip \
    android/res/mipmap-xxxhdpi/ic_launcher_foreground.png

# Windows picks a size for each place it shows the program.
magick assets/icon.png -define icon:auto-resize=256,64,48,32,24,16 windows/minos.ico
