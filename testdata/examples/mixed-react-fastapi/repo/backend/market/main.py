"""Starts the API and serves the pages."""
from fastapi import FastAPI

from market.config import settings
from market.routers import carts, stalls

app = FastAPI()
app.include_router(stalls.router, prefix=settings.API_PREFIX)
app.include_router(carts.router, prefix=settings.API_PREFIX)


@app.get("/{rest:path}")
def page(rest: str):
    return "the page"
