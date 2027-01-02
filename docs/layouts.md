# Write a Home Layout

A Home layout draws the first page of Kidō (releasing soon).
A layout is Slint code in the folder `layout` beside the manifest.
It needs no build step:

```
my-layout/
├── plugin.toml
└── layout/
    ├── layout.slint      the layout, which exports the component `Layout`
    └── …                 its own .slint files and images
```

The layouts in [`layouts/`](../layouts) are the reference; start from the one closest to what you want.
The contract's own files are in [`crates/layout/contract/`](../crates/layout/contract); this page sums them up.

## What Kidō Does, and What the Layout Does

Kidō keeps the focus and the keys.
It tells the layout which game is focused and in which zone, and the layout draws that.
The manifest picks the navigation Kidō gives the layout, from Kidō's own set:

```toml
[layout]
actions = "above"     # above | none: the selected game's actions, above the row
tabs = "none"         # none | stores | groups: tabs over the row, stepped with LT and RT
frame = "switcher"    # switcher | lanes | rail: how the pages show, which Kidō draws
art = "cover"         # cover | square: the art each game of the row comes with
scroll = "stage"      # stage | row: Kidō slides the row, or the layout scrolls it
```

`Layout` gets these from Kidō:

| Property | Holds |
| --- | --- |
| `tiles`, `focused`, `zone` | The row's games and, after them, „Alle Spiele“, which opens the Library; the focused one, and where the focus is |
| `stage` | The focused game's cover at its large size, with `scroll = "stage"` only |
| `hero` | The focused game's title, tagline and facts |
| `tabs`, `tab` | The tabs' names in the player's language, and the chosen one |
| `empty`, `empty-words` | Whether the library has no game yet, and the words for that card |
| `theme` | The look's colours, the text scale, the card size and the edges to keep content between |

It gives these back:

| Property or callback | Says |
| --- | --- |
| `actions-x`, `actions-y` | Where Kidō draws the selected game's actions |
| `focused-place` | Where the focused game stands, for the launch animation |
| `hero-words` | Where the words about the selected game lie, for the dark that Kidō draws behind them over pale art |
| `activated(int)`, `tab-tapped(int)` | A tap on a game or on a tab |

Ready parts come with the contract, among them `Cover`, `RowCover`, `HeroTitle`, `Kicker`, `Facts`, `EmptyCard`, `Shoulder`, `Glass` and `Ring`.
Every layout says `api = "3.9.0"` in its manifest, as contract 3.9.0 broke the layouts of all versions before it.
What each version brought:

`Kicker` and `Shoulder` came with contract 3.1.0.
With contract 3.2.0, `Glass` got its properties `shadow` and `front`, and in the theme the `glass-block-*` colours took the place of `glass-tint`, `glass-rim` and `glass-highlight`.
Contract 3.3.0 adds the `glass-rim-*` colours and `glass-blur` to the theme, for the player's setting Transparenz, and the property `sharp` to `Glass`.
`Glass` already follows the setting.
Set `sharp: false` where it lies on a ground of your own, so that it blurs nothing there.
Contract 3.4.0 adds `accent-end` and `focus-halo` to the theme: the last colour of the accent's gradient and the outer band of the focus ring, which a look may set apart from `accent-label`.
`Ring` already uses both.
Contract 3.5.0 adds `glows` to the theme, false once the player turned the setting Leuchten off.
It says nothing about the look: one with no soft glow of its own has `glow-alpha-soft` 0 and `glows` still true.
`Ring` already follows it, and `glow-alpha-soft` is 0 while it is false.
A layout that draws another glow of its own asks `glows` first.
Contract 3.6.0 adds `left-trigger` and `right-trigger` to the theme: what the controller in use calls the buttons that step the tabs, LT and RT or L2 and R2.
A `Shoulder` whose `letters` you leave out shows the left one where it is `leading`, and the right one otherwise.
Contract 3.7.0 adds `moving-frame` to the theme: whether the colours of the focus frame turn for 20 seconds after each selection.
It's false while the player turned that off or reduced motion, and while Home isn't in front.
The preview in Settings gets it as Home would.
`Ring` already follows it: the turns start as `shown` becomes true, so give each tile a `Ring` of its own.
Bind `shown` to the focus Home gives alone.
A layout can't draw such a frame itself, as its animations end within 3 seconds.
Contract 3.8.0 ends the row with a tile of Kidō's, „Alle Spiele“, which opens the Library.
Its `covers` hold the covers of up to four games, and `missing` is true.
A tap on it calls `activated` with its index, as on a game.
While it's focused, `hero.shown` is false.
Give the tile's `covers` to `Cover`, and the four stand over its name; `RowCover` does so already.
Contract 3.9.0 needs `hero-words` of every layout and moves the names on the covers.

