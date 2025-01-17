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

    filtered = concat[~concat['lib'].isin(['ssp-unchecked', 'ssp-unchecked-simple'])]

    grouped = filtered.groupby(['algo', 'instance', 'nthreads']).agg({'cost_mean': ['mean', 'std'], 'stop_mean': ['mean', 'std']}).sort_values(['algo', 'instance', 'nthreads']).reset_index()
    grouped.columns = ['algo', 'instance', 'nthreads', 'cost_mean', 'cost_std', 'stop_mean', 'stop_std']

    NTHREADS_TO_PLOT = [2,4,6,10,20]

    for instance in grouped['instance'].unique():
        same_instance = grouped[grouped['instance']==instance]
        
        plt.clf()
        plt.ylabel('stop iter')
        plt.xlabel('solution quality')
        plt.title(f'Means of cost and stop-iter of each parallelization variant on {instance}')

        for algo in same_instance['algo'].unique():
            data = same_instance[same_instance['algo']==algo]
            plt.errorbar(x=data['cost_mean'], y=data['stop_mean'], label=algo, xerr=data['cost_std'], yerr=data['stop_std'])
            # put number of threads as labels to the points
            for (x,y),s in zip(zip(data['cost_mean'], data['stop_mean']), data['nthreads']):
                if s in NTHREADS_TO_PLOT:
                    plt.text(x,y,s, color='black', fontsize=10)

        plt.legend()
        plt.savefig(f'convergence-summary-plot_{instance}.svg')
    

main()