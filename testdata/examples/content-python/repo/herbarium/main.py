"""Answers the questions about the plants."""
from fastapi import FastAPI

from herbarium import names, stories

app = FastAPI()


@app.get("/plants/{name}/story")
def story(name: str):
    return stories.read(name)


@app.post("/plants")
def plant(photo: bytes):
    return names.guess(photo)
