import pandas as pd
import os
import sys

def extract_perf_data(path):
    # print(path)

    file = open(path, "r")

    tmp_file = open("tmp.csv", "w")

    tmp_file.writelines('value,unit,name,extra-value,extra-name\n')

    # interesting_rows = [5,6,7,8,9,10,11,12,13,14,15,17,19,20]
    interesting_rows = [5,6,7,8,9,10,11,12,13,14,15,17,18,23,25,26]

    for row,line in enumerate(file.readlines()):
        if row in interesting_rows:
            # remove # and bring in english format (numbers are in german format xx.xxx.xxx,xx)
            split = line.replace('#','').replace('.','').replace(',','.').split()
            if not(split[1] == 'msec' or split[1] == 'seconds' or split[1] == 'ns'):
                split.insert(1,'-')
            elif split[1] == 'ns':
                split[1] = 'msec'
                split[0] = str(float(split[0]) / 1000000)
            elif split[1] == "seconds":
                split[1] = 'msec'
                split[0] = str(float(split[0]) * 1000)
            # put trailing description in one
            if len(split) >= 5:
                # special case: stalled cycles per insn
                if split[3] == 'cycles':
                    split.insert(3,'')
                description = ' '.join(split[4:])
                split = split[:4]
                split.append(description)
            else:
                # last 3 rows for timing -> time elapsed should be one -> time is enough to distinguish -> cut off
                split = split[:3]
                split.extend(['',''])
            # check for percentages in column 3
            if '%' in split[3]:
                x = float(split[3].replace('%',''))
                split[3] = str(x / 100)
            # check unit and bring to msec
            # combine
            tmp_file.write(','.join(split) + '\n')

    file.close()
    tmp_file.close()

    df = pd.read_csv('tmp.csv', sep=',')

    os.remove('tmp.csv')

    path_split = path.split("/")[-1].split(".")[0].split("_")
    # if path_split[0] != 'perf':
    #     print("perf output file needs to be in format 'perf_<algo>_<lib>_par-<nthreads>_<instance>_<k>.out'... Continue")
    #     return None
    
    algo = path_split[1]
    lib = path_split[2]
    nthreads = int(path_split[3].split('-')[1])
    instance = path_split[4]
    k = int(path_split[5])
    df['algo'] = algo
    df['lib'] = lib
    df['nthreads'] = nthreads
    df['instance'] = instance
    df['k'] = k

    return df

def main():
    if len(sys.argv) < 2:
        print("Please specify at least one perf output file with a name in format 'perf_<algo>_<lib>_par-<nthreads>_<instance>_<k>.out'")
        return

    dfs = [extract_perf_data(path) for path in sys.argv[1:] if path.split('/')[-1].startswith('perf_') and path.endswith('.out') and len(path.split('/')[-1].split("_")) == 6]
    
    concat = pd.concat(dfs)
    
    grouped = concat.groupby(['instance', 'algo', 'lib', 'nthreads', 'name']).agg({"value": ['mean','std','min','max'],"extra-value": ['mean','std','min','max']}).reset_index()
    grouped.columns = ['instance','algo','lib','nthreads','name','v-mean','v-std','v-min','v-max','e-mean','e-std','e-min','e-max']
    grouped.sort_values(['lib','nthreads'], inplace=True)

    # remove :u from name
    grouped['name'] = grouped['name'].apply(lambda x: x.split(":")[0])

    grouped.to_csv('summary_perf/summary_perf_all.csv', index=False)
    #task_clock = grouped[grouped['name'] == 'task-clock:u']
    #task_clock.to_csv('summary_perf/summary_perf_task-clock.csv', index=False)
    #context_switches = grouped[grouped['name'] == 'context-switches:u']
    #context_switches.to_csv('summary_perf/summary_perf_context-switches.csv', index=False)
    #migrations = grouped[grouped['name'] == 'cpu-migrations:u']
    #migrations.to_csv('summary_perf/summary_perf_migrations.csv', index=False)
    #page_faults = grouped[grouped['name'] == 'page-faults:u']
    #page_faults.to_csv('summary_perf/summary_perf_page-faults.csv', index=False)
    #stalled_cycles = grouped[(grouped['name'].str.contains('cycles')) | (grouped['name'].str.contains('stalled'))]
    #stalled_cycles.to_csv('summary_perf/summary_perf_stalled-cycles.csv', index=False)
    #instructions = grouped[grouped['name'] == 'instructions:u']
    #instructions.to_csv('summary_perf/summary_perf_instructions.csv', index=False)
    #branches = grouped[grouped['name'].str.contains('branch')]
    #branches.to_csv('summary_perf/summary_perf_branches.csv', index=False)
    #timing = grouped[grouped['name'].isin(['time','user','sys'])]
    #timing.to_csv('summary_perf/summary_perf_timing.csv', index=False)


main()
