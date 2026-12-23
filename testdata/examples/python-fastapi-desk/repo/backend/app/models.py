"""The tables of the desk: agents and tickets."""

from sqlmodel import Field, Relationship, SQLModel


class Agent(SQLModel, table=True):
    id: int | None = Field(default=None, primary_key=True)
    tickets: list["Ticket"] = Relationship(back_populates="agent")


class Ticket(SQLModel, table=True):
    id: int | None = Field(default=None, primary_key=True)
    agent: Agent | None = Relationship(back_populates="tickets")
