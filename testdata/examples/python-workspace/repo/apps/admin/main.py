"""The page where the accountant changes a rate."""

import streamlit as st
from acme.tax.rates import RATE

st.write(RATE)
