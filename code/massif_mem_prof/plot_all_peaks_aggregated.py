import pandas as pd
import matplotlib.pyplot as plt

instance='lin318'

df = pd.read_csv("all_peaks.csv", delimiter=" ")

# only lin318
df = df[df['instance'] == instance]
# no ssp-unchecked
df = df[df['lib'] != 'ssp-unchecked']
# no cgms: ssp
df = df[(df['algo'] != 'cgms') | (df['lib'] != 'ssp')]

df = df.groupby(['instance', 'nthreads', 'algo']).agg({'total(B)': ['mean', 'std']}).reset_index()
df.columns = ['instance', 'nthreads', 'algo', 'total_mean', 'total_std']

theo = pd.read_csv('theoretical.csv', delimiter=' ')
# only lin318
theo = theo[theo['Instance'] == instance]

theo = theo.groupby(['Instance', 'Nthreads', 'Algo']).agg({'Total (B)': ['mean', 'std']}).reset_index()
theo.columns = ['instance', 'nthreads', 'algo', 'total_mean', 'total_std']

colors=['b', 'g', 'r', 'c']
dashes=[(3,2), (2,1,3,1), (3,1,1,1), (6,4)]

plt.clf()
plt.title(f'peak memory usage on {instance}')
plt.xlabel('nthreads')
plt.ylabel('peak memory usage in B')

for i, (algo, t_data) in enumerate(theo.groupby('algo')):
    plt.plot(t_data['nthreads'], t_data['total_mean'], label=f'theoretical-{algo}', dashes=dashes[i % len(dashes)], alpha=0.5, color=colors[i % len(colors)])
for i, (algo, a_data) in enumerate(df.groupby('algo')):
    plt.errorbar(a_data['nthreads'], a_data['total_mean'], a_data['total_std'], label=algo, dashes=dashes[i % len(dashes)], color=colors[i % len(colors)])

plt.legend()
plt.savefig(f'summary-plot-tm_{instance}.svg')