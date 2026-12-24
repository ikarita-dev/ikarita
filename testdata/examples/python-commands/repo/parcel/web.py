"""A small site with its own commands."""
from flask import Blueprint, Flask

app = Flask(__name__)
stock = Blueprint("stock", __name__)


@app.cli.command("seed")
def seed():
    """Fills the database."""


@stock.cli.command()
def count():
    """Counts the parcels in the depot."""
