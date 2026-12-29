from fastapi import APIRouter

from .. import notices

api = APIRouter()
api.include_router(notices.router, prefix="/notices")
