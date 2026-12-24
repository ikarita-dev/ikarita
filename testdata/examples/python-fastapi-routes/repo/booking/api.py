"""Collects the routers of the first version of the API."""
from fastapi import APIRouter

from booking.routers import reports, rooms

api_router = APIRouter()
api_router.include_router(rooms.router)
api_router.include_router(reports.router, tags=["reports"])
