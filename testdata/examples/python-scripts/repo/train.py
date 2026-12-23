"""Trains the model on the words."""

import torch
import wandb
from model import Net

exec(open("configurator.py").read())
