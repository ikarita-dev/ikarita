from fastapi import APIRouter

from app.api.routes import agents, tickets

api_router = APIRouter()
api_router.include_router(tickets.router)
api_router.include_router(agents.router)
