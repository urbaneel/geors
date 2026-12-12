# urbaneel/geors

Fork of [Fanna1119/geors](https://github.com/Fanna1119/geors) used by
[Urbaneel](https://urbaneel.com) (Cyprus and Athens public transport) in place
of Photon + Nominatim: place search, reverse geocoding and the tags of a place
card. Upstream has had no commits since 2026-10-23, so fixes live here; the
generally useful ones are worth offering upstream.

## What differs from upstream

Search
- Greek accent folding in the analyzer (`greek.rs`): "λευκωσια" finds
  "Λευκωσία" (Greek is usually typed without the tonos).
- Greeklish (`greeklish.rs`): Greek names are also indexed under a lossy Latin
  key, and Latin query words are folded the same way, so "texniki",
  "techniki", "sidagma", "abelokipi", "lefkosia" find the Greek names.
- Category words (`category.rs`): "airport", "hospital", "νοσοκομείο",
  "cemetery", … find places of that kind and boost them when the other query
  words name the place.
- Major places first also with a focus point or bbox, for 1–5 letters, blended
  with a full search when there are too few ("lar" → Larnaca, not a street
  named Larnakos next to the user). `major_first_boost` in `[ranking]`.
- After a typo match, later phases fill the page ("kanika busness center" also
  lists other business centres).
- Short multi-word names indexed joined ("mymall" → My Mall).
- Named `landuse=residential` (housing complexes) are places.
- Like Nominatim's import style: `natural=coastline` and railway tracks
  (`rail`, `razed`, …) are not places; named metro / tram lines stay.
- `GEORS_WIKI_WEIGHT` (import time, default 0.35 as upstream; we use 0.7):
  weight of Wikipedia importance, lifts well-known POIs ("tombs" → Tombs of
  the Kings).

Reverse geocoding
- `--bare-buildings` (import flag, stored with the source): buildings without
  name or address are imported too, as unnamed houses that only reverse
  geocoding finds — in Cyprus 91 % of the buildings in OSM carry no number,
  so a tap on a house was answered with the bus stop on the pavement. They are
  not in the text index. Cyprus: 91 k → 325 k places, index 32 → 72 MB.
- Distance to areas: 0 inside the polygon, else to its outline (was: to the
  centre), so a tap inside a building is in that building.
- A search with only a bbox checks each hit's centre in the scorer instead of
  building a bitset of everything in the box (region-wide boxes): ordinary
  queries got faster (p50 4.9 → 2.6 ms), queries that end up in the typo
  phases slower (worst seen: a keyboard-mash query, 24 → 270 ms).

Output
- `properties.extra` with OSM tags for a place card, like Photon's extra tags:
  opening hours, phone, website, email, cuisine, wikidata, wikipedia, url,
  brand, operator, wheelchair, internet access, stars, description, image.
  `FORMAT_VERSION` 11: re-import after upgrading.

CLI
- `geors health`: exit 0 when the local server answers `/status` (container
  health check; the image has no shell or curl).

## Release

Tag `vX.Y.Z-urbaneel.N` (upstream version + our patch level) on `main`:

```sh
git tag v0.1.0-urbaneel.1 && git push origin v0.1.0-urbaneel.1
```

`release.yml` runs the tests and pushes `ghcr.io/urbaneel/geors:0.1.0-urbaneel.1`
and `:latest` for linux/amd64 and linux/arm64 (the server is arm64), each built
on a native runner. The server pulls it with the token of
`urbaneel/infrastructure`, so the package must be readable by that repository
(package settings → Manage Actions access) or public.

## Data on the server

```sh
# Cyprus: --default-country CY keeps the UK bases (Akrotiri, Dhekelia), which
# are outside Cyprus' boundary in OSM.
GEORS_WIKI_WEIGHT=0.7 geors import geofabrik:europe/cyprus --default-country CY \
    --importance wikimedia-importance.csv.gz
GEORS_WIKI_WEIGHT=0.7 geors import geofabrik:europe/greece \
    --importance wikimedia-importance.csv.gz
geors serve --config geors.toml   # [updates] enabled: daily Geofabrik diffs, hot reload
```

Import flags are stored with each source, so updates re-import the same way;
`GEORS_WIKI_WEIGHT` must stay in the server's environment.

## Keeping up with upstream

```sh
git fetch upstream && git merge upstream/main
```
