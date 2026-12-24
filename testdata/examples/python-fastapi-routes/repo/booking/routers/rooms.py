"""Lists the rooms and changes one room."""
from fastapi import APIRouter

from booking.cache import cache

router = APIRouter(prefix="/rooms", tags=["rooms"])


@router.get("")
def rooms():
    # A call with the name of a method is no route.
    return cache.get("/rooms")


@router.post("/", status_code=201)
async def add():
    return {}


@router.put("/{room_id}")
@router.patch("/{room_id}")
def change(room_id: int):
    return {}


@router.delete(
    "/{room_id}",
    status_code=204,
)
def remove(room_id: int):
    return None
