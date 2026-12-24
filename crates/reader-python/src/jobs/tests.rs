use ikarita_model::{FactName, Role, UsesTarget};

use crate::apps::PyFiles;
use crate::paths::Repo;
use crate::{facts, run};

/// The jobs of a repository: `kind label | times | command -> file:line`,
/// and the entries of the jobs with `?`.
fn jobs(files: &[(&str, &str)]) -> Vec<String> {
    let mut files = files.to_vec();
    files.push(("requirements.txt", ""));
    let mut paths: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    paths.sort();
    let repo = Repo::new(&paths);
    let mut code = PyFiles::in_memory(&files);
    let run = run::run(&repo, &mut code).expect("a run");
    let facts = facts::facts(&repo, &run, &code).expect("the facts");
    let mut found = Vec::new();
    for part in facts.parts.iter().filter(|part| part.role == Role::Job) {
        let of = |name: FactName| {
            let list = part.facts.iter().filter(|fact| fact.name == name);
            list.map(|fact| fact.value.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        };
        let runs: Vec<String> = facts
            .uses
            .iter()
            .filter(|fact| fact.from == part.name)
            .map(|fact| {
                let UsesTarget::Part(to) = &fact.target else {
                    panic!("a part");
                };
                let to = to.as_str().rsplit(':').next().unwrap_or_default();
                format!(" -> {to}:{}", fact.place.line.unwrap_or(0))
            })
            .collect();
        found.push(format!(
            "{} | {} | {}{}",
            part.name.as_str(),
            of(FactName::LocalSchedule),
            of(FactName::Command),
            runs.concat()
        ));
    }
    for entry in &facts.not_looked_for {
        if let Some(place) = &entry.place {
            let line = place.line.unwrap_or(0);
            found.push(format!("? {} {}:{line}", entry.text, place.path));
        }
    }
    found
}

#[test]
fn the_schedules_of_celery() {
    let found = jobs(&[
        (
            "shop/celery.py",
            "from celery import Celery\nfrom celery.schedules import crontab\nfrom datetime import timedelta\nfrom .tasks import close, mail\napp = Celery('shop')\napp.conf.beat_schedule = {\n    'close-day': {'task': 'shop.tasks.close', 'schedule': crontab(hour=7,\n        minute=30)},\n    'mail': {'task': 'send-mail', 'schedule': 30.0},\n    'gone': {'task': 'other.tasks.x', 'schedule': timedelta(days=1)},\n    'open': {'task': 'shop.tasks.close', 'schedule': EVERY},\n    KEY: {'task': 'shop.tasks.close', 'schedule': 5},\n}\napp.conf.beat_schedule['late'] = {'task': close.name, 'schedule': 60 * 5}\n@app.on_after_configure.connect\ndef setup(sender, **kwargs):\n    sender.add_periodic_task(crontab(minute=0), mail.s('a'), name='hourly')\n    sender.add_periodic_task(10, close.si())\n    for t in LIST:\n        sender.add_periodic_task(10, t.s())\n",
        ),
        (
            "shop/tasks.py",
            "from celery import shared_task\n@shared_task\ndef close(): pass\n@shared_task(name='send-mail')\ndef mail(x): pass\n",
        ),
        ("shop/__init__.py", ""),
        (
            "shop/settings.py",
            "CELERY = {'beat_schedule': {'mail': {'task': 'send-mail', 'schedule': 60}}}\nCELERY_BEAT_SCHEDULE = make()\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "celery-beat:close | each 10 s | close -> shop/tasks.py:18",
            "celery-beat:close-day | crontab(hour=7, minute=30) | shop.tasks.close -> shop/tasks.py:7",
            "celery-beat:gone | timedelta(days=1) | other.tasks.x",
            "celery-beat:hourly | crontab(minute=0) | mail -> shop/tasks.py:17",
            "celery-beat:late | 60 * 5 | close -> shop/tasks.py:14",
            "celery-beat:mail | each 30 s; each 60 s | send-mail -> shop/tasks.py:9",
            "? job schedules in code shop/celery.py:11",
            "? job schedules in code shop/celery.py:12",
            "? job schedules in code shop/celery.py:20",
            "? job schedules in code shop/settings.py:2",
            "? jobs whose code is not on the map shop/celery.py:10",
        ]
    );
}

#[test]
fn the_schedules_of_apscheduler_and_airflow() {
    let found = jobs(&[
        (
            "run.py",
            "from apscheduler.schedulers.blocking import BlockingScheduler\nfrom apscheduler.triggers.cron import CronTrigger\nfrom work import clean, count\ns = BlockingScheduler()\ns.add_job(clean, 'cron', hour=3, minute='*/5', id='night')\ns.add_job(count, CronTrigger.from_crontab('0 2 * * *', timezone='UTC'))\ns.add_job('work:clean', trigger='interval', minutes=5, replace_existing=True)\ns.add_job(count, 'date', run_date=x)\ns.add_job(count)\nclass C:\n    def go(self): s.add_job(self.run, 'interval', hours=1)\ns.add_job(count, 'interval', hours=N)\n@s.scheduled_job('interval', minutes=10)\ndef tick(): pass\n",
        ),
        ("work.py", "def clean(): pass\ndef count(): pass\n"),
        (
            "dags/sales.py",
            "from airflow import DAG\nfrom airflow.decorators import dag\nwith DAG('daily_sales', schedule='@daily', catchup=False) as d: pass\nold = DAG(dag_id='old', schedule_interval='0 5 * * 1')\nDAG('hand', schedule=None)\nDAG('data', schedule=[asset])\nDAG('one', schedule='@once')\nDAG('open', schedule=WHEN)\n@dag(schedule='@hourly')\ndef report(): pass\n",
        ),
        ("other.py", "queue.add_job(f, 'cron', hour=3)\n"),
    ]);
    assert_eq!(
        found,
        [
            "airflow-dag:daily_sales | @daily |  -> dags/sales.py:3",
            "airflow-dag:old | 0 5 * * 1 |  -> dags/sales.py:4",
            "airflow-dag:report | @hourly |  -> dags/sales.py:9",
            "apscheduler-job:clean | interval(minutes=5) | work:clean -> work.py:7",
            "apscheduler-job:count | CronTrigger.from_crontab('0 2 * * *', timezone='UTC') | count -> work.py:6",
            "apscheduler-job:night | cron(hour=3, minute='*/5') | clean -> work.py:5",
            "apscheduler-job:run | interval(hours=1) | run -> run.py:11",
            "apscheduler-job:tick | interval(minutes=10) | tick -> run.py:13",
            "? job schedules in code dags/sales.py:8",
            "? job schedules in code run.py:12",
        ]
    );
}
