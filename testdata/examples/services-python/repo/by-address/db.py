from sqlalchemy import create_engine

engine = create_engine("mysql+pymysql://shop:not-a-real-password@db.acme.dev/shop")
