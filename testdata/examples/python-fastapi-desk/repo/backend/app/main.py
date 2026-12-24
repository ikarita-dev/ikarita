"""The API of the help desk."""

from fastapi import FastAPI
from fastapi.staticfiles import StaticFiles

from app.api.main import api_router
from app.core.config import settings

app = FastAPI(title="Desk")
app.include_router(api_router, prefix=settings.API_PREFIX)
app.mount("/static", StaticFiles(directory="app/static"), name="static")
