//! actr-lib — AO ACADEMY, CUSTOMER TRAINING (a member of the academy suite
//! acds): the customer courses of the AO Academy from introduction to advanced (AO101 … AO324): modules and lessons (video, lab, quiz, reading), labs graded by an aoex command, the video scene plans and their build.
//!
//! The catalogue is this repo's `specs/catalogs` (and `specs/video`),
//! compiled in; it is read with the suite's vocabulary and checked by the
//! suite's check (acds-lib).

pub use acds_lib::Catalogue;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
}

/// The family name.
pub const FAMILY: &str = "actr";

/// The catalogue compiled into this library.
pub fn catalogue() -> Catalogue {
    Catalogue::member(FAMILY, embedded::EMBEDDED, embedded::EMBEDDED_VIDEO)
}

#[cfg(test)]
mod tests;
