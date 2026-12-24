from fastapi import APIRouter

from app.models import Agent

router = APIRouter(prefix="/agents")


@router.get("/")
def agents() -> list[Agent]:
    from app.crud import all_agents

    return all_agents()
