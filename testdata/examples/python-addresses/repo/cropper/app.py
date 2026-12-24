"""Crops a picture."""
from flask import Flask

app = Flask(__name__)


@app.post("/crop")
def crop():
    return {}


app.run(port=8200)
