//! The rules of the facts of a relation (02b): which are exact, which have a name, which only read, and which are a dependency of a manifest.

use super::FactKind;

impl FactKind {
    /// True when the fact gives an exact relation (02b, D48).
    #[must_use]
    pub const fn is_exact(self) -> bool {
        matches!(
            self,
            FactKind::CargoDependency
                | FactKind::GoImport
                | FactKind::PackageDependency
                | FactKind::Import
                | FactKind::ClassName
                | FactKind::Binding
                | FactKind::ServedFolder
                | FactKind::Package
                | FactKind::Consumes
                | FactKind::Runs
                | FactKind::CallsRoute
                | FactKind::CallsAction
                | FactKind::RunsRoute
                | FactKind::ShowsPage
                | FactKind::IncludesTemplate
                | FactKind::LoadsScript
                | FactKind::SendsMail
        )
    }

    /// True when an item of `found` of the fact has a name: the binding
    /// name, the served folder, the package, the queue or the handler.
    #[must_use]
    pub const fn has_name(self) -> bool {
        matches!(
            self,
            FactKind::Binding
                | FactKind::ServedFolder
                | FactKind::ServedFolderAbove
                | FactKind::Package
                | FactKind::Consumes
                | FactKind::Runs
                | FactKind::Address
                | FactKind::Calls
                | FactKind::CallsRoute
                | FactKind::CallsAction
                | FactKind::Constant
                | FactKind::ClassName
                | FactKind::ReadsFolder
        ) || self.is_of_request()
    }

    /// True for a fact of the path of a request (33b): its name is the
    /// route, the template, the script or the file of the settings.
    #[must_use]
    pub const fn is_of_request(self) -> bool {
        matches!(
            self,
            FactKind::RunsRoute
                | FactKind::ShowsPage
                | FactKind::IncludesTemplate
                | FactKind::LoadsScript
                | FactKind::UsesSetting
                | FactKind::SendsMail
        )
    }

    /// True when the code of `from` sends a request to the code of `to`.
    #[must_use]
    pub const fn is_call(self) -> bool {
        matches!(
            self,
            FactKind::Calls | FactKind::CallsRoute | FactKind::CallsAction
        )
    }

    /// True when the fact says that a Worker serves a folder (19d): its
    /// `found` has the folder as its name.
    #[must_use]
    pub const fn is_served(self) -> bool {
        matches!(self, FactKind::ServedFolder | FactKind::ServedFolderAbove)
    }

    /// True when the code of `from` only takes what is in `to`, a folder of
    /// files: a change of the code cannot change the folder (07c, D546).
    #[must_use]
    pub const fn only_reads(self) -> bool {
        self.is_served() || matches!(self, FactKind::ReadsFolder)
    }

    /// True when the fact is a dependency in a manifest: the code of the
    /// used app runs in the app that names it (07e, D136).
    #[must_use]
    pub const fn is_dependency(self) -> bool {
        matches!(
            self,
            FactKind::CargoDependency | FactKind::PackageDependency
        )
    }
}
