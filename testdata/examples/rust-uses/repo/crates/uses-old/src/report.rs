//! The report.

use core_old::order::Order;
use summary::Line;

pub struct Report {
    pub order: Order,
    pub line: Line,
}

pub fn first() -> ::summary::Line {
    ::summary::Line
}
