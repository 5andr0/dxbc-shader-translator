# dxbc-shader-translator

`d2r-shader-translator` is a shader translation service. It takes compiled Direct3D shader bytecode (DXBC) and
translates it to WGSL and SPIR-V for a wgpu renderer. The work is done by the
[iridia](https://crates.io/crates/iridia) crates (DXBC lifting) and naga (WGSL / SPIR-V output). The crates in this
repository prepare the inputs for those crates, check the results, and answer the renderer's requests.

The program runs as a separate process. A renderer starts it, writes a request file into a cache folder and reads the
result file back (or keeps one worker process per cache and talks to it over stdin/stdout with `serve`). The renderer
does not link this program.

The program contains no game data: no shader bytecode, no translated shader text and no tables copied from game files.
Every shader it translates comes from the player's own game installation at run time, passed in by the renderer.
Diablo II: Resurrected is a trademark of Blizzard Entertainment, Inc. This project is not affiliated with or endorsed by
Blizzard Entertainment.

## Usage

```
d2r-shader-translator run <cache root> <request.req.json>   translate one request, write its result next to it
d2r-shader-translator serve   a worker process: requests on stdin, results on stdout
d2r-shader-translator warm <cache root> [--until-stdin-closes]   translate every logged request that has no result yet
                                                                 (with the flag: exit as soon as stdin closes)
d2r-shader-translator verify <cache root>   run every cached request again and compare the results byte for byte
d2r-shader-translator cache-id | identity   print the cache id / the program identity
```

Results are cached under `<cache root>/t-<cache id>/`. The cache id is a hash of everything that decides the output:
the source files of every path crate in the build, the locked versions of every registry crate, the toolchain and the
target settings.

## Repository layout

| Path | Contents |
|---|---|
| `crates/d2r-shader-translator` | the program (`src/main.rs`); `build.rs` computes the build part of the cache id |
| `crates/d2r-shader`, `crates/d2r-shader-client` | shader data definitions, request and result forms, the result cache |
| `crates/d2r-shader-iridia`, `tools/iridia-terrain53` | the crates that drive iridia and naga |
| `SOURCE.json` | the source revision of the package files (see "Source") |
| `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `rust-toolchain.toml` | workspace, locked versions, build flags, toolchain |
| `LICENSE`, `LICENSE-MIT`, `NOTICES.md`, `STRUCTURED-ZSTD-NOTICE`, `licences/` | licence texts, notices and the licences of the linked crates |

## Build

Windows x64 with the MSVC build tools, Git and the Rust toolchain named in `rust-toolchain.toml` (rustup installs it
automatically):

```
cargo build --locked --release -p d2r-shader-translator
```

The program is `target/x86_64-pc-windows-msvc/release/d2r-shader-translator.exe`. Cargo fetches the forked iridia,
naga and primase-naga crates from the public fork commits pinned in `Cargo.toml` (`[patch.crates-io]`, see
`NOTICES.md`) and every other crate from crates.io at the versions in `Cargo.lock`. The playtest distribution is built
exactly this way (`--release`, target `x86_64-pc-windows-msvc`).

## Source

The crates are developed together with a renderer in a private repository and exported here for every distributed
build. `SOURCE.json` names the source revision, the git tree of each package directory at that revision and the
exported files. The export contains every file the translator build compiles, byte for byte; only each package
`Cargo.toml` differs (its licence line, and no default features: the defaults name renderer-only modules that are not
part of this repository). Tests and the renderer's in-process modules are not exported. Each distribution names the
commit of this repository its translator was built from.

## Licence

The program as a whole is licensed under the GNU General Public License, version 3 or (at your option) any later
version (`LICENSE`), because it links the GPL-3.0-or-later iridia crates. `crates/d2r-shader-iridia` and
`tools/iridia-terrain53` are GPL-3.0-or-later. `crates/d2r-shader`, `crates/d2r-shader-client` and the project's code in
`crates/d2r-shader-translator` are also available under the MIT licence (`LICENSE-MIT`). Third-party crates keep their
own licences: `licences/rust-crates.txt` lists every linked crate with its licence; `licences/rust-crate-licenses.txt`
and `licences/standard-licences/` hold the texts. `NOTICES.md` describes the forked crates.
