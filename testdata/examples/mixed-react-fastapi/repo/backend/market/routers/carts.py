"""Keeps the cart of a visitor."""
from fastapi import APIRouter

router = APIRouter(prefix="/carts")


@router.post("/{cart_id}/items")
def add(cart_id: int):
    return {}
