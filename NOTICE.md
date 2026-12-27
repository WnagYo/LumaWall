## Credits

* The offline map uses [Natural Earth 1:110m land](https://www.naturalearthdata.com/downloads/110m-physical-vectors/110m-land/), [public domain](https://www.naturalearthdata.com/about/terms-of-use/). tools/land.py extracts and quantizes polygon rings for the viewer.

* The Rust source code is licensed under MIT. The project uses eframe/egui, image, kamadak-exif, heifer, fcs-raw, resvg, rusqlite, bundled SQLite, ureq, rustls, sha2 and other Rust crates under their respective licenses. See Cargo.lock and the bundled third-party license file in binary distributions.
* src/cities.tsv contains a modified subset of [GeoNames cities15000](https://download.geonames.org/export/dump/) (2026-12-26), © [GeoNames](https://www.geonames.org/), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The dataset was filtered to coordinates, Chinese and Latin-script display names and country code with tools/cities.py. Display names prefer a Chinese alias where available. No endorsement is implied.
* The sample illustration sheet was generated for this project with OpenAI image generation. Its labels are illustrative. The application uses locally installed fonts.
