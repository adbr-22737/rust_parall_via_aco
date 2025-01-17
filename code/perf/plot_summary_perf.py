import pandas as pd 
import sys
import os
import matplotlib.pyplot as plt

def main():
    if len(sys.argv) < 2:
        print('Please give the path to one summary_perf_...csv file')
        return

    df = pd.read_csv(sys.argv[1])
    
    dashes = [(5,0), (5,5), (5,2,10,2), (6,2,1,2), (3,3), (2,1,5,1)]
    colors = ['b', 'g', 'r', 'c', 'm', 'y', 'k']
    
    plot_groups = [
    	["branches", "branch-misses"],
    	["cache-references", "cache-misses"],
    	["cycles", "stalled-cycles-frontend", "stalled-cycles-backend"],
    	["instructions"],
    	["page-faults"],
    	["context-switches"],
    	["cpu-migrations"],
    	["task-clock", "user", "sys"]
    ]

    for instance in df['instance'].unique():
        if not os.path.exists(instance):
            os.makedirs(instance)
            
        df0 = df[df['instance'] == instance]
        for algo in df0['algo'].unique():
            df1 = df0[df0['algo'] == algo]
            for group in plot_groups:
                df2 = df1[df1['name'].isin(group)]

                plt.rcParams['figure.figsize'] = (9 if len(group) < 3 else 17,4)

                plt.clf()
                plt.xlabel('nthreads')
                plt.yscale('log')
                # std_max = df2['v-std'].max()
                # print(f"{std_max}, {df2['v-mean'].min()}, {df2['v-mean'].max()}")
                # if std_max > 0:
                #     print(plt.ylim((df2['v-mean'].min()-std_max, df2['v-mean'].max() + std_max)))
                #plt.ylabel(group)
                plt.title(f"{group} for {algo} on {instance}", loc='left')

                # print(group)

                y_mins = []
                y_maxs = []

                for name in group:
                    df3 = df2[df2['name'] == name]
                    low = min(df3['v-mean'] - df3['v-std'])
                    high = max(df3['v-mean'] + df3['v-std'])
                    y_mins.append(low)
                    y_maxs.append(high)
                    
                    for i,lib in enumerate(df3['lib'].unique()):
                        df4 = df3[df3['lib'] == lib]
                        plt.errorbar(df4['nthreads'], df4['v-mean'], df4['v-std'], label=f'{name.split("-")[-1]}: {lib}', color=colors[i % len(colors)], dashes=dashes[i % len(dashes)])

                low, high = (min(y_mins), max(y_maxs))
                # plt.ylim(5000000, 40000000000)
                if low < high:
                    plt.ylim(low, high)
                    

                plt.legend(loc = (1.01,0), ncols=len(group)//3 + 1)
                plt.tight_layout()
                save_name = str(group).replace("'","").replace(", ","_").replace("[","").replace("]","")
                plt.savefig(f"{instance}/new_summary_perf_{instance}_{algo}_{save_name}.svg")
                

main()
