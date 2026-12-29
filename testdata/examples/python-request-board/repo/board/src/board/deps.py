from typing import Annotated

from fastapi import Depends, Request


def token(request: Request):
    return request.headers.get("authorization")


def page_size(size: int = 20):
    return min(size, 100)


PageSize = Annotated[int, Depends(page_size)]
