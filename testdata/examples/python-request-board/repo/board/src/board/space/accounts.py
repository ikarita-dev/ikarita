from fastapi import FastAPI

from .. import store
from ..server import Board


def install(app: FastAPI, board: Board) -> None:
    @app.get("/welcome")
    async def welcome(name: str):
        return await board.db.read(store.authenticate, name)
