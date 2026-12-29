from sqlalchemy.ext.asyncio import async_sessionmaker, create_async_engine

engine = create_async_engine("sqlite+aiosqlite:///library.db")
Session = async_sessionmaker(engine)


async def get_db():
    async with Session() as session:
        yield session
