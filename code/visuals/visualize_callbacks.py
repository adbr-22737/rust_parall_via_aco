import pandas as pd
import matplotlib.pyplot as plt

def load_callbacks(file_path):
    df = pd.read_csv(file_path, sep=',', skiprows=21)
    return df

df = load_callbacks("../test.csv")