from pydantic import BaseModel


class Member(BaseModel):
    """The form of an answer: no table."""

    name: str
