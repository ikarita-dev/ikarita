from typing import Annotated

from fastapi import Depends, FastAPI
from sqlmodel import Session, create_engine, select

from tables import Box, Part, PartIn

engine = create_engine("sqlite:///stock.db")
app = FastAPI()


def get_session():
    with Session(engine) as session:
        yield session


SessionDep = Annotated[Session, Depends(get_session)]


def part_of(session: Session, name: str) -> Part | None:
    return session.exec(select(Part).where(Part.name == name)).first()


@app.post("/parts")
def add_part(session: SessionDep, part_in: PartIn):
    part = Part.model_validate(part_in)
    session.add(part)
    session.commit()
    session.refresh(part)
    return part


@app.put("/parts/{name}")
def take(session: SessionDep, name: str):
    part = part_of(session, name)
    part.left -= 1
    session.commit()


@app.get("/boxes/{key}/parts")
def parts_of_box(session: SessionDep, key: int):
    return session.get(Box, key).parts
