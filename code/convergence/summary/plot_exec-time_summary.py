import pandas as pd
import matplotlib.pyplot as plt
import sys

def main():
    if len(sys.argv) < 2:
        print("Please give at least one file in the format convergence-summary_<instance>_<algo>_<earlystop-k>.csv")
        return
    
    data_with_dfs = [(file.split("_")[2], file.split("_")[1], file.split("_")[3].split(".")[0], pd.read_csv(file)) for file in sys.argv[1:]]

    dfs = []
    K = None
    for algo, instance, earlystop_k, df in data_with_dfs:
        if K is None:
            K = earlystop_k
        elif K != earlystop_k:
            print("The number of iterations without improvement after which early stopping is performed, should be the same for all files!")
            return

        df['algo'] = algo
        df['instance'] = instance
        dfs.append(df)

    concat = pd.concat(dfs)

    grouped = concat.groupby(['algo', 'instance', 'nthreads']).agg({'t_mean': ['mean', 'std']}).sort_values(['algo', 'instance', 'nthreads']).reset_index()
    grouped.columns = ['algo', 'instance', 'nthreads', 't_mean', 't_std']

    for instance in grouped['instance'].unique():
        same_instance = grouped[grouped['instance']==instance]
        
        plt.clf()
        plt.ylabel('execution time in µs')
        plt.xlabel('nthreads')
        plt.suptitle(f'Means of execution time of each parallelization variant on {instance}', fontsize=12)
        plt.title(f'with convergence after {K} iterations without improvements', fontsize=8)

        for algo in same_instance['algo'].unique():
            data = same_instance[same_instance['algo']==algo]
            plt.errorbar(x=data['nthreads'], y=data['t_mean'], label=algo, yerr=data['t_std'])

        plt.legend()
        plt.savefig(f'convergence-exec-time-summary-plot_{instance}.svg')
    

main()