import pandas as pd
import matplotlib.pyplot as plt

df = pd.read_csv("test_tokio.csv",sep=",")

df = df.groupby(["n"]).agg({"wall-t": ["mean", "std"]}).reset_index()
df.columns = ["n", "mean", "std"]
# print(df)
seq_mean = df['mean'][0]
df['speedup'] = seq_mean / (df['mean'] / df['n'])
df['eff'] = df['speedup'] / df['n']
print(df)

plt.fill_between(df['n'], df['mean']+df['std'], df['mean']-df['std'],color="#9090ff")
plt.plot(df['n'], df['mean'], color="#0000ff", dashes=(3,1))
plt.show()

plt.plot(df['n'], df['eff'])
plt.show()

plt.plot([1,24], [1,24], color="#909090", dashes=(1,1))
plt.plot(df['n'], df['speedup'])
plt.show()
