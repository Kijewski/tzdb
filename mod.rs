// GENERATED FILE
// ALL CHANGES MADE IN THIS FOLDER WILL BE LOST!

// SPDX-License-Identifier: MIT-0 OR MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2022-2026 René Kijewski <crates.io@k6i.de>

#![allow(unknown_lints)]
#![allow(clippy::pedantic)]

#[cfg(all(test, not(miri)))]
mod test_all_names;

pub(crate) mod by_name;
mod raw_tzdata;
mod tz_names;
mod tzdata;

/// All defined time zones statically accessible
pub mod time_zone;

/// The version of the source Time Zone Database
pub const VERSION: &str = "2026f";

/// The SHA512 hash of the source Time Zone Database (using the "Complete Distribution")
pub const VERSION_HASH: &str = "a4151af1aeb9989dd513901a8cc23ed9ca49c3471255b4f48bf5347a35f1107ac1b9a7d0cb35ac70d168dcbacb32dc97caa6bfcb6585fb5a4970cbf73c4bf857";

#[allow(unreachable_pub)] // false positive
pub use self::tz_names::TZ_NAMES;
