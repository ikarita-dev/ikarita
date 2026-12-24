use ikarita_model::{Facts, UsesTarget};

use crate::child::PhpFiles;
use crate::{facts, run};

fn facts_of(files: &[(&str, &str)]) -> Facts {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = PhpFiles::in_memory(files);
    let found = run::run(&repo, &mut memory).expect("a run");
    facts::facts(&repo, &found, &mut memory).expect("the facts")
}

/// Each job with its facts, then what it runs.
fn jobs(facts: &Facts) -> Vec<String> {
    facts
        .parts
        .iter()
        .filter(|part| part.kind.as_str().ends_with("-schedule"))
        .map(|part| {
            let known: Vec<String> = part
                .facts
                .iter()
                .map(|fact| fact.value.clone())
                .filter(|value| !value.contains('/'))
                .collect();
            let runs: Vec<&str> = facts
                .uses
                .iter()
                .filter(|item| item.from == part.name)
                .map(|item| match &item.target {
                    UsesTarget::Part(name) => name.as_str(),
                    _ => "?",
                })
                .collect();
            format!(
                "{} | {} | {}",
                part.label,
                known.join(", "),
                runs.join(", ")
            )
        })
        .collect()
}

fn in_code(facts: &Facts) -> Vec<(&str, u32)> {
    facts
        .not_looked_for
        .iter()
        .filter(|entry| entry.text.starts_with("job"))
        .filter_map(|entry| Some((entry.text.as_str(), entry.place.as_ref()?.line?)))
        .collect()
}

const LARAVEL: &str = r#"{ "type": "project", "require": { "laravel/framework": "^13.0" }, "autoload": { "psr-4": { "App\\": "app/" } } }"#;

#[test]
fn the_schedules_of_laravel() {
    let console = "<?php
use App\\Jobs\\Prune;
use Illuminate\\Support\\Facades\\Artisan;
use Illuminate\\Support\\Facades\\Schedule;

Artisan::command('oven:clean {--deep}', function () {})->purpose('Clean')->hourly();
Schedule::command('orders:close --days=7')->dailyAt('03:10')->environments(['production', 'staging']);
Schedule::command('orders:close')->weekly()->mondays()
    ->at('13:00');
Schedule::command('model:prune')->daily()->name('prune old rows');
Schedule::job(new Prune, 'low')->everyFiveMinutes();
Schedule::job(new Gone)->daily();
Schedule::call(function () { return 1; })->cron('0 2 * * *');
Schedule::exec('node /srv/report.js --all')->days([Schedule::MONDAY, 3]);
Schedule::daily()->onOneServer()->group(function () {
    Schedule::call([Prune::class, 'all'])->at('05:00');
});
Schedule::command($name)->daily();
Schedule::command('late')->dailyAt($time);
foreach ($all as $one) { Schedule::command('fixed')->hourly(); }
";
    let command = "<?php\nnamespace App\\Console\\Commands;\nclass Close extends Command { protected $signature = 'orders:close {--days=}'; }\n";
    let facts = facts_of(&[
        ("artisan", ""),
        ("composer.json", LARAVEL),
        ("app/Console/Commands/Close.php", command),
        (
            "app/Jobs/Prune.php",
            "<?php\nnamespace App\\Jobs;\nclass Prune {}\n",
        ),
        ("routes/console.php", console),
    ]);
    assert_eq!(
        jobs(&facts),
        [
            "Gone | daily(), Gone | ",
            "Prune | daily()->at('05:00'), everyFiveMinutes(), App\\Jobs\\Prune | php-file:app/Jobs/Prune.php",
            "closure at line 13 | cron('0 2 * * *') | route-file:routes",
            "fixed | hourly(), fixed | route-file:routes",
            "node | days([Schedule::MONDAY, 3]) | route-file:routes",
            "orders:close | dailyAt('03:10'), weekly()->mondays()->at('13:00'), orders:close, orders:close --days=7, production, staging | php-file:app/Console/Commands/Close.php",
            "oven:clean | hourly(), oven:clean {--deep} | route-file:routes",
            "prune old rows | daily(), model:prune | route-file:routes",
        ]
    );
    assert_eq!(
        in_code(&facts),
        [
            ("job schedules in code", 18),
            ("job schedules in code", 19),
            ("jobs whose code is not on the map", 12),
        ]
    );
}

#[test]
fn the_kernel_and_the_bootstrap_file_of_laravel() {
    let kernel = "<?php\nnamespace App\\Console;\nclass Kernel extends K {\n protected function schedule(Schedule $schedule) { $schedule->command('a:b')->daily(); }\n protected function commands() { $this->load(__DIR__.'/Commands'); require base_path('routes/console.php'); }\n}\n";
    let bootstrap = "<?php\nreturn Application::configure()->withSchedule(function (Schedule $schedule): void { $schedule->command('c:d')->hourly(); })->create();\n";
    let facts = facts_of(&[
        ("artisan", ""),
        ("composer.json", LARAVEL),
        ("bootstrap/app.php", bootstrap),
        ("app/Console/Kernel.php", kernel),
        (
            "routes/console.php",
            "<?php\nSchedule::command('e:f')->yearly();\n",
        ),
    ]);
    let labels: Vec<String> = jobs(&facts);
    assert_eq!(
        labels,
        [
            "a:b | daily(), a:b | php-app:.",
            "c:d | hourly(), c:d | php-app:.",
            "e:f | yearly(), e:f | route-file:routes"
        ]
    );
}

#[test]
fn the_schedules_of_symfony() {
    let composer = r#"{ "type": "project", "require": { "symfony/framework-bundle": "^7.4" }, "autoload": { "psr-4": { "App\\": "src/" } } }"#;
    let task = "<?php
namespace App;
use Symfony\\Component\\Console\\Attribute\\AsCommand;
use Symfony\\Component\\Scheduler\\Attribute\\AsCronTask;
use Symfony\\Component\\Scheduler\\Attribute\\AsPeriodicTask;
#[AsCommand('app:close')]
#[AsCronTask('0 2 * * *')]
#[AsPeriodicTask(frequency: 3600)]
class Close {}
";
    let method = "<?php
namespace App;
use Symfony\\Component\\Scheduler\\Attribute\\AsCronTask;
class Tasks { #[AsCronTask('@daily')] function clean() {} #[AsCronTask(Cron::X)] function other() {} }
";
    let provider = "<?php
namespace App;
use Symfony\\Component\\Scheduler\\Attribute\\AsSchedule;
#[AsSchedule]
class Main {
    function getSchedule() {
        return (new Schedule())->add(
            RecurringMessage::every('1 day', new Report()),
            RecurringMessage::cron('5 4 * * *', new RedispatchMessage(new Report(), 'async')),
            RecurringMessage::every($time, new Report()),
        );
    }
}
";
    let facts = facts_of(&[
        ("bin/console", "#!/usr/bin/env php\n"),
        ("composer.json", composer),
        ("src/Close.php", task),
        ("src/Main.php", provider),
        ("src/Report.php", "<?php\nnamespace App;\nclass Report {}\n"),
        ("src/Tasks.php", method),
    ]);
    assert_eq!(
        jobs(&facts),
        [
            "Report | 1 day, 5 4 * * *, App\\Report | php-file:src/Report.php",
            "Tasks::clean | @daily, App\\Tasks | php-file:src/Tasks.php",
            "app:close | 0 2 * * *, 3600, App\\Close | php-file:src/Close.php",
        ]
    );
    assert_eq!(
        in_code(&facts),
        [("job schedules in code", 10), ("job schedules in code", 4)]
    );
}
