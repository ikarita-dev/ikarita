"""Opens, reads and closes the tickets."""

from fastapi import APIRouter, Depends

from app import crud
from app.core.db import get_session
from app.models import Ticket

router = APIRouter(prefix="/tickets")


@router.get("/{ticket_id}")
def read_ticket(ticket_id: int, session=Depends(get_session)) -> Ticket:
    return crud.read(session, ticket_id)
