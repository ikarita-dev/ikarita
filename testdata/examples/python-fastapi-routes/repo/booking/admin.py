"""The app of the staff, below /admin."""
from fastapi import FastAPI

app = FastAPI()


@app.get("/bookings")
def bookings():
    return []
