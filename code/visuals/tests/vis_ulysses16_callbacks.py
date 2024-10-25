import matplotlib.pyplot as plt
import pandas as pd 

# df = pd.read_csv("../../measurements/test_seq_mmas_callback_ulysses16.csv", sep=",")
df = pd.read_csv("../../measurements/new_changes_like_paper.csv", sep=",")

plt.yscale("log")
plt.plot(df['tmin'])
plt.plot(df['tmax'])
plt.savefig("ulysses16_new_tmin_tmax.svg")
plt.clf()

plt.yscale("linear")
plt.plot(df['global_best_cost'])
plt.plot(df['iteration_best_cost'])
plt.savefig("ulysses16_new_cost.svg")
