import matplotlib.pyplot as plt
import pandas as pd 

df = pd.read_csv("../measurements/test_seq_mmas_callback_ulysses16.csv", sep=",")

plt.yscale("log")
plt.plot(df['tmin'])
plt.plot(df['tmax'])
plt.savefig("ulysses16_tmin_tmax.svg")
plt.clf()

plt.yscale("linear")
plt.plot(df['global_best_cost'])
plt.savefig("ulysses16_cost.svg")
