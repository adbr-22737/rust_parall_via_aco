import pandas as pd
import matplotlib.pyplot as plt

NAME = 'VmRSS'

def main():
    df = pd.read_csv("memprof_raw-summary.csv")
    df.sort_values('nthreads', inplace=True)

    for instance, i_group in df.groupby('instance'):
        for algo, a_group in i_group.groupby('algo'):
            plt.clf()
            plt.title(f'memory profiling {algo}, {instance}')
            plt.xlabel('nthreads')
            plt.ylabel(f'{NAME} (in kB)')

            for lib, l_group in a_group.groupby('lib'):
                filt = l_group[l_group['name'] == NAME]
                plt.plot(filt['nthreads'], filt['value(kB)'], label=f"{algo}-{lib}")

            plt.legend()
            plt.show()


main()
