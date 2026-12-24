"""Shows the page of one room."""
from fastapi import APIRouter, Request
from fastapi.templating import Jinja2Templates

router = APIRouter()
templates = Jinja2Templates(directory="booking/templates")


@router.get("/rooms/{room_id}/page")
def page(request: Request, room_id: int):
    return templates.TemplateResponse(request=request, name="room.html")
