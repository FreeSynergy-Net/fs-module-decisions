//! The closed refusals of the review rules.
//!
//! Pattern: Closed word set (each refusal has one stable code).

/// Why a class table or a rule is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The table holds no class (nothing could be answered, so nothing is allowed).
    NoClass,
    /// Two classes have the same `depth`: the order of the classes would be a guess.
    DepthNotUnique,
    /// Two classes have the same name.
    NameNotUnique,
    /// A class needs at least one landable row.
    NoLandableRow,
    /// A class asks for more different advisors than it has landable rows.
    TooManyAdvisors,
    /// A class has no different advisor at all.
    NoAdvisor,
    /// A class asks for more landable rows than different advisors: the gate counts one row per different advisor, so the two numbers are equal.
    MoreRowsThanAdvisors,
    /// A class that is read in full needs at least two rows from two different advisors.
    FullReadNeedsTwo,
}

impl Refusal {
    /// The stable word of the refusal.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NoClass => "review-no-class",
            Self::DepthNotUnique => "review-depth-not-unique",
            Self::NameNotUnique => "review-name-not-unique",
            Self::NoLandableRow => "review-no-landable-row",
            Self::TooManyAdvisors => "review-too-many-advisors",
            Self::NoAdvisor => "review-no-advisor",
            Self::MoreRowsThanAdvisors => "review-more-rows-than-advisors",
            Self::FullReadNeedsTwo => "review-full-read-needs-two",
        }
    }
}
