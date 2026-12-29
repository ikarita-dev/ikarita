from fastapi import Depends, FastAPI

from . import store
from .db import Database
from .deps import token
from .routes import help_pages

# The functions that a second try cannot hurt. No request runs one from here.
SAFE = {store.forget, store.search}


class Board:
    def __init__(self, path: str):
        self.db = Database(path)


def create_app(board: Board) -> FastAPI:
    app = FastAPI()
    db = board.db

    async def current(value):
        return await db.read(store.authenticate, value)

    @app.get("/v1/health")
    async def health():
        await db.read(lambda c: c.execute("SELECT 1"))
        return {"ok": True}

    @app.get("/v1/notes")
    async def list_notes(marked: bool = False):
        return await db.read(store.notes, marked)

    @app.post("/v1/notes")
    async def add_note(body: str, value=Depends(token)):
        member = await current(value)
        await db.write(store.add_note, body, member)

    @app.delete("/v1/notes/{note}")
    async def remove_note(note: int, value=Depends(token)):
        await current(value)
        await db.write(store.remove_note, note)

    @app.get("/v1/search")
    async def search(words: str):
        return await db.read(store.search, words)

    app.include_router(help_pages.router, prefix="/v1")
    return app
