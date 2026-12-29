from fastapi import APIRouter

from tables import engine

router = APIRouter()


@router.get("/sales/{year}")
def sales(year: str):
    with engine.connect() as conn:
        return conn.exec_driver_sql(f"SELECT * FROM {year}_sales").all()
