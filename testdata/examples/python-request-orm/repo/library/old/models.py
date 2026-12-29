from sqlalchemy.orm import Mapped

from ..base import Base


class Member(Base):
    """The members of the paper cards: the same class name, another table."""

    __tablename__ = "old_members"

    card: Mapped[str]
