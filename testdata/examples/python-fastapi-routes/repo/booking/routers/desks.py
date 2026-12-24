"""Lists the desks of a room."""
from fastapi import APIRouter

BASE = "/desks"
router = APIRouter()


@router.get(BASE)
def desks():
    return []


@router.get(f"{BASE}/{{desk_id}}")
def desk(desk_id: int):
    return {}
