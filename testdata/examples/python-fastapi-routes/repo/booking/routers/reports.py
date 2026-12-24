"""Makes the reports of a month."""
from fastapi import APIRouter

from booking.config import settings

router = APIRouter(prefix=settings.REPORTS)


@router.get("/{month}")
def report(month: str):
    return {}
