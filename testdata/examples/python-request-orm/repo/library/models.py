from datetime import datetime

from sqlalchemy import Column, ForeignKey, String, Table
from sqlalchemy.orm import Mapped, mapped_column, relationship

from .base import Base, Named

tool_tags = Table(
    "tool_tags",
    Base.metadata,
    Column("tool_id", ForeignKey("tools.id")),
    Column("tag_id", ForeignKey("tags.id")),
)


class Member(Named):
    __tablename__ = "members"

    email: Mapped[str] = mapped_column(String(120), unique=True)
    loans = relationship("Loan", back_populates="member", cascade="all, delete-orphan")


class Tool(Named):
    __tablename__ = "tools"

    loans = relationship("Loan", back_populates="tool", lazy="selectin")
    tags = relationship("Tag", secondary=tool_tags)


class Tag(Named):
    __tablename__ = "tags"


class Loan(Base):
    __tablename__ = "loans"

    tool_id: Mapped[int] = mapped_column(ForeignKey("tools.id"))
    member_id: Mapped[int] = mapped_column(ForeignKey("members.id"))
    back_at: Mapped[datetime | None]
    tool = relationship("Tool", back_populates="loans")
    member = relationship("Member", back_populates="loans")


class Notice(Base):
    __tablename__ = "notices"

    member_id: Mapped[int] = mapped_column(ForeignKey("members.id"))
    text: Mapped[str]


class Draft(Base):
    """No request uses it."""

    __tablename__ = "drafts"

    text: Mapped[str]
