import pandas as pd
import matplotlib.pyplot as plt

df = pd.read_csv("summary.csv")

df.sort_values('nants', inplace=True)

costs = df[df['name'] == 'cost']
times = df[df['name'] == 'seq_mmas']

print(costs)
print(times)

for instance in costs['instance'].unique():
    i_costs = costs[costs['instance'] == instance]
    plt.clf()
    plt.xlabel('num_ants')
    plt.ylabel('cost of best found solution')
    plt.title(f'costs for cellular and mmas over num_ants ({instance})')
    cell = i_costs[i_costs['algo'] == 'cellular']
    plt.errorbar(cell['nants'], cell['mean'], cell['std'], label='cellular')
    mmas = i_costs[i_costs['algo'] == 'mmas']
    plt.errorbar(mmas['nants'], mmas['mean'], mmas['std'], label='mmas')
    plt.legend()
    plt.savefig(f'cellular-vs-mmas_{instance}_cost.svg')

    i_times = times[times['instance'] == instance]
    plt.clf()
    plt.xlabel('num_ants')
    plt.ylabel('execution time in µs')
    plt.title(f'execution times for cellular and mmas over num_ants ({instance})')
    cell = i_times[i_times['algo'] == 'cellular']
    plt.errorbar(cell['nants'], cell['mean'], cell['std'], label='cellular')
    mmas = i_times[i_times['algo'] == 'mmas']
    plt.errorbar(mmas['nants'], mmas['mean'], mmas['std'], label='mmas')
    plt.legend()
    plt.savefig(f'cellular-vs-mmas_{instance}_time.svg')