import uvicorn

from ..server import Board, create_app
from .accounts import install


class Dispatcher:
    def __init__(self):
        self.inner = None

    async def start(self):
        board = Board("/data/board.db")
        app = create_app(board)
        install(app, board)
        self.inner = app

    async def __call__(self, scope, receive, send):
        if self.inner is None:
            await self.start()
        await self.inner(scope, receive, send)


if __name__ == "__main__":
    uvicorn.run(Dispatcher(), port=7860)
