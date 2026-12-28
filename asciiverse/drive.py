#!/usr/bin/env python3
"""Plays two levels of Lapin in a tmux pane, for the catalog preview.

  python3 -I asciiverse/drive.py SOCKET SESSION

The animals decide by the second in which a level starts, modulo 7, so these
moves win when it starts in a second that divides by 7.
"""
import subprocess
import sys
import time

SOCKET, SESSION = sys.argv[1], sys.argv[2]
KEYS = {"U": "Up", "D": "Down", "L": "Left", "R": "Right"}
VILLAGE = "DLLLLLDLDLLLDDDRUUURRRRRRRRRRRRUUUUUUUU"
CHRISTMAS = "LLLLDLULDLDLUULURDRUURURRRRRULULDLLULDDDLLLDDLLLULLLLLLLLLLLLLULLLLLUUUUU"


def tmux(*args):
    return subprocess.run(["tmux", "-L", SOCKET, *args], capture_output=True, text=True)


def key(name, wait):
    tmux("send-keys", "-t", SESSION, name)
    time.sleep(wait)


def level(moves, pace):
    time.sleep(1)
    while int(time.time()) % 7:
        time.sleep(0.02)
    key("Enter", 1.2)
    for move in moves:
        key(KEYS[move], pace)
    time.sleep(1.8)
    if "WIN" not in tmux("capture-pane", "-p", "-t", SESSION).stdout:
        sys.exit("the level was not won")


level(VILLAGE, 0.42)
key("Escape", 1.2)
key("Down", 0.5)
key("Down", 0.5)
level(CHRISTMAS, 0.3)
