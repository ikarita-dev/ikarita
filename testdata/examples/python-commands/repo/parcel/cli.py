"""The commands that a sender types."""
import click

from parcel.labels import labels


@click.group()
def cli():
    """Sends parcels."""


@cli.command()
@click.argument("town")
def send(town):
    """Sends one parcel."""


@cli.command("where")
def where_is_it():
    """Shows where a parcel is."""


@cli.command()
def print_all_cmd():
    """Prints each parcel."""


cli.add_command(labels)