`hero-words` says where the words about the selected game lie.
Kidō's scrim is darkest at the left, and lighter with `frame = "lanes"`.
Where a line reaches past that over pale art, Kidō draws a soft dark ellipse behind the words, under the layout.

```slint
out property <LayoutWords> hero-words: {
    x: words.x,
    kicker: { reach: kicker.reach, top: words.y + kicker.y },
    title: { reach: title.reach, top: words.y + title.y + title.first-letters },
    facts: { reach: facts.reach, top: words.y + facts.y },
    foot: words.y + words.height,
};
```

`x` is the left of the words, and `foot` the foot of the last line.
Each line says how far it reaches from `x`, 0 while it doesn't show, and how far down the layout its first letters start.
`Kicker`, `HeroTitle` and `Facts` tell their `reach`.
`first-letters` of `HeroTitle` is how far below the part's own top its letters start.
`tagline` is the line between the title and the facts.
A layout with no words on the art declares `hero-words` and leaves it unset.

`Cover` writes the game's name at the bottom left now, at `title-size`, over art and on the fallback alike, and the art goes dark behind it as far as it's pale.
`fallback-size` is gone, and `foot-shades` takes the place of `title-length` in `LayoutTile` and `Cover`.
Give `Cover` the tile's `foot-shades`; `RowCover` does so already.
A cover of your own reads it so: it holds 25 shares of black, from 0 to 1, one for each 25th of the cover's height from the top, and a name that starts there needs the art that dark from there to the foot.
It's empty where the art shows the name or there is no art.

Contract 3.10.0 adds `touch` to the theme: the least height of an area that takes a finger, 7.5 mm on a handheld's own screen.
Center a `TouchArea` of that height on a tab or a button that's drawn smaller, and keep its width within the gaps to its neighbors.
A layout that reads `touch` says `api = "3.10.0"`.

## Contract Versions

Until Kidō's first release, the contract may change in any way, also within 3.x.
Such a change takes the next minor version, and a layout it breaks needs a fix to run again.
From the first release on, a change that breaks a layout built for the contract needs a new major version, such as 4.0.0.
A new part or property a layout may use is a new minor version.

## Reduced Motion

A player can turn motion down in Kidō's settings, and a layout must keep to that.
While `theme.reduced-motion` is true, a layout starts no animation: what would move changes at once.

Give the value its own animated property, and read that property only in full motion:

```slint
property <length> lifted: self.focused ? self.theme.focus-lift-cover : 0;
property <length> lift: self.theme.reduced-motion ? 0 : self.lifted;
animate lifted { duration: 130ms; easing: ease-out; }
y: self.rest-y + self.lift;
```

A test on `reduced-motion` inside the animated value isn't enough.
Slint still starts the animation when the focus moves, from 0 to 0, with nothing to see on screen.
Kidō's check can't find this, so look for it yourself in each `animate`.
The contract's parts, such as `RowCover` and `Ring`, keep the rule on their own.

## What Kidō Refuses

Kidō checks a layout before it installs it, and again after each update of Kidō.
A layout that breaks a rule isn't installed, and the refusal names each rule.
The main ones:

- No `FocusScope`, `TextInput`, `PopupWindow`, `Dialog`, `Timer`, menu or gesture-handler element, and no `changed` handler.
- It calls only `activated` and `tab-tapped`, and only in a `TouchArea`'s `clicked`.
- Each animation ends: at most 3 seconds and 10 iterations, both written as numbers. No call that isn't pure, such as `animation-tick()`.
- No `for` over a number and no `for` inside a `for`.
- Images are PNG, JPEG or SVG files of the layout, at most 4096 px a side, given to properties and never inside a `for`. No fonts: a layout uses Kidō's.
- At most 256 files, 8 MiB each and 32 MiB together, with names of `A-Z a-z 0-9 . _ -`.

These rules are for the layout's own files.
Kidō's parts, such as `Ring`, may do more, and pass wherever a layout uses them.

## Pack and Try It

`kidouplug.exe` comes with Kidō.

```
kidouplug install my-layout                     install the folder as it is
kidouplug install my-layout --replace           install over the last try
kidouplug pack my-layout my-layout-1.0.0.kidouplug
```

`pack` writes the package and shows its SHA-256.
The same folder always gives the same file.

