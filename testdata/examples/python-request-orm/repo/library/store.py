from sqlalchemy import select


class Store:
    """A store of any class: the code says the class only when it runs."""

    def __init__(self, model):
        self.model = model

    async def all(self, db):
        return (await db.execute(select(self.model))).scalars().all()
