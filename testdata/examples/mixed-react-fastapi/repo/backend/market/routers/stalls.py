"""Lists the stalls of the market."""
from fastapi import APIRouter

router = APIRouter(prefix="/stalls")


@router.get("/")
def stalls():
    return []


@router.get("/{stall_id}")
def stall(stall_id: int):
    return {}
