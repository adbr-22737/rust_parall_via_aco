import pandas as pd
import matplotlib.pyplot as plt
import sys
import re

VERSION = 2
# 0 original without nthreads
# 1 nthreads added as parameter
# 2 stop_iter added as parameter
def get_add_lines(version):
    return VERSION if VERSION < 3 else 0

ADD_LINES = get_add_lines(VERSION)


def load_parameters(file_path):
    row_range = range(1,10+ADD_LINES)
    df = pd.read_csv(file_path, sep=',', skiprows=lambda x: x not in row_range)
    return df

def get_params_as_str(params_df):
    return",".join(params_df['name'] + '=' + params_df['value'].astype(str))

def load_info(file_path):
    row_range = range(12+ADD_LINES,17+ADD_LINES)
    df = pd.read_csv(file_path, sep=',', skiprows=lambda x: x not in row_range)
    return df

def load_stats(file_path):
    row_range = range(19+ADD_LINES,23+ADD_LINES)
    df = pd.read_csv(file_path, sep=',', skiprows=lambda x: x not in row_range)
    return df

def load_callbacks(file_path):
    df = pd.read_csv(file_path, sep=',', skiprows=25+ADD_LINES)
    df.dropna(inplace=True)
    return df

def make_filename(typ, folder, title, params, additional_filename, ext):
    filename = f"{folder}/{typ}_{title}_{params}.{ext}" if additional_filename is None else f"{folder}/{typ}_{title}_{params}_{additional_filename}.{ext}"
    filename = filename.replace(",","_").replace("=","-").replace(".0","")
    return filename

def plot_quality_over_iterations(callback_df, title, params, additional_filename=None, folder=".", save=True):
    plt.clf()
    plt.yscale("linear")
    plt.xscale("log")
    plt.xlabel("iterations (logarithmic)")
    plt.ylabel("solution quality")
    plt.plot(callback_df['iter_best'], label='iter_best')
    plt.plot(callback_df['global_best'], label='global_best')
    plt.legend()
    plt.title(params, fontsize=10)
    plt.suptitle(title)
    if save:
        plt.savefig(make_filename('quality',folder, title, params, additional_filename, "svg"))
    else:
        plt.show()

def plot_tmin_tmax_over_iterations(callback_df, title, params, additional_filename=None, folder=".", save=True):
    plt.clf()
    plt.yscale("log")
    plt.xscale("log")
    plt.xlabel("iterations (logarithmic)")
    plt.ylabel("pheromone range (logarithmic)")
    plt.plot(callback_df['tmin'], label='tmin')
    plt.plot(callback_df['tmax'], label='tmax')
    plt.legend()
    plt.title(params, fontsize=10)
    plt.suptitle(title)
    if save:
        plt.savefig(make_filename('tmintmax', folder, title, params, additional_filename, "svg"))
    else:
        plt.show()

def extract_from_paramstring(p_str: str, param: str):
    s = list(filter(lambda x: param in x, p_str.split("_")))[0] 
    # expect format of <param_name>-<value>
    return s.split("-")[1]

