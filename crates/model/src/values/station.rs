machine_values! {
    /// What a part is on the path of a request (33a, "The stations of a
    /// request"), in the order of the path. A reader gives it from a fact
    /// of the code, never from a name only.
    Station {
        /// The file or the folder that gives the routes.
        WayIn = "way-in",
        /// The code that a route runs.
        Answer = "answer",
        /// The code of the models.
        Data = "data",
        /// The folder of the templates.
        Page = "page",
        /// The folder of the files for the browser.
        Browser = "browser",
    }
}
