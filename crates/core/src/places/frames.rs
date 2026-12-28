//! The places of the frames of a picture: the one of the open part, and the
//! quiet ones around rows.

use super::Decimal;

/// A quiet frame with its head: `17 libraries`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupPlace {
    pub text: String,
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
    pub height: Decimal,
}

/// The frame of the open part, with its height and its height of now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePlace {
    pub x: Decimal,
    pub y: Decimal,
    pub width: Decimal,
    pub height: Decimal,
    pub height_now: Decimal,
}
