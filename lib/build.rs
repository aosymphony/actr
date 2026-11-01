//! EMBED THE CATALOGUE: every `specs/catalogs/**/*.yaml` and every
//! `specs/video/*.md` of this repo is compiled into actr-lib
//! (`actr_lib::catalogue()`), so `aoex actr` answers without an installed
//! copy of the files. A change to any of them rebuilds it.
fn main() {
    acds_embed::write();
}
