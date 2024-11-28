import pandas as pd 
import sys
import os
import matplotlib.pyplot as plt

def main():
    if len(sys.argv) < 2:
        print('Please give the path to one summary_perf_...csv file')
        return

    df = pd.read_csv(sys.argv[1])

    for instance in df['instance'].unique():
        if not os.path.exists(instance):
            os.makedirs(instance)
            
        df0 = df[df['instance'] == instance]
        for algo in df0['algo'].unique():
            df1 = df0[df0['algo'] == algo]
            for name in df1['name'].unique():
                df2 = df1[df1['name'] == name]

                plt.clf()
                plt.xlabel('nthreads')
                plt.ylabel(name)
                plt.title(f"{name} for {algo} on {instance}")

                for lib in df2['lib'].unique():
                    df3 = df2[df2['lib'] == lib]
                    plt.errorbar(df3['nthreads'], df3['v-mean'], df3['v-std'], label=lib)

                plt.legend()
                plt.savefig(f"{instance}/summary_perf_{instance}_{algo}_{name}.svg")
                

main()