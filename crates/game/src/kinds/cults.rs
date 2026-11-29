//! The Cults' kinds (`factions/cults/`): the Recruit, the Militant and the Gunner, the Recruitment Hall, the Storage
//! and the Armory, and every other kind of the design: the Gunworks, the Garrison, the Chop Shop, the Machine Shop,
//! the Airstrip, the Scrap Hangar, the Altar, the Temple, the Cathedral and the Shrine; the Disciple, the Seeker, the
//! Sparrow, the Hand of Heaven and the Prayer-mobile. Their labels follow [`Planned::label`]'s rules (a one-word name's
//! first and last letters, a name of more words its initials), but where those are another's: the Gunner's "GU" ("GR"
//! is the Grenadier's), the Garrison's "GA" ("GN" the Generator's), the Shrine's "SR" ("SE" the Storage's), the
//! Airstrip's "AP" and the Seeker's "SKR" ("SR" the Shrine's, "SK" the Skysling's). A building of the Construct menus
//! keeps the label its entry had. The armed units have the BasicCombatUnit template.
//!
//! [`Planned::label`]: crate::command_ui::interface::templates::Planned::label

pub mod airstrip;
pub mod altar;
pub mod armory;
pub mod bastion;
pub mod cathedral;
pub mod chop_shop;
pub mod disciple;
pub mod garrison;
pub mod gunner;
pub mod gunworks;
pub mod hand_of_heaven;
pub mod machine_shop;
pub mod militant;
pub mod pilgrim;
pub mod prayer_mobile;
pub mod recruit;
pub mod recruitment_hall;
pub mod scrap_hangar;
pub mod seeker;
pub mod shrine;
pub mod sparrow;
pub mod storage;
pub mod temple;
