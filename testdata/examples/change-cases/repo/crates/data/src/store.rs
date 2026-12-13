//! Stores the rows of the app.

/// The number of rows.
pub fn rows() -> usize {
    memory::count()
}




mod memory {
    //! Keeps the rows in memory.

    /// The number of rows in memory.
    pub fn count() -> usize {
        0
    }
}
