import uvicorn
from fastapi import FastAPI

from . import notices, routes

app = FastAPI()
app.include_router(routes.router)
app.include_router(notices.router, prefix="/notices")


def start():
    uvicorn.run(app)
