"""Sends each new booking to the open pages."""
from fastapi import APIRouter, WebSocket

router = APIRouter(prefix="/live")


@router.websocket("/bookings")
async def bookings(socket: WebSocket):
    await socket.accept()
