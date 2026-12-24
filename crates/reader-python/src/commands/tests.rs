use crate::routes::tests::items;

fn commands(files: &[(&str, &str)]) -> Vec<String> {
    items(files)
}

#[test]
fn a_group_of_click_with_a_script() {
    let found = commands(&[
        (
            "pyproject.toml",
            "[build-system]\n[project]\nname = 'parcel'\n[project.scripts]\nparcel = 'parcel.cli:cli'\nother = 'gone:main'\n",
        ),
        ("parcel/__init__.py", ""),
        ("parcel/__main__.py", "from parcel.cli import cli\ncli()\n"),
        (
            "parcel/cli.py",
            "import click\nfrom .more import users, late_cmd\n@click.group()\ndef cli(): pass\n@cli.command('send')\n@click.option('--x')\ndef anything(): pass\n@cli.command\ndef show_all(): pass\ncli.add_command(users)\ncli.add_command(late_cmd, name='later')\n@bot.command()\ndef ping(): pass\n",
        ),
        (
            "parcel/more.py",
            "import click\n@click.group()\ndef users(): pass\n@users.group()\ndef roles(): pass\n@roles.command(name=NAME)\ndef add(): pass\n@click.command()\ndef late_cmd(): pass\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "parcel parcel/cli.py:4",
            "parcel send parcel/cli.py:7",
            "parcel show-all parcel/cli.py:9",
            "parcel later parcel/more.py:9",
            "parcel users roles … parcel/more.py:7",
            "? commands with a name that is not a fixed text parcel/more.py:7",
        ]
    );
}

#[test]
fn the_apps_of_typer_and_the_programs_of_files() {
    let found = commands(&[
        ("desk/__init__.py", ""),
        ("desk/__main__.py", "from .app import app\napp()\n"),
        (
            "desk/app.py",
            "import typer\nfrom .users import users\napp = typer.Typer()\napp.add_typer(users, name='users')\n@app.command()\ndef open_now(): pass\n",
        ),
        (
            "desk/users.py",
            "from typer import Typer\nusers = Typer()\n@users.command('add')\ndef x(): pass\n",
        ),
        (
            "one.py",
            "import typer\napp = typer.Typer()\n@app.command()\ndef main(): pass\nif __name__ == '__main__':\n    app()\n",
        ),
        (
            "two.py",
            "import typer\napp = typer.Typer()\n@app.callback()\ndef all(): pass\n@app.command()\ndef main(): pass\nif __name__ == '__main__':\n    app()\n",
        ),
        (
            "tool.py",
            "import argparse, click\np = argparse.ArgumentParser()\ns = p.add_subparsers()\n@click.command()\ndef lost(): pass\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "python -m desk desk/__main__.py:0",
            "python -m desk open-now desk/app.py:6",
            "python -m desk users add desk/users.py:4",
            "python one.py one.py:4",
            "… lost tool.py:5",
            "python two.py main two.py:6",
            "? commands of argparse tool.py:3",
            "? commands with a name that is not a fixed text tool.py:5",
        ]
    );
}

#[test]
fn the_commands_of_flask_and_django() {
    let found = commands(&[
        (
            "app.py",
            "from flask import Flask, Blueprint\nfrom flask.cli import AppGroup\napp = Flask(__name__)\nbp = Blueprint('users', __name__)\nno = Blueprint('no', __name__, cli_group=None)\ngroup = AppGroup('db')\n@app.cli.command('seed')\ndef seed(): pass\n@bp.cli.command()\ndef add_user_command(): pass\n@no.cli.command('flat')\ndef flat(): pass\n@group.command()\ndef drop(): pass\napp.cli.add_command(group)\ndef register(app):\n    @app.cli.group()\n    def translate(): pass\n    @translate.command()\n    def update(): pass\n",
        ),
        (
            "shop/management/commands/close_orders.py",
            "class Command(BaseCommand): pass\n",
        ),
        ("shop/management/commands/_base.py", "class Command: pass\n"),
        ("shop/management/commands/words.py", "x = 1\n"),
    ]);
    assert_eq!(
        found,
        [
            "flask db drop app.py:14",
            "flask flat app.py:12",
            "flask seed app.py:8",
            "flask translate update app.py:20",
            "flask users add-user app.py:10",
            "manage.py close_orders shop/management/commands/close_orders.py:1",
        ]
    );
}
