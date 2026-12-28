# lapin

[![Chat on Miaou][s1]][l1]

[s1]: https://miaou.dystroy.org/static/shields/room.svg
[l1]: https://miaou.dystroy.org/3

A game in which you move a rabbit trying to reach grass without being eaten or fired at.

This is the Asciiverse edition: `PATCHES.md` lists what it changes. The game and its sixteen levels are Denys Séguret's, from https://github.com/Canop/lapin

![citadel-corner](img/citadel-corner.png)

## Get Lapin

    av install lapin

or, from a clone of this repository, with the rust toolchain:

    cargo install --locked --path .

It needs a terminal of 80x24 or more, with 256 colors. The mouse is only for the level editor.

## Play the included campaign

Just start

    lapin

then choose the level you want to play.

![village](img/village.png)

Use the arrow keys to try move your Lapin (rabbit) to a patch of green grass.

It's better to have one unix account per player as the game remembers what levels have been won.

If the colors are hard to tell apart, `lapin play -c` draws the animals as letters: `F` is a fox, `W` a wolf, `H` a hunter, `S` a sheep, `K` the knight.

## Get help

Type `?` at any time to get the help screen:

![help](img/help.png)

Your kids don't need to read it: they'll remember the rules if you explain them once.

## Play another campaign or level

If you downloaded another file, you may do

    lapin play that-other-file.mpack

## Create a level

To create a level, do

    lapin edit your_new_file.mpack

To edit it later, use the same command. To play it: `lapin play your_new_file.mpack`.

The level editor is basically a paint program where the ink can be made of foxes, water, etc. You may also click on the name to change it.

![sapin](img/sapin.png)

Note: Lapin understands JSON and MessagePack (mpack) formats. When you want to manually edit a file, the JSON format is more convenient. The MessagePack one is more compact.

## Your files

A level given by its name alone, like above, is in the `levels` folder of `$XDG_STATE_HOME/lapin` (usually `~/.local/state/lapin`; on Windows `%LOCALAPPDATA%\lapin`), unless the current folder has a file with that name. For any other place, give a path: `lapin edit ./sapin.mpack`. The editor says where it saved.

The levels you won are in the file `wins` of the same folder.

`LOG_LEVEL=info lapin 2>lapin.log` writes a log of the session; `debug` adds the keys.

## Create a campaign

Do

    lapin campaign new my_campaign.json

to create a new empty campaign. It's a clear JSON file you'll manually edit to reference level files (just put their name, for example "sapin" when you have a "sapin.mpack" level file in the same directory).

## Pack a campaign

You don't have to distribute your campaign as a bunch of files. You may pack it, which embeds both the index and the levels into one unique file. You do so by running

    lapin campaign pack my_unpacked_campaign.json my_new_packed_campaign.mpack

(it would be possible but pointless to use JSON for the packed campaign too)
