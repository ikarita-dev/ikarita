//! The frame of a level and its head in the JSON form of the places.

use serde::Serialize;

use ikarita_core::{FramePlace, HeadPlace};

use super::Number;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FrameData {
    x: Number,
    y: Number,
    width: Number,
    height: Number,
    height_now: Number,
}

impl FrameData {
    pub(super) fn of(frame: &FramePlace) -> Self {
        FrameData {
            x: Number(frame.x),
            y: Number(frame.y),
            width: Number(frame.width),
            height: Number(frame.height),
            height_now: Number(frame.height_now),
        }
    }
}

/// `head { x, y, width, height, text }` (20b).
#[derive(Serialize)]
pub(super) struct HeadData<'a> {
    x: Number,
    y: Number,
    width: Number,
    height: Number,
    text: &'a str,
}

impl<'a> HeadData<'a> {
    pub(super) fn of(head: &'a HeadPlace) -> Self {
        HeadData {
            x: Number(head.x),
            y: Number(head.y),
            width: Number(head.width),
            height: Number(head.height),
            text: &head.text,
        }
    }
}
