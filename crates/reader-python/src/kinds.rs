use ikarita_model::{PartKind, Role, STATIC_FOLDER};

/// An App: a project, a list of packages, a Django project or a folder of
/// scripts (32a). The reader gives each App a more exact word.
pub const PYTHON_APP: PartKind = PartKind::new("python-app", Role::App, "Python program");
/// A folder between the App folder and a kept code file (32b).
pub const PYTHON_FOLDER: PartKind = PartKind::new("python-folder", Role::Inside, "folder");
/// A kept code file (32b).
pub const PYTHON_FILE: PartKind = PartKind::new("python-file", Role::Inside, "Python file");

/// A notebook of Jupyter (32g, D638).
pub const PYTHON_NOTEBOOK: PartKind = PartKind::new("python-notebook", Role::Inside, "notebook");
/// A schedule of Celery beat (32g).
pub const CELERY_BEAT: PartKind = PartKind::new("celery-beat", Role::Job, "Celery schedule");
/// A schedule of APScheduler (32g).
pub const APSCHEDULER_JOB: PartKind = PartKind::new("apscheduler-job", Role::Job, "scheduled job");
/// A DAG of Airflow with a schedule (32g).
pub const AIRFLOW_DAG: PartKind = PartKind::new("airflow-dag", Role::Job, "Airflow DAG");

/// Each kind of the reader; the static folder is a kind of the model.
pub(crate) const KINDS: &[PartKind] = &[
    PYTHON_APP,
    PYTHON_FOLDER,
    PYTHON_FILE,
    PYTHON_NOTEBOOK,
    CELERY_BEAT,
    APSCHEDULER_JOB,
    AIRFLOW_DAG,
    STATIC_FOLDER,
];
