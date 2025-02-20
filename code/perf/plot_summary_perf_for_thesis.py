import pandas as pd 
import sys
import os
import matplotlib.pyplot as plt

dashes = [(5,0), (5,5), (5,2,10,2), (6,2,1,2), (3,3), (2,1,5,1)]
colors = ['b', 'g', 'r', 'c', 'm', 'y', 'k']

def cycles_cellular_d198():
    if len(sys.argv) < 2:
        print('Please give the path to one summary_perf_...csv file')
        return

    df = pd.read_csv(sys.argv[1])
            
    df2 = df[(df['instance'] == 'd198') & (df['algo'] == 'cellular') & (df['name'].isin(["cycles", "stalled-cycles-frontend", "stalled-cycles-backend"]))]
    
    plt.rcParams['figure.figsize'] = 9,6#(9 if len(group) < 3 else 17,4)
    plt.clf()
    # plt.yscale('log')
    fig, ax = plt.subplots(2,1)
    ax[1].set_xlabel('nthreads')
    ax[0].set_yscale('log')
    ax[1].set_yscale('log')
    fig.suptitle("(stalled) cycles for cellular on d198")

    y_mins = []
    y_maxs = []

    for pos,name in [(0,"cycles"), (0,"stalled-cycles-frontend"), (1,"stalled-cycles-backend")]:
        df3 = df2[df2['name'] == name]
        low = min(df3['v-mean'] - df3['v-std'])
        high = max(df3['v-mean'] + df3['v-std'])
        y_mins.append(low)
        y_maxs.append(high)
        
        for i,lib in enumerate(df3['lib'].unique()):
            df4 = df3[df3['lib'] == lib]
            ax[pos].errorbar(df4['nthreads'], df4['v-mean'], df4['v-std'], label=f'{name.split("-")[-1]}: {lib}', color=colors[i % len(colors)], dashes=dashes[i % len(dashes)])


    low, high = (min(y_mins), max(y_maxs))
    # plt.ylim(5000000, 40000000000)
    if low < high:
        ax[0].set_ylim(low, high)
        ax[1].set_ylim(low, high)
        

    fig.legend(bbox_to_anchor=(1.3, 0.9))#loc = (1.01,0))
    fig.tight_layout()
    # plt.show()
    save_name = "cycles_cellular_d198"
    fig.savefig(f"for-thesis_{save_name}.svg", bbox_inches='tight')
                

# cycles_cellular_d198()

def cache_cellular_all_instances():
    if len(sys.argv) < 2:
        print('Please give the path to one summary_perf_...csv file')
        return

    df = pd.read_csv(sys.argv[1])
            
    df1 = df[(df['algo'] == 'cellular') & (df['name'].isin(["cache-references", "cache-misses"]))]
    
    plt.rcParams['figure.figsize'] = 9,6#(9 if len(group) < 3 else 17,4)
    plt.clf()
    # plt.yscale('log')
    fig, ax = plt.subplots(2,2)
    ax[1][0].set_xlabel('nthreads')
    ax[1][1].set_xlabel('nthreads')
    fig.suptitle("cache references and misses for cellular (local)")

    # y_mins = []
    # y_maxs = []

    for i,j,instance in [(0,0,'eil51'), (0,1,'kroA100'), (1,0,'d198'), (1,1,'lin318')]:
    
        df2 = df1[df1['instance'] == instance]
        low = min(df2['v-mean'] - df2['v-std'])
        high = max(df2['v-mean'] + df2['v-std'])
        if low < high:
            ax[i][j].set_ylim(low,high)

        ax[i][j].set_yscale('log')
        ax[i][j].set_title(instance)

        for name in ["cache-references", "cache-misses"]:
            df3 = df2[df2['name'] == name]
            # low = min(df3['v-mean'] - df3['v-std'])
            # high = max(df3['v-mean'] + df3['v-std'])
            # y_mins.append(low)
            # y_maxs.append(high)
            
            for idx,lib in enumerate(df3['lib'].unique()):
                df4 = df3[df3['lib'] == lib]
                if instance == 'eil51':
                    # with label
                    ax[i][j].errorbar(df4['nthreads'], df4['v-mean'], df4['v-std'], label=f'{name.split("-")[-1]}: {lib}', color=colors[idx % len(colors)], dashes=dashes[idx % len(dashes)])
                else:
                    # without
                    ax[i][j].errorbar(df4['nthreads'], df4['v-mean'], df4['v-std'], color=colors[idx % len(colors)], dashes=dashes[idx % len(dashes)])

    # low, high = (min(y_mins), max(y_maxs))
    # # plt.ylim(5000000, 40000000000)
    # if low < high:
    #     ax[0].set_ylim(low, high)
    #     ax[1].set_ylim(low, high)
        

    fig.legend(bbox_to_anchor=(1.32, 0.75))#loc = (1.01,0))
    fig.tight_layout()
    # plt.show()
    save_name = "local-cache_cellular_all"
    fig.savefig(f"for-thesis_{save_name}.svg", bbox_inches='tight')

# cache_cellular_all_instances()

def pagefaults_cgms_kroA100():
    if len(sys.argv) < 2:
        print('Please give the path to one summary_perf_...csv file')
        return

    df = pd.read_csv(sys.argv[1])
            
    df1 = df[(df['instance'] == 'kroA100') & (df['algo'] == 'cgms') & (df['name'] == "page-faults")]

    # plt.rcParams['figure.figsize'] = 9,6#(9 if len(group) < 3 else 17,4)
    plt.clf()
    plt.yscale('log')
    plt.xlabel('nthreads')
    plt.title('page faults for cellular on kroA100')

    low = min(df1['v-mean'] - df1['v-std'])
    high = max(df1['v-mean'] + df1['v-std'])
    if low < high:
        plt.ylim(low,high)

        
    for idx,lib in enumerate(df1['lib'].unique()):
        df4 = df1[df1['lib'] == lib]
        plt.errorbar(df4['nthreads'], df4['v-mean'], df4['v-std'], label=f'{lib}', dashes=dashes[idx % len(dashes)])

    plt.legend()#loc = (1.01,0))
    # plt.tight_layout()
    # plt.show()
    save_name = "page-faults_cgms_kroA100"
    plt.savefig(f"for-thesis_{save_name}.svg", bbox_inches='tight')

pagefaults_cgms_kroA100()