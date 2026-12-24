"""Tries new answers. No app includes this router."""
from fastapi import APIRouter

router = APIRouter(prefix="/drafts")


@router.get("/{draft_id}")
def draft(draft_id: int):
    return {}
