"""Starts the app.

The manual of the printer is at https://manual.printer-docs.dev.
"""
import uvicorn
from fastapi import FastAPI

from postcards import pictures, printer

app = FastAPI()


@app.post("/cards")
def send(card: dict):
    return printer.send(pictures.crop(card))


if __name__ == "__main__":
    uvicorn.run(app, port=8100)
