"""Adds and removes the people of the depot."""
import typer

users = typer.Typer()


@users.command("add")
def add_user(name: str):
    """Adds one person."""
