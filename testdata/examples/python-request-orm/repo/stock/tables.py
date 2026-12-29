from sqlmodel import Field, Relationship, SQLModel


class PartBox(SQLModel, table=True):
    part_id: int = Field(foreign_key="part.id", primary_key=True)
    box_id: int = Field(foreign_key="box.id", primary_key=True)


class PartBase(SQLModel):
    name: str
    left: int = 0


class Part(PartBase, table=True):
    id: int | None = Field(default=None, primary_key=True)
    boxes: list["Box"] = Relationship(back_populates="parts", link_model=PartBox)


class Box(SQLModel, table=True):
    id: int | None = Field(default=None, primary_key=True)
    shelf: str
    parts: list[Part] = Relationship(back_populates="boxes", link_model=PartBox)


class PartIn(PartBase):
    """The form of a request: no table."""
