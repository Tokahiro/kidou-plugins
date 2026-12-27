# Kidō Plugins

[![CI](https://github.com/Tokahiro/kidou-plugins/actions/workflows/ci.yml/badge.svg)](https://github.com/Tokahiro/kidou-plugins/actions/workflows/ci.yml)

These are the official plugins for Kidō, a home app for Windows 11's Xbox mode on gaming handhelds.
They add Home layouts, cover art and facts about your games.
The guides and interfaces for writing your own plugin are here too.

![The six Home layouts, each with its name: Mondlicht, Traumbild, Prozession, Schattenspiel, Schrein and Regal.](docs/img/layouts.jpg)

*Drawn with a test library. The painted covers stand in for the games' own art.*

## Plugins

- Six layouts for the Home screen: [Mondlicht](layouts/moonlight), [Traumbild](layouts/dreamscape), [Prozession](layouts/procession), [Schattenspiel](layouts/shadowplay), [Schrein](layouts/shrine) and [Regal](layouts/regal). Schattenspiel and Schrein come with Kidō
- [SteamGridDB](sources/steamgriddb) finds square covers, and any cover, background or logo a game lacks, with your own SteamGridDB key
- [IGDB](sources/igdb) says how long a Steam or GOG game takes to beat, with your own Twitch app
- [PCGamingWiki](sources/pcgamingwiki) says how well a Steam, GOG, Epic or Xbox game supports controllers, high frame rates, ultrawide screens and HDR

Kidō has no release yet, so you can't install a plugin today.
You don't need the GOG Galaxy plugin on Kidō's list: Kidō shows GOG games by itself, and with the plugin each one shows twice.
It's there as a test of store plugins, and its source is part of Kidō's own code.
The plugin for [OneXConsole](devices/onexconsole), the app of the OneXPlayer handhelds, isn't on the list until it's tested on one.

## Rules

Kidō holds plugins to these, from this repository or from elsewhere:

- Plugins for stores, game info, devices and game events are WebAssembly and run in a sandbox.
  They reach only what they ask for, such as folders, registry keys and web addresses.
  Before the install, Kidō lists what a plugin reads, opens and connects to: two lines of each, then a count of the rest.
- They can read those folders and have Kidō start a program in them, but they can't write to them.
- They run only while Kidō calls them, for at most 10 seconds a call, so they take no processor time in between.
- A Home layout is Slint code outside that sandbox, and reaches no files of yours and no network.
  Kidō refuses a layout with a timer or an animation that never ends.

SteamGridDB, IGDB and PCGamingWiki are asked through their public APIs.
The GOG Galaxy and OneXConsole plugins read those programs' own databases, which are not documented, so an update of the program can break them.

## Installation

1. In Kidō, open Settings > Stores > Plugins and choose "Add plugins".
2. Choose a plugin, read what it may do, and install it.
3. Restart Kidō when it asks.

You choose a layout under Settings > Appearance > Home layout, and paste the keys of SteamGridDB and IGDB from the clipboard under Settings > Plugins.

Every plugin on Kidō's list is signed, and Kidō refuses a package that was changed after that.
Kidō hasn't checked a plugin from elsewhere.
To install one anyway, turn on "External plugins" under Settings > Stores, then press X in "Add plugins" and pick its file or folder.

## Documentation

- [Plugin categories](docs/categories.md): what each kind of plugin may do, and its manifest
- [Write a Home layout](docs/layouts.md): Slint code that needs no build step
- [Interfaces for plugins with code](wit)
- [How plugins are built, checked and signed here](CONTRIBUTING.md)

Until Kidō's first release, an update of Kidō can break a layout you wrote.

## License

[GPL-3.0-only](LICENSE).
If you give others a changed plugin, it needs the same license.
The facts from PCGamingWiki are under [CC BY-NC-SA 3.0](https://creativecommons.org/licenses/by-nc-sa/3.0/).
These plugins are not affiliated with SteamGridDB, IGDB, Twitch, PCGamingWiki, GOG or One-Netbook (OneXPlayer).
