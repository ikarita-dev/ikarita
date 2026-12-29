from fastapi import APIRouter

from ..deps import PageSize

router = APIRouter(prefix="/help")


@router.get("/words")
def words(size: PageSize):
    return ["note", "mark", "member"][:size]
