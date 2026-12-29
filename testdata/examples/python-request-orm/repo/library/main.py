import uvicorn
from fastapi import FastAPI

from . import routes
from .api.main import api

app = FastAPI()
app.include_router(routes.router)
app.include_router(api)


def start():
    uvicorn.run(app)
