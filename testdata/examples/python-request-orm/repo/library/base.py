from sqlalchemy import delete, select
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column


class Base(DeclarativeBase):
    id: Mapped[int] = mapped_column(primary_key=True)

    @classmethod
    async def find(cls, db, key):
        return (await db.execute(select(cls).where(cls.id == key))).scalars().first()

    @classmethod
    async def remove(cls, db, key):
        await db.execute(delete(cls).where(cls.id == key))


class Named(Base):
    __abstract__ = True

    name: Mapped[str] = mapped_column(index=True)
