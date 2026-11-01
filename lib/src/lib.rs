//! acpc-lib — AO ACADEMY, PARTNER CERTIFICATION (a member of the academy suite
//! acds): the partner certifications of the AO Academy (operator, administrator, advanced): the courses behind each, the exams — questions drawn from pools by a seed, a passing score, practical tasks graded by an aoex command — validity and recertification, the partner tiers and the partner first-level support course AOP121.
//!
//! The catalogue is this repo's `specs/catalogs` (and `specs/video`),
//! compiled in; it is read with the suite's vocabulary and checked by the
//! suite's check (acds-lib).

pub use acds_lib::Catalogue;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));
}

/// The family name.
pub const FAMILY: &str = "acpc";

/// The catalogue compiled into this library.
pub fn catalogue() -> Catalogue {
    Catalogue::member(FAMILY, embedded::EMBEDDED, embedded::EMBEDDED_VIDEO)
}

#[cfg(test)]
mod tests;
