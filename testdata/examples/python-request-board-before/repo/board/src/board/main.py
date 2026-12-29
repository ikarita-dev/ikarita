import uvicorn

from .server import Board, create_app


def main():
    uvicorn.run(create_app(Board("board.db")), port=8000)
