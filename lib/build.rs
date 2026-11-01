//! EMBED THE CATALOGUE: every `specs/catalogs/**/*.yaml` and every
//! `specs/video/*.md` of this repo is compiled into acpc-lib
//! (`acpc_lib::catalogue()`), so `aoex acpc` answers without an installed
//! copy of the files. A change to any of them rebuilds it.
fn main() {
    acds_embed::write();
}
