#!/bin/sh
# Records the 100x30 catalog preview, asciiverse/lapin.cast
# (hub/RECORDING.md): The Village and Christmas, played by asciiverse/drive.py
# in a tmux pane (own socket, no status line, no user config) that asciinema
# records. castend.py ends it on the game. Needs asciinema 3 and tmux.
#   asciiverse/record-preview.sh target/release/lapin [out.cast]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=${2:-$here/lapin.cast}
home=$(mktemp -d)
sock=lapinrec$$
trap 'tmux -L $sock kill-server 2>/dev/null; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/lapin"
cd "$home"  # nothing in the recording names a local path
export HOME="$home" XDG_STATE_HOME="$home/state" XDG_DATA_HOME="$home/data" \
  PATH="$home/bin:$PATH" USER=player LOGNAME=player \
  TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8
tmux -L "$sock" -f /dev/null new-session -d -s rec -x 100 -y 30 "lapin" \; \
  set -g status off \; set -g escape-time 0
sleep 1
(sleep 2
 python3 -I "$here/drive.py" "$sock" rec || touch "$home/failed"
 tmux -L "$sock" kill-server) &
drive=$!
asciinema rec --headless --overwrite -q --window-size 100x30 --idle-time-limit 2 \
  --capture-env "TERM,COLORTERM,LANG" --title "Lapin" \
  --command "tmux -L $sock attach -t rec" "$home/raw.cast" || true
wait "$drive" || true
[ ! -e "$home/failed" ]
python3 -I "$here/castend.py" "$home/raw.cast" "$out" 20 60
