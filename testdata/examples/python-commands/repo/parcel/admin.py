"""The commands of the depot, with Typer."""
import typer

from parcel.users import users

app = typer.Typer()
app.add_typer(users, name="users")


@app.command()
def close_depot():
    """Closes the depot for today."""


def main():
    app()
