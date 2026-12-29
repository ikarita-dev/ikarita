from sqlmodel import Field, SQLModel, create_engine

engine = create_engine("sqlite:///reports.db")


class Total(SQLModel, table=True):
    id: int | None = Field(default=None, primary_key=True)
    amount: int
