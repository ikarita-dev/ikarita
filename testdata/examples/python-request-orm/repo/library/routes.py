from datetime import datetime

from fastapi import APIRouter, Depends
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import aliased

from . import answers
from .db import get_db
from .models import Loan, Member as DbMember, Tag, Tool
from .old.models import Member
from .store import Store

router = APIRouter()


@router.get("/tools")
async def tools(db: AsyncSession = Depends(get_db)):
    return (await db.execute(select(Tool).order_by(Tool.name))).scalars().all()


@router.get("/tools/names")
async def names(db: AsyncSession = Depends(get_db)):
    return (await db.execute(select(Tool.name))).scalars().all()


@router.get("/tools/{key}")
async def tool(key: int, db: AsyncSession = Depends(get_db)):
    found = await Tool.find(db, key)
    return {"name": found.name, "tags": [tag.name for tag in found.tags]}


@router.post("/loans")
async def lend(tool_id: int, member_id: int, work: AsyncSession = Depends(get_db)):
    loan = Loan(tool_id=tool_id, member_id=member_id)
    work.add(loan)
    await work.commit()


@router.patch("/loans/{key}")
async def give_back(key: int, db: AsyncSession = Depends(get_db)):
    loan = await db.get(Loan, key)
    loan.back_at = datetime.now()
    await db.commit()


@router.get("/members", response_model=list[answers.Member])
async def members(db: AsyncSession = Depends(get_db)):
    friend = aliased(DbMember)
    return (await db.execute(select(friend).where(friend.name != ""))).scalars().all()


@router.delete("/members/{key}")
async def leave(key: int, db: AsyncSession = Depends(get_db)):
    member = await DbMember.find(db, key)
    await db.delete(member)
    await db.commit()


@router.get("/members/old")
async def old_members(db: AsyncSession = Depends(get_db)):
    return (await db.execute(select(Member.card))).scalars().all()


@router.delete("/tags/{key}")
async def remove_tag(key: int, db: AsyncSession = Depends(get_db)):
    await Tag.remove(db, key)
    await db.commit()


@router.get("/any/{kind}")
async def any_of(kind: str, db: AsyncSession = Depends(get_db)):
    return await Store({"tags": Tag, "tools": Tool}[kind]).all(db)


@router.get("/kind")
async def kind_of(value: str = ""):
    return {"is_member": isinstance(value, DbMember)}
