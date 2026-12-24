"""The command `parcel`."""

import click

from parcel import Client, Lost, Parcel


@click.command()
def main():
    Client().send(Parcel())
