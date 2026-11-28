//! The Cults' panels: the pool buildings' ([`armory`], slice M5-F2), the Armory's first, which choose the kind of
//! Recruit an order uses before the order (design change 0337), the Cathedral's next (slice M5-N4a); the Recruit's
//! ([`recruit`], slice M5-J1, design change 0322), with its two Construct menus ([`construct_menu`], design change
//! 0327); the Garrison's, its Eject All ([`garrison`], slice M5-N2); the Altar's, a unit type and a state before the
//! order ([`altar`], slice M5-N1b); the Disciple's, the BasicCombatUnit's with its spell in R ([`disciple`], slice
//! M5-N4a, the spell slice M5-N4b's); the Temple's, its research keys, its releases of one Recruit and its Eject All
//! ([`temple`], slice M5-N3); the Shrine's, its two casts, its releases of one Recruit and its Eject All ([`shrine`],
//! slice M5-N5); the Airstrip's, the pool buildings' with its Sparrow's Q named "Build Sparrow" ([`airstrip`], slice
//! M5-N7); the Chop Shop's, the pool buildings' with its Seeker's Q named "Build Seeker" ([`chop_shop`], slice M5-N6).
//! (M6-CP) The Pilgrim's, a glider's with Drop and Unload All ([`pilgrim`]).
//! The Recruitment Hall's is the Production template (slice M5-C).

pub mod airstrip;
pub mod altar;
pub mod armory;
pub mod chop_shop;
pub mod construct_menu;
pub mod disciple;
pub mod garrison;
pub mod pilgrim;
pub mod recruit;
pub mod shrine;
pub mod temple;
