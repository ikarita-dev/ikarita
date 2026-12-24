"""Names a plant with the trained model."""
import joblib
import pandas as pd

from herbarium.config import DATA_DIR

model = joblib.load("models/plants.joblib")
latin = pd.read_csv(DATA_DIR / "latin_names.csv")


def guess(photo):
    return latin.loc[model.predict([photo])[0]]


def save(rows):
    # The app writes this file: it is no content.
    with open("exports/rows.csv", "w") as file:
        file.write(rows)
