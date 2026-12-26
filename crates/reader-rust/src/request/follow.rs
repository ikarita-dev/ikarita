//! The way of a request through the functions (33d, "How a call is
//! followed"): the index of the outlines, the names, the values of the
//! steps and the routers. There is no compiler: only the written paths
//! and types.

mod index;
mod names;
mod routers;
mod values;

pub(crate) use index::Index;
pub(crate) use routers::{
    Answer, AxumRoute, NOT_LITERAL, OTHER, PASSED, Routers, SWITCHED, UNREADABLE,
};
pub(crate) use values::{Follower, Libraries, Value};
