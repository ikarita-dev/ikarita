"""Makes the labels of the parcels."""
import click

from parcel import config


@click.group()
def labels():
    """Works with labels."""


@labels.command()
def new():
    """Makes a label."""


@labels.command(config.EXTRA)
def extra():
    """Has a name that the settings give."""