def main():
    global VERSION
    global ADD_LINES

    if len(sys.argv) < 2:
        print("usage: python3 visualize_callbacks.py <mode> [options] <file_or_many_files>")
        print("  mode                combine-stats-many, plot-callbacks, plot-stats-many, plot-callbacks-many, plot-stats-parall, plot-stats-parall-many-summary, plot-cost-island-comm, plot-convergence-across-libs")
        print("  file_or_many_files  (multiple) file(s) path(s) from where the data should be loaded (file for plot-callbacks, files for *-many)")
        print("  options")
        print("    --save=<True|False>  specify if the plots should be saved or not (default: True)")
        print("    --folder=<s>         specify in which folder the plots should be saved (default: '.')")
        print("    --addname=<s>        specify an optional additional filename that is put after the automatic rest (default: None)")
        print("    --variable=<s>       specify which parameter is variable e.g. evaporation (default: None -> parameter string is not changed)")
        return
    
    match sys.argv[1]:
        case "combine-stats-many":
            fileidx = None
            folder = "."
            save=True
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            dfs = []
            instance = None
            for file in sys.argv[fileidx:]:
                info = load_info(file)
                i = info[info['name'] == 'instance'].reset_index()['value'][0]
                if instance is None:
                    instance = i 
                elif i != instance:
                    print("ERROR: not all data comes from the same instance")
                    return
                cost = info[(info['name'] == 'cost')]
                stats = load_stats(file)[['name', 'value']]
                time = stats[stats['name'] == 'seq_mmas']
                con = pd.concat([cost, time])
                dfs.append(con)

            df_concat = pd.concat(dfs)
            df_concat = df_concat.astype({"value": "int32"})
            df_concat['instance'] = instance
            df_stats = df_concat.groupby(["instance", "name"]).agg({"value": ["mean", "std", "min", "max"]}).reset_index()
            df_stats.columns = ["instance", "name", "mean", "std", "min", "max"]

            if save:
                df_stats.to_csv(f"combined-{instance}.csv", index=False)
            else:
                print(df_stats)

        case "plot-callbacks": 
            file = None
            addname = None
            folder = "."
            save=True
            for option in sys.argv[2:]:
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--folder="):
                    folder = option.removeprefix("--folder=")
                elif option.startswith("--addname="):
                    addname = option.removeprefix("--addname=")
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    file = option
                    break

            params = load_parameters(file)
            p_str = get_params_as_str(params)

            info = load_info(file)
            instance = "".join(info[info['name'] == 'instance']['value'])
            instance = instance.split(".",1)[0] # to remove .tsp if present

            callbacks = load_callbacks(file)
            if callbacks.empty:
                print("Callbacks are empty.")
            else:
                plot_quality_over_iterations(callbacks, instance, p_str, addname, folder, save)
                plot_tmin_tmax_over_iterations(callbacks, instance, p_str, addname, folder, save)

        case "plot-stats-many":
            fileidx = None
            addname = None
            folder = "."
            save=True
            var_param = None
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--folder="):
                    folder = option.removeprefix("--folder=")
                elif option.startswith("--addname="):
                    addname = option.removeprefix("--addname=")
                elif option.startswith("--variable="):
                    var_param = option.removeprefix("--variable=")
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            info = load_info(sys.argv[fileidx])
            instance = "".join(info[info['name'] == 'instance']['value'])
            instance = instance.split(".",1)[0] # to remove .tsp if present

            params = load_parameters(sys.argv[fileidx])
            p_str = get_params_as_str(params)

            dfs = []
            for file in sys.argv[fileidx:]:
                callbacks = load_stats(file)[["name","value"]]
                info = load_info(file)
                info = info[info['name'] == 'cost']
                p_str = get_params_as_str(load_parameters(file))
                p_str = p_str.replace("_","").replace(",","_").replace("=","-").replace(".0","")
                con = pd.concat([callbacks, info])
                con.insert(0, "params", p_str)
                dfs.append(con)

            df_concat = pd.concat(dfs)
            df_concat = df_concat.astype({"value": "int32"})
            df_stats = df_concat.groupby(["name", "params"]).agg({"value": ["mean", "std", "min", "max"]}).reset_index()
            df_stats.columns = ["name", "params", "mean", "std", "min", "max"]

            # Plotting
            # make params string prettier
            if var_param is None:
                print("Variable parameter not specified. Plotting not possible.")
                print(df_stats)
                return
            
            df_stats['params'] = df_stats['params'].map(lambda x: extract_from_paramstring(x, var_param))
            df_stats = df_stats.astype({"params": 'float64'}).sort_values(by=['params'])

            # plot            
            for name,label in [('convert', 'Time in µs'), ('read', 'Time in µs') , ('seq_mmas', 'Time in µs'), ('cost', 'Final found tour cost')]:
                plt.clf()
                plt.yscale('linear')
                plt.xscale('linear')
                plt.title(f"Stats of '{name}' with variable '{var_param}'")
                plt.xlabel(var_param)
                plt.ylabel(label)

                df = df_stats[df_stats['name'] == name]
                # plt.errorbar(df['params'], df['mean'], fmt='o', yerr=df['std'], label='mean')
                plt.fill_between(df['params'], df['max'], df['min'], label='min - max', color='#ffe0e0')
                plt.fill_between(df['params'], df['mean']+df['std'], df['mean']-df['std'], label='mean ± std', color='#c0c0ff77')
                plt.plot(df['params'], df['mean'], 'o-', label='mean', color='#0000ff')
                # plt.plot(df['params'], df['max'], 'o:', label='max', color='#ee0000')
                # plt.plot(df['params'], df['min'], 'o:', label='min', color='#ee9900')

                plt.legend()

                # save figure
                if save:
                    #df_stats.to_csv(make_filename("stats", folder, instance, p_str, addname, "csv"))
                    p_str = re.sub(f"{var_param}-[0-9.]*_", "", p_str)
                    plt.savefig(make_filename(f"stats-{name}", folder, instance, p_str, addname, "svg"))
                else:
                    #print(df_stats)
                    plt.show()

        case "plot-callbacks-many":
            fileidx = None
            addname = None
            folder = "."
            save=True
            var_param = None
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--folder="):
                    folder = option.removeprefix("--folder=")
                elif option.startswith("--addname="):
                    addname = option.removeprefix("--addname=")
                elif option.startswith("--variable="):
                    var_param = option.removeprefix("--variable=")
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            info = load_info(sys.argv[fileidx])
            instance = "".join(info[info['name'] == 'instance']['value'])
            instance = instance.split(".",1)[0] # to remove .tsp if present

            params = load_parameters(sys.argv[fileidx])
            p_str = get_params_as_str(params)

            dfs = []
            tmp_counter = 0
            for file in sys.argv[fileidx:]:
                callbacks = load_callbacks(file)
                p_str_i = get_params_as_str(load_parameters(file))
                p_str_i = p_str_i.replace("_","").replace(",","_").replace("=","-").replace(".0","")
                callbacks.insert(0, "params", p_str_i)
                dfs.append(callbacks)

            df_concat = pd.concat(dfs)
            df_concat = df_concat.astype({"tmin": "float64", "tmax": "float64", "global_best": "int32", "iter_best": "int32"})
            df_melted = df_concat.melt(id_vars=["iteration", "params"], value_vars=["tmin", "tmax", "global_best", "iter_best"], var_name="metric", value_name="value")
            df_stats = df_melted.groupby(["iteration", "params", "metric"]).agg({"value": ["mean", "std", "min", "max"]}).reset_index()
            df_stats.columns = ["iteration", "params", "metric", "mean", "std", "min", "max"]

            # Plotting
            # make params string prettier
            if var_param is None:
                print("Variable parameter not specified. Plotting not possible.")
                print(df_stats)
                return
            
            df_stats['params'] = df_stats['params'].map(lambda x: extract_from_paramstring(x, var_param))
            df_stats = df_stats.astype({"params": 'float64'}).sort_values(by=['iteration'])

            # plot            
            for metric, label in [("tmin", "Lower pheromone bound"), ("tmax", "Upper pheromone bound"), ("global_best", "Global best solution quality"), ("iter_best", "Iteration best solution quality")]:
                plt.clf()
                plt.yscale('linear')
                plt.xscale('linear')
                plt.title(f"'{metric}' with variable '{var_param}' plotted over iterations")
                plt.xlabel('iterations')
                plt.ylabel(label)

                df = df_stats[df_stats['metric'] == metric]
        
                #colors = ["#ee000050", "#00ee0050", "#0000ee50", "#eeee0050", "#ee00ee50", "#00eeee50", "#ff500050", "#50ff0050", "#ff005050", "#5000ff50"]
                ps = df['params'].unique()
                ps.sort()
                for i, param in enumerate(ps):
                    tmp = df[df['params'] == param]
                    #plt.fill_between(tmp['iteration'], tmp['mean']+tmp['std'], tmp['mean']-tmp['std'], label=param, color=colors[i % len(colors)])
                    plt.plot(tmp['iteration'], tmp['mean'], label=param)

                plt.legend()

                # save figure
                if save:
                    #df_stats.to_csv(make_filename("stats", folder, instance, p_str, addname, "csv"))
                    p_str = re.sub(f"{var_param}-[0-9.]*_", "", p_str)
                    plt.savefig(make_filename(f"callbacks-{metric}", folder, instance, p_str, addname, "svg"))
                else:
                    #print(df_stats)
                    plt.show()

        case "plot-stats-parall":
            fileidx = None
            addname = None
            folder = "."
            save=True
            var_param = None
            mtmc = True
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--folder="):
                    folder = option.removeprefix("--folder=")
                elif option.startswith("--addname="):
                    addname = option.removeprefix("--addname=")
                elif option.startswith("--more_threads_more_colonies="):
                    mtmc = option.removeprefix("--more_threads_more_colonies=") == "True"
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            info = load_info(sys.argv[fileidx])
            instance = "".join(info[info['name'] == 'instance']['value'])
            instance = instance.split(".",1)[0] # to remove .tsp if present

            params = load_parameters(sys.argv[fileidx])
            p_str = get_params_as_str(params)

            dfs = []
            for file in sys.argv[fileidx:]:
                callbacks = load_stats(file)[["name","value"]]
                info = load_info(file)
                info = info[info['name'] == 'cost']
                p_str = get_params_as_str(load_parameters(file))
                p_str = p_str.replace("_","").replace(",","_").replace("=","-").replace(".0","")
                con = pd.concat([callbacks, info])
                con.insert(0, "params", p_str)
                dfs.append(con)

            df_concat = pd.concat(dfs)
            df_concat = df_concat.astype({"value": "int32"})
            df_stats = df_concat.groupby(["name", "params"]).agg({"value": ["mean", "std", "min", "max"]}).reset_index()
            df_stats.columns = ["name", "params", "mean", "std", "min", "max"]
            
            # we are explicitly interested in nthreads
            df_stats['params'] = df_stats['params'].map(lambda x: extract_from_paramstring(x, "nthreads"))
            df_stats = df_stats.astype({"params": 'int32'}).sort_values(by=['params'])

            # plot            
            for name,label in [('seq_mmas', 'Time in µs'), ('cost', 'Final found tour cost')]:
                plt.clf()
                plt.yscale('linear')
                plt.xscale('linear')
                plt.title(f"'{name}' with increasing number of threads ({instance})")
                plt.xlabel('nthreads')
                plt.ylabel(label)

                df = df_stats[(df_stats['name'] == name) & (df_stats['params'] > 0)]
                # plt.errorbar(df['params'], df['mean'], fmt='o', yerr=df['std'], label='mean')
                plt.fill_between(df['params'], df['max'], df['min'], label='min - max', color='#ffe0e0')
                plt.fill_between(df['params'], df['mean']+df['std'], df['mean']-df['std'], label='mean ± std', color='#c0c0ff77')
                plt.plot(df['params'], df['mean'], 'o-', label='mean', color='#0000ff')
            
                plt.legend()

                # save figure
                if save:
                    #df_stats.to_csv(make_filename("stats", folder, instance, p_str, addname, "csv"))
                    p_str = re.sub(f"nthreads-[0-9.]*_", "", p_str)
                    plt.savefig(make_filename(f"parall-{name}", folder, instance, p_str, addname, "svg"))
                else:
                    #print(df_stats)
                    plt.show()
            
            # make a speedup plot
            # 1. seperate sequential from rest
            sequential = df_stats[(df_stats['params'] == 0) & ((df_stats['name'] == 'seq_mmas') | (df_stats['name'] == 'cost'))][['name', 'mean']]
            sequential['tmp'] = 'tmp'
            sequential = sequential.pivot(index='tmp',columns='name', values='mean').reset_index()
            
            parallel = df_stats[(df_stats['params'] > 0) & ((df_stats['name'] == 'seq_mmas') | (df_stats['name'] == 'cost'))][['name', 'params', 'mean']]
            parallel = parallel.pivot(index='params', columns='name', values='mean').reset_index()
            parallel.rename(columns={"cost": "par_cost", "seq_mmas": "par_seq_mmas", "params": "nthreads"}, inplace=True)
            parallel['tmp'] = 'tmp'

            merged = pd.merge(sequential, parallel, on='tmp', validate='one_to_many')
            merged.drop(['tmp'], axis=1, inplace=True)

            print(merged)

            # algorithms with m threads executed (at least in case of pir) m colonies -> need to normalize the execution times
            if mtmc:
                merged['par_seq_mmas'] = merged['par_seq_mmas'] / merged['nthreads']
            merged['speedup'] = merged['seq_mmas'] / merged['par_seq_mmas'] # speedup = seq / par
            merged['efficiency'] = merged['speedup'] / merged['nthreads']  # eff = speedup / nthreads

            print(merged)
        
            if save:
                merged.to_csv(make_filename(f"parall-summary", folder, instance, p_str, addname, "csv"), index=False)
            
            # 2. plot
            plt.clf()
            plt.yscale('linear')
            plt.xscale('linear')
            plt.title(f'Speedup for increasing number of threads ({instance})')
            plt.xlabel('nthreads')
            plt.ylabel('speedup')
            # ideal speedup
            max_nthreads = merged['nthreads'].max()
            plt.plot([1,max_nthreads], [1,max_nthreads], label='ideal', color="#000000")
            # measured speedup
            plt.plot(merged['nthreads'], merged['speedup'], 'o-', label='measured', color="#ff0000")

            plt.legend()

            # save figure
            if save:
                #df_stats.to_csv(make_filename("stats", folder, instance, p_str, addname, "csv"))
                p_str = re.sub(f"nthreads-[0-9.]*_", "", p_str)
                plt.savefig(make_filename(f"parall-speedup", folder, instance, p_str, addname, "svg"))
            else:
                #print(df_stats)
                plt.show()

            # make a efficiency plot
            plt.clf()
            plt.yscale('linear')
            plt.xscale('linear')
            plt.title(f'Efficiency for increasing number of threads ({instance})')
            plt.xlabel('nthreads')
            plt.ylabel('efficiency')
            plt.ylim(0,max(1, merged['efficiency'].max()) + 0.1)
            # ideal speedup
            plt.plot([1,max_nthreads], [1,1], label='ideal', color="#000000")
            # measured efficiency
            plt.plot(merged['nthreads'], merged['efficiency'], 'o-', label='measured', color="#ff0000")

            plt.legend()

            # save figure
            if save:
                #df_stats.to_csv(make_filename("stats", folder, instance, p_str, addname, "csv"))
                p_str = re.sub(f"nthreads-[0-9.]*_", "", p_str)
                plt.savefig(make_filename(f"parall-efficiency", folder, instance, p_str, addname, "svg"))
            else:
                #print(df_stats)
                plt.show()

        case "plot-stats-parall-many-summary":
            # format of name of summary csv: pir-data_<algorithm>_<node>_<instance>.csv

            fileidx = None
            addname = None
            folder = "."
            save=True
            var_param = None
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                # elif option.startswith("--folder="):
                #     folder = option.removeprefix("--folder=")
                # elif option.startswith("--addname="):
                #     addname = option.removeprefix("--addname=")
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            dfs = []
            instance = None
            typ = None
            for file in sys.argv[fileidx:]:
                df = pd.read_csv(file)
                # format of name of summary csv: pir-data_<algorithm>_<node>_<instance>.csv
                s = file.split("/")[-1].split(".")[0].split("_")
                algo = s[1] #+ "_" + s[2]
                if instance is None:
                    instance = s[3]
                elif instance != s[3]:
                    print("ERROR: the instance of all given data should be the same! ABORT")
                    return
                if typ is None:
                    typ = s[0]
                elif typ != s[0]:
                    print("ERROR: the algorithm of all given data should be the same (like PIR for example)! ABORT")
                    return
                df["algo"] = algo
                dfs.append(df)

            dashes = [(5,0), (5,5), (5,2,10,2), (6,2,1,2), (3,3), (2,1,5,1)]

            # general info
            c = pd.concat(dfs)
            max_nthreads = c['nthreads'].max()

            # execution time
            seq_mean = c['seq_mmas'].mean()

            plt.clf()
            plt.xscale('linear')
            plt.yscale('linear')
            plt.xlabel('nthreads')
            plt.ylabel('execution time per colony in µs')
            plt.title(f'Execution time per colony in µs ({instance})')

            plt.plot([1,max_nthreads], [seq_mean, seq_mean], dashes=(1,1), color="#909090", label='sequential')
            for i,df in enumerate(dfs):
                # sequential
                ani = df['algo'][0]
                plt.plot(df['nthreads'], df['par_seq_mmas'], label=ani, dashes=dashes[i % len(dashes)])

            plt.legend()
            if save:
                plt.savefig(f"many-parall-timepcolony_{typ}_{instance}.svg")
            else:
                plt.show()

            # costs
            cost_mean = c['cost'].mean()

            plt.clf()
            plt.xscale('linear')
            plt.yscale('linear')
            plt.xlabel('nthreads')
            plt.ylabel('cost of best found tour')
            plt.title(f'Cost of the best found tour ({instance})')

            plt.plot([1,max_nthreads], [cost_mean, cost_mean], dashes=(1,1), color="#909090", label='sequential')
            for i,df in enumerate(dfs):
                # sequential
                ani = df['algo'][0]
                # plt.plot(df['nthreads'], df['cost'], color="#909090", label=f'sequential ({ani})')
                plt.plot(df['nthreads'], df['par_cost'], label=ani, dashes=dashes[i % len(dashes)])

            plt.legend()
            if save:
                plt.savefig(f"many-parall-cost_{typ}_{instance}.svg")
            else:
                plt.show()

            # speedup
            plt.clf()
            plt.xscale('linear')
            plt.yscale('linear')
            plt.xlabel('nthreads')
            plt.ylabel('speedup')
            plt.title(f'Speedup ({instance})')

            plt.plot([1,max_nthreads], [1, max_nthreads], dashes=(1,1), color="#909090", label='ideal speedup')
            for i,df in enumerate(dfs):
                # sequential
                ani = df['algo'][0]
                plt.plot(df['nthreads'], df['speedup'], label=ani, dashes=dashes[i % len(dashes)])

            plt.legend()
            if save:
                plt.savefig(f"many-parall-speedup_{typ}_{instance}.svg")
            else:
                plt.show()

            # efficiency
            plt.clf()
            plt.xscale('linear')
            plt.yscale('linear')
            plt.xlabel('nthreads')
            plt.ylabel('efficiency')
            plt.title(f'Efficiency ({instance})')
            plt.ylim(0,max(1, c['efficiency'].max()) + 0.1)

            plt.plot([1,max_nthreads], [1, 1], dashes=(1,1), color="#909090", label='ideal efficiency')
            for i,df in enumerate(dfs):
                # sequential
                ani = df['algo'][0]
                plt.plot(df['nthreads'], df['efficiency'], label=ani, dashes=dashes[i % len(dashes)])

            plt.legend()
            if save:
                plt.savefig(f"many-parall-efficiency_{typ}_{instance}.svg")
            else:
                plt.show()

        case "plot-cost-island-comm":
            # format of name of summary csv: island-comm_<algorithm>_par-<nthreads>_<instance>_<freq>_<idx>.csv

            fileidx = None
            addname = None
            folder = "."
            save=True
            var_param = None
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                # elif option.startswith("--folder="):
                #     folder = option.removeprefix("--folder=")
                # elif option.startswith("--addname="):
                #     addname = option.removeprefix("--addname=")
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            df = pd.DataFrame(columns=['nthreads', 'frequency', 'cost'])
            instance = None
            lib = None
            for file in sys.argv[fileidx:]:
                info = load_info(file)

                if instance is None:
                    instance = info[info['name'] == 'instance'].reset_index()['value'][0]
                elif instance != info[info['name'] == 'instance'].reset_index()['value'][0]:
                    print("ERROR: not the same instance for all files")
                    return
                
                cost = int(info[info['name'] == 'cost'].reset_index()['value'][0])
            
                file_split = file.split("_") if "/" not in file else file.split("/")[-1].split("_")

                if file_split[0] != "island-comm":
                    print("ERROR: expected only files named 'island-comm_<algorithm>_par-<nthreads>_<instance>_<freq>_<idx>.csv'")
                    return

                if lib is None:
                    lib = file_split[1]
                elif lib != file_split[1]:
                    print("ERROR: the library for all files should be the same e.g. 'std'")
                    return

                nthreads = int(file_split[2].split("-")[1])
                frequency = int(file_split[4])
                df.loc[len(df.index)] = [nthreads, frequency, cost]

            grouped = df.groupby(["nthreads", "frequency"]).agg({"cost": ["mean", "std", "min", "max"]})#.reset_index()
            sorted = grouped.sort_values(by=['nthreads', 'frequency']).reset_index()
            sorted.columns = ['nthreads', 'frequency', 'c_mean', 'c_std', 'c_min', 'c_max']

            plt.clf()
            plt.xlabel('comm frequency')
            plt.xscale('linear')
            plt.ylabel('final cost')
            plt.yscale('linear')
            plt.suptitle(f'cost for variable communication frequency ({instance}, {lib})')
            plt.title('no communication in first 100 iterations', fontsize=10)

            dashes = [(1,1), (5,5), (6,2,1,2), (4,2), (2,1,5,1)]
            for i,n in enumerate(sorted['nthreads'].unique()):
                tmp = sorted[sorted['nthreads'] == n]
                # plt.fill_between(df['frequency'], df['c_max'], df['c_min'], label='min - max', color='#ffe0e0')
                # plt.fill_between(tmp['frequency'], tmp['c_mean']+tmp['c_std'], tmp['c_mean']-tmp['c_std'], label=f'mean ± std, nthreads={n}', alpha=0.3)
                plt.errorbar(tmp['frequency'], tmp['c_mean'], tmp['c_std'], label=f'nthreads={n}', dashes=dashes[i % len(dashes)])
                # plt.plot(df['frequency'], df['c_mean'], 'o-', label='mean', color='#0000ff')
            
            plt.legend()

            if save:
                sorted.to_csv(f"summary-island-comm_{lib}_{instance}.csv", index=False)
                plt.savefig(f"plot-island-comm_{lib}_{instance}.svg")
            else:
                print(sorted)
                plt.show()

        case "plot-convergence-across-libs":
            # file name in format bench_<algo>_<lib>_par-<nthreads>_<instance>_<k>.csv 

            fileidx = None
            folder = "."
            save=True
            for i, option in enumerate(sys.argv[2:]):
                if option.startswith("--save="):
                    save = option.removeprefix("--save=") == "True"
                elif option.startswith("--version="):
                    VERSION = int(option.removeprefix("--version="))
                    ADD_LINES = get_add_lines(VERSION)
                elif not option.startswith("--"):
                    # assume this is the file or folder
                    fileidx = i+2
                    break

            if fileidx is None:
                print("No files specified!")
                return

            df = pd.DataFrame(columns=['lib', 'nthreads', 'cost', 'stop_iter', 't_total'])
            instance = None
            algo = None
            early_stop = None
            for file in sys.argv[fileidx:]:
                file_split = file.split("_") if "/" not in file else file.split("/")[-1].split("_")

                if file_split[0] != "bench":
                    print("ERROR: expected only files named 'bench_<algo>_<lib>_par-<nthreads>_<instance>_<k>.csv'")
                    return
                
                if algo is None:
                    algo = file_split[1]
                elif algo != file_split[1]:
                    print("ERROR: the algorithm for all files should be the same e.g. 'island'")
                    return

                info = load_info(file)

                if instance is None:
                    instance = info[info['name'] == 'instance'].reset_index()['value'][0]
                elif instance != info[info['name'] == 'instance'].reset_index()['value'][0]:
                    print("ERROR: not the same instance for all files")
                    return
                
                cost = int(info[info['name'] == 'cost'].reset_index()['value'][0])

                params = load_parameters(file)

                if early_stop is None:
                    early_stop = params[params['name'] == 'early_stop'].reset_index()['value'][0]
                elif early_stop != params[params['name'] == 'early_stop'].reset_index()['value'][0]:
                    print("ERROR: not the same early_stop for all files")
                    return

                stop_iter = int(params[params['name'] == 'stop_iter'].reset_index()['value'][0])

                stats = load_stats(file)
                t_total = int(stats[stats['name'] == 'seq_mmas'].reset_index()['value'][0])

                nthreads = int(file_split[3].split("-")[1])
                lib = file_split[2]

                df.loc[len(df.index)] = [lib, nthreads, cost, stop_iter, t_total]

            early_stop = int(early_stop)

            grouped = df.groupby(["lib", "nthreads"]).agg({
                "cost": ["mean", "std", "min", "max"], 
                "stop_iter": ['mean', 'std', 'min', 'max'],
                "t_total": ['mean', 'std', 'min', 'max']
            })#.reset_index()
            sorted = grouped.sort_values(by=['lib', 'nthreads']).reset_index()
            sorted.columns = [
                'lib', 'nthreads', 
                'cost_mean', 'cost_std', 'cost_min', 'cost_max', 
                'stop_mean', 'stop_std', 'stop_min', 'stop_max',
                't_mean', 't_std', 't_min', 't_max'
            ]

            plt.clf()
            plt.title(f'convergence comparison for {algo} on {instance} (early_stop={early_stop})')
            plt.xlabel('cost')
            plt.ylabel('stop_iter')

            dashes = [(1,1), (5,5), (1,3), (6,2,1,2), (4,2), (2,1,5,1)]

            for i, lib in enumerate(sorted['lib'].unique()):
                data = sorted[sorted['lib'] == lib]
                eb = plt.errorbar(x=data['cost_mean'], y=data['stop_mean'], label=lib, fmt='o', markersize=5, xerr=data['cost_std'], yerr=data['stop_std'])
                # make errorbars dashed as well
                eb[-1][0].set_linestyle((0, dashes[i % len(dashes)]))
                eb[-1][1].set_linestyle((0, dashes[i % len(dashes)]))
                # put number of threads as labels to the points
                for (x,y),s in zip(zip(data['cost_mean'], data['stop_mean']), data['nthreads']):
                    plt.text(x,y,s, color='black', fontsize=10)

            plt.legend()

            if save:
                sorted.to_csv(f"convergence-summary_{instance}_{algo}_{early_stop}.csv", index=False)
                plt.savefig(f"convergence-plot_{instance}_{algo}_{early_stop}.svg")
            else:
                print(sorted)
                plt.show()

        case _:
            print("Not supported mode!")

main()

#print(ADD_LINES)