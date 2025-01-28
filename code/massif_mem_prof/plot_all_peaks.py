import pandas as pd
import matplotlib.pyplot as plt

df = pd.read_csv("all_peaks.csv", delimiter=" ")

df = df.groupby(['instance', 'nthreads', 'algo', 'lib']).agg({'total(B)': 'mean'}).reset_index()
df.columns = ['instance', 'nthreads', 'algo', 'lib', 'total(B)']

for (instance, algo), i_data in df.groupby(['instance', 'algo']):
    plt.clf()
    plt.title(f'memory usage for {algo} on {instance}')
    plt.xlabel('nthreads')
    plt.ylabel('peak memory usage in B')

    for lib, l_data in i_data.groupby('lib'):
        plt.plot(l_data['nthreads'], l_data['total(B)'], label=lib)

    plt.legend()
    plt.savefig(f'summary/{instance}/plot-tm_{algo}_{instance}.svg')