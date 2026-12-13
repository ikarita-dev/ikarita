//! The admin pages of the shop.

/// The panel of the admin.
#[allow(dead_code)]
mod panel {
    //! Shows the state of the shop.

    mod widgets {
        pub fn clock() {}
    }
}

mod admin {
    mod users;
}

#[path = "store_impl.rs"]
mod store;

#[path = "extra"]
pub mod tools {
    mod helper;
}

mod r#type;
