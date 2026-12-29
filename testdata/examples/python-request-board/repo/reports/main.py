from dataclasses import dataclass

from fastapi import APIRouter, FastAPI
from sqlmodel import Session, select

import sales
import tables


@dataclass
class Spec:
    router: APIRouter


SPECS = [Spec(sales.router)]

app = FastAPI()
for spec in SPECS:
    app.include_router(spec.router)


@app.get("/totals")
def totals():
    with Session(tables.engine) as session:
        return session.exec(select(tables.Total)).all()
