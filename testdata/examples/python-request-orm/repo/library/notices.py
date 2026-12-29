from fastapi import APIRouter, Depends
from sqlalchemy import delete, func, select, update

from .db import get_db
from .models import Notice

router = APIRouter()


@router.delete("/{member}")
async def remove(member: int, db=Depends(get_db)):
    own = (Notice.member_id == member, Notice.text != "")
    await db.execute(delete(Notice).where(*own))
    await db.commit()


@router.post("/{member}/clean")
async def clean(member: int, db=Depends(get_db)):
    await db.execute(update(Notice).where(Notice.member_id == member).values(text=""))
    left = await db.execute(select(func.count()).where(Notice.member_id == member))
    await db.commit()
    return left.scalar()
