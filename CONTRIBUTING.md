# Contributing

The repository holds the source of each plugin, the packages and the list of official plugins for Kidō (releasing soon):

```
index.toml        Kidō's list: each plugin's id, name, category, version, api, package, SHA-256 and signature
layouts/<id>/     the source of each Home layout
devices/<id>/     the source of each device plugin
sources/<id>/     the source of each source plugin
crates/layout/    the layout check, which Kidō builds too
crates/package/   what a package may hold and how it is written, which Kidō builds too
crates/signature/ the signature of a listed package and the key Kidō trusts, which Kidō builds too
wit/              the interfaces of the WebAssembly categories
packages/         every listed package; a file here never changes
xtask/            the check and the packer that CI runs
docs/             the guides for plugin writers
```

To change a plugin:

1. Change its source under `layouts/<id>/`, `devices/<id>/` or `sources/<id>/`.
2. Raise `version` in its `plugin.toml`. Leave `index.toml` and `packages/` alone.
3. Open a pull request.

CI checks that the list, the packages and the sources fit each other, and that the source packs.
For a plugin with code it first builds the component, `plugin.wasm`, for `wasm32-wasip2`.
The compiler, the dependencies and the release profile are fixed here, so the same source gives the same package.
A new compiler or dependency can change the component, and CI then asks for a new version of the plugin.
So Dependabot updates the crates that decide a package's bytes only for a security fix ([`dependabot.yml`](.github/dependabot.yml)).
Take their other updates by hand, together with a new version of each plugin whose package changes.
The build writes the cargo home as `/cargo`, so any Linux host gives the same component.
A Windows build still writes its paths with backslashes, so on Windows the check builds a plugin with code but doesn't compare it with its package: CI does.
CI also runs the check Kidō runs on a Home layout at the install, from [`crates/layout/`](crates/layout), which is the code Kidō itself builds.
An SVG gets the time Kidō gives it there: 10 seconds, and 60 seconds for all of a layout's SVGs.
Kidō's check of the manifest isn't part of it, nor the memory limit Kidō sets for drawing an SVG on Windows, so install a new plugin with [`kidouplug`](docs/layouts.md#pack-and-try-it) once before you open the pull request.
After the merge it packs the new version, adds the file to `packages/` and updates the plugin's entry in `index.toml`.
Then it signs the entry: ed25519 over the plugin's id, its version and the package's SHA-256.
Only the job that signs holds the key, the secret `PLUGIN_SIGNING_KEY` of the environment `publish`, which only `main` gets.
That job runs OpenSSL and no code of this repository.
A new key needs a new `KIDOU` in `crates/signature/` and a Kidō built with it.
The same pull request removes every `signature` line from `index.toml`, so the next run signs each entry again.
Players get it the next time they open "Add plugins".

A new plugin also needs its `[[plugin]]` entry in `index.toml`, with its `id`, `name`, `category` and `about` only: CI adds `version`, `api`, `package`, `sha256` and `signature`.
Write `about` as one line in English and in German, `about = { en = "…", de = "…" }`: Kidō shows the one in its language.
Write the German as a German would say it, not as a translation of the English.
Kidō offers a listed plugin only where it runs the plugin's `api`.
Until it has that entry, CI checks and builds the source, and writes no package.
A new plugin with code also needs its folder in `members` of the root [`Cargo.toml`](Cargo.toml).

Run the same check yourself with a Rust toolchain. It builds Slint's compiler, which on Linux needs fontconfig's development files (`libfontconfig-dev`):

```
cargo xtask check
```

