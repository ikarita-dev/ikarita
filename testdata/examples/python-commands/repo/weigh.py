"""Weighs one parcel."""
import typer

app = typer.Typer()


@app.command()
def main(name: str):
    """Weighs it."""


if __name__ == "__main__":
    app()
