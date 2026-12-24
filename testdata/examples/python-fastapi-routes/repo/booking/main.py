"""Starts the app and puts each router in its place."""
from fastapi import FastAPI
from fastapi_users import FastAPIUsers
from starlette.staticfiles import StaticFiles

from booking import admin, live, pages
from booking.api import api_router
from booking.config import settings
from booking.health import check
from booking.routers import desks, rooms

app = FastAPI()
users = FastAPIUsers()

app.include_router(api_router, prefix=settings.API_PREFIX)
# The first address of the rooms still works.
app.include_router(rooms.router, prefix="/old")
for router in (desks.router, live.router, pages.router):
    app.include_router(router)
app.include_router(users.get_auth_router(), prefix="/auth")
app.mount("/admin", admin.app)
app.mount("/static", StaticFiles(directory="static"), name="static")
app.add_api_route("/health", check, methods=["GET", "HEAD"])


@app.get("/")
def home():
    return {"name": "booking"}


@app.api_route("/echo", methods=["GET", "POST"])
def echo():
    return {}
